//! Safe writes, resume list, export and import.
use crate::*;
use serde_json::{Value, json};

/// Write to a temp file first, so a power cut never leaves half a file.
pub fn write_atomic(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(tmp, path)?;
    Ok(())
}

/// What is still left to install; an empty list removes the file.
pub fn save_pending(root: &Path, ids: &[String]) -> Result<()> {
    let file = root.join("pending.json");
    if ids.is_empty() {
        let _ = fs::remove_file(file);
        return Ok(());
    }
    write_atomic(&file, &serde_json::to_string(ids)?)
}

pub fn load_pending(root: &Path) -> Vec<String> {
    let ids: Vec<String> = fs::read_to_string(root.join("pending.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    ids.into_iter().filter(|id| load_app(root, id).is_ok()).collect()
}

/// All app definitions and profiles in one file.
pub fn export(root: &Path) -> Result<PathBuf> {
    let mut apps = serde_json::Map::new();
    for id in list_apps(root) {
        if !root.join("apps").join(format!("{id}.json")).is_file() {
            continue;
        }
        if let Ok(app) = load_app(root, &id) {
            apps.insert(id, serde_json::to_value(app)?);
        }
    }
    let mut profiles = serde_json::Map::new();
    for name in list_profiles(root) {
        if let Ok(ids) = load_profile(root, &name) {
            profiles.insert(name, json!(ids));
        }
    }
    let file = root.join("export").join("launcher-config.json");
    write_atomic(&file, &serde_json::to_string_pretty(&json!({ "version": 1, "apps": apps, "profiles": profiles }))?)?;
    Ok(file)
}

/// Adds what is missing from import/launcher-config.json. Never overwrites, never approves.
pub fn import(root: &Path) -> Result<(usize, usize)> {
    let file = root.join("import").join("launcher-config.json");
    if fs::metadata(&file)?.len() > 1_000_000 {
        return Err("import file is too large".into());
    }
    let data: Value = serde_json::from_str(&fs::read_to_string(file)?)?;
    if data["version"] != 1 {
        return Err("unknown file version".into());
    }
    let (mut added, mut skipped) = (0, 0);
    for (id, value) in data["apps"].as_object().into_iter().flatten() {
        let safe = !id.is_empty() && id.len() <= 60 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        let target = root.join("apps").join(format!("{id}.json"));
        match serde_json::from_value::<App>(value.clone()) {
            Ok(app) if safe && !target.exists() && security::validate(&app).is_ok() => {
                write_atomic(&target, &serde_json::to_string_pretty(&app)?)?;
                added += 1;
            }
            _ => skipped += 1,
        }
    }
    for (name, value) in data["profiles"].as_object().into_iter().flatten() {
        let ids: Vec<String> = serde_json::from_value(value.clone()).unwrap_or_default();
        if !ids.is_empty() && !list_profiles(root).contains(name) && save_profile(root, name, &ids).is_ok() {
            added += 1;
        } else {
            skipped += 1;
        }
    }
    Ok((added, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("launcher-{tag}-{}", std::process::id()));
        fs::create_dir_all(dir.join("apps")).unwrap();
        dir
    }

    #[test]
    fn export_then_import_and_resume() {
        let (a, b) = (temp("a"), temp("b"));
        let steam = include_str!("../apps/steam.json");
        fs::write(a.join("apps/steam.json"), steam).unwrap();
        save_profile(&a, "Gaming", &["steam".into()]).unwrap();
        let file = export(&a).unwrap();
        fs::create_dir_all(b.join("import")).unwrap();
        fs::copy(file, b.join("import/launcher-config.json")).unwrap();
        assert_eq!(import(&b).unwrap(), (2, 0));
        assert_eq!(import(&b).unwrap(), (0, 2));
        save_pending(&b, &["steam".into(), "nema".into()]).unwrap();
        assert_eq!(load_pending(&b), ["steam"]);
        save_pending(&b, &[]).unwrap();
        assert!(load_pending(&b).is_empty());
        let _ = (fs::remove_dir_all(a), fs::remove_dir_all(b));
    }
}
