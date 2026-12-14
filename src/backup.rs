//! Snapshots in backups/<time>/: settings values, profiles, installed programs, driver versions.
use crate::*;
use std::collections::BTreeMap;

fn settings(root: &Path) -> Vec<RegValue> {
    list_apps(root)
        .iter()
        .filter_map(|id| load_app(root, id).ok())
        .filter_map(|a| match a.source {
            Source::Setting { values, .. } => Some(values),
            _ => None,
        })
        .flatten()
        .filter(|v| v.key.starts_with("HKCU\\"))
        .collect()
}

fn copy_json(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from).into_iter().flatten().flatten() {
        if e.path().extension().is_some_and(|x| x == "json") {
            fs::copy(e.path(), to.join(e.file_name()))?;
        }
    }
    Ok(())
}

/// `full` also records programs and drivers (slower).
pub fn create(root: &Path, full: bool) -> Result<String> {
    create_parts(root, [true, true, full, full], if full { "full" } else { "auto" })
}

/// parts: settings, profiles, programs, drivers.
pub fn create_parts(root: &Path, parts: [bool; 4], kind: &str) -> Result<String> {
    create_keeping(root, parts, kind, "")
}

pub const MAX_BACKUPS: usize = 10;
const FULL: &str = "there are already 10 backups: delete an old one first";

/// Automatic backups make room by dropping the oldest automatic one (never `keep`).
fn make_room(root: &Path, kind: &str, keep: &str) -> Result<()> {
    let all = list(root);
    if all.len() < MAX_BACKUPS {
        return Ok(());
    }
    let oldest = all.iter().rev().find(|b| kind == "auto" && b.0.ends_with("-auto") && b.0 != keep);
    match oldest {
        Some((name, _)) => delete(root, name),
        None => Err(FULL.into()),
    }
}

pub fn delete(root: &Path, name: &str) -> Result<()> {
    if !safe_name(name) {
        return Err("not a backup name".into());
    }
    fs::remove_dir_all(root.join("backups").join(name))?;
    Ok(())
}

fn create_keeping(root: &Path, parts: [bool; 4], kind: &str, keep: &str) -> Result<String> {
    let [with_settings, with_profiles, with_programs, with_drivers] = parts;
    if !parts.contains(&true) {
        return Err("choose at least one thing".into());
    }
    make_room(root, kind, keep)?;
    let secs = std::time::UNIX_EPOCH.elapsed()?.as_millis();
    let name = format!("{secs}-{kind}");
    let dir = root.join("backups").join(&name);
    fs::create_dir_all(&dir)?;
    let registry: BTreeMap<String, Option<u32>> =
        settings(root).iter().map(|v| (format!("{}|{}", v.key, v.name), read_dword(v))).collect();
    if with_settings {
        fs::write(dir.join("registry.json"), serde_json::to_string_pretty(&registry)?)?;
    }
    if with_profiles {
        copy_json(&root.join("profiles"), &dir.join("profiles"))?;
    }
    if with_programs {
        let programs: BTreeMap<String, String> = KEYS
            .iter()
            .filter_map(|k| quiet("reg").args(["query", k, "/s"]).output().ok())
            .flat_map(|o| parse_reg(&String::from_utf8_lossy(&o.stdout)))
            .map(|e| (e.name, e.version))
            .collect();
        fs::write(dir.join("programi.json"), serde_json::to_string_pretty(&programs)?)?;
    }
    if with_drivers {
        let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-CimInstance Win32_PnPSignedDriver | \
                      Where-Object DeviceName | Select-Object DeviceName,DriverVersion,Manufacturer | ConvertTo-Json";
        let out = quiet("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script]).output()?;
        if out.stdout.is_empty() {
            return Err("cannot read drivers".into());
        }
        fs::write(dir.join("drajveri.json"), out.stdout)?;
    }
    Ok(name)
}

/// (folder name, description), newest first.
pub fn list(root: &Path) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = fs::read_dir(root.join("backups"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let (millis, kind) = name.split_once('-')?;
            let parts: Vec<&str> = PARTS.iter().filter(|p| e.path().join(p.0).exists()).map(|p| p.1).collect();
            let content = format!("{kind}: {}", parts.join(", "));
            let text = format!("{}  |  {content}", date(millis.parse::<u64>().ok()? / 1000));
            Some((name.clone(), text))
        })
        .collect();
    all.sort_by(|a, b| b.0.cmp(&a.0));
    all
}

/// Unix seconds to "dd.mm.yyyy hh:mm UTC".
pub fn date(secs: u64) -> String {
    let z = secs / 86400 + 719_468;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + z / 146_097 * 400 + u64::from(month <= 2);
    format!("{day:02}.{month:02}.{year} {:02}:{:02} UTC", secs % 86400 / 3600, secs % 3600 / 60)
}

/// Restores settings and profiles. The present state is backed up first.
pub fn restore(root: &Path, name: &str) -> Result<usize> {
    let dir = root.join("backups").join(name);
    // A backup without settings restores only profiles.
    let saved: BTreeMap<String, Option<u32>> = match fs::read_to_string(dir.join("registry.json")) {
        Ok(text) => serde_json::from_str(&text)?,
        Err(_) => BTreeMap::new(),
    };
    create_keeping(root, [true, true, false, false], "auto", name)?;
    let mut changed = 0;
    // Only values that a known setting owns, never arbitrary keys from a backup file.
    for v in settings(root) {
        let Some(old) = saved.get(&format!("{}|{}", v.key, v.name)).copied() else { continue };
        if read_dword(&v) == old || old.is_some_and(|x| x > 4) {
            continue;
        }
        let mut reg = quiet("reg");
        match old {
            Some(data) => reg.args(["add", &v.key, "/v", &v.name, "/t", "REG_DWORD", "/d", &data.to_string(), "/f"]),
            None => reg.args(["delete", &v.key, "/v", &v.name, "/f"]),
        };
        if !reg.status()?.success() {
            return Err(format!("cannot restore {}", v.name).into());
        }
        changed += 1;
    }
    copy_json(&dir.join("profiles"), &root.join("profiles"))?;
    Ok(changed)
}

const PARTS: [(&str, &str); 4] =
    [("registry.json", "settings"), ("profiles", "profiles"), ("programi.json", "programs"), ("drajveri.json", "drivers")];

fn safe_name(name: &str) -> bool {
    name.split_once('-').is_some_and(|(t, k)| t.parse::<u64>().is_ok() && !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// Copies only the known parts of a backup folder.
fn copy_backup(from: &Path, to: &Path) -> Result<()> {
    if !PARTS.iter().any(|p| from.join(p.0).exists()) {
        return Err("this folder is not a backup".into());
    }
    fs::create_dir_all(to)?;
    for (file, _) in PARTS {
        let source = from.join(file);
        if source.is_dir() {
            copy_json(&source, &to.join(file))?;
        } else if source.is_file() {
            fs::copy(source, to.join(file))?;
        }
    }
    Ok(())
}

/// The original stays; a copy goes into the chosen folder.
pub fn save_as(root: &Path, name: &str, folder: &Path) -> Result<PathBuf> {
    let target = folder.join(format!("backup-{name}"));
    copy_backup(&root.join("backups").join(name), &target)?;
    Ok(target)
}

pub fn import(root: &Path, folder: &Path) -> Result<()> {
    let found = folder.file_name().map(|n| n.to_string_lossy().trim_start_matches("backup-").to_string()).unwrap_or_default();
    let name = if safe_name(&found) { found } else { format!("{}-imported", std::time::UNIX_EPOCH.elapsed()?.as_millis()) };
    let target = root.join("backups").join(name);
    if target.exists() {
        return Err("this backup is already in the list".into());
    }
    if list(root).len() >= MAX_BACKUPS {
        return Err(FULL.into());
    }
    copy_backup(folder, &target)
}

/// Readable list of what a backup holds.
pub fn view(root: &Path, name: &str) -> String {
    let dir = root.join("backups").join(name);
    let json = |file: &str| fs::read_to_string(dir.join(file)).ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(t.trim_start_matches('\u{feff}')).ok());
    let mut out = Vec::new();
    if let Some(serde_json::Value::Object(saved)) = json("registry.json") {
        out.push("WINDOWS SETTINGS".to_string());
        for app in list_apps(root).iter().filter_map(|id| load_app(root, id).ok()) {
            let Source::Setting { values, .. } = &app.source else { continue };
            if values.is_empty() || !values.iter().any(|v| saved.contains_key(&format!("{}|{}", v.key, v.name))) {
                continue;
            }
            let on = values.iter().all(|v| {
                saved.get(&format!("{}|{}", v.key, v.name)).and_then(|x| x.as_u64()).unwrap_or(v.default.into()) == u64::from(v.data)
            });
            out.push(format!("   {}: {}", app.name, if on { "on" } else { "off" }));
        }
    }
    if dir.join("profiles").is_dir() {
        out.push("\nPROFILES".to_string());
        for e in fs::read_dir(dir.join("profiles")).into_iter().flatten().flatten() {
            out.push(format!("   {}", e.path().file_stem().unwrap_or_default().to_string_lossy()));
        }
    }
    if let Some(serde_json::Value::Object(programs)) = json("programi.json") {
        out.push(format!("\nPROGRAMS ({})", programs.len()));
        out.extend(programs.iter().map(|(n, v)| format!("   {n}  {}", v.as_str().unwrap_or(""))));
    }
    if let Some(serde_json::Value::Array(drivers)) = json("drajveri.json") {
        out.push(format!("\nDRIVERS ({})", drivers.len()));
        out.extend(drivers.iter().map(|d| format!("   {}  {}", d["DeviceName"].as_str().unwrap_or(""), d["DriverVersion"].as_str().unwrap_or(""))));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_at_most_ten() {
        use crate::*;
        let root = std::env::temp_dir().join(format!("launcher-max-{}", std::process::id()));
        for i in 0..10 {
            fs::create_dir_all(root.join("backups").join(format!("{i}-custom"))).unwrap();
        }
        let parts = [false, true, false, false];
        assert!(super::create_parts(&root, parts, "custom").is_err());
        assert!(super::create_parts(&root, parts, "auto").is_err());
        super::delete(&root, "0-custom").unwrap();
        super::create_parts(&root, parts, "auto").unwrap();
        super::create_parts(&root, parts, "auto").unwrap();
        assert_eq!(super::list(&root).len(), 10);
        assert!(super::delete(&root, "..").is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn save_as_view_and_import() {
        use crate::*;
        let root = std::env::temp_dir().join(format!("launcher-bk-{}", std::process::id()));
        save_profile(&root, "Gaming", &["steam".into()]).unwrap();
        let name = super::create_parts(&root, [false, true, false, false], "custom").unwrap();
        assert!(super::view(&root, &name).contains("Gaming"));
        let copy = super::save_as(&root, &name, &root.join("out")).unwrap();
        assert!(super::import(&root, &copy).is_err());
        fs::remove_dir_all(root.join("backups")).unwrap();
        super::import(&root, &copy).unwrap();
        assert_eq!(super::list(&root).len(), 1);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn formats_date() {
        assert_eq!(super::date(1_700_000_000), "14.11.2023 22:13 UTC");
    }
}
