//! Catalog apps come from the official WinGet source, which checks hashes itself.
use crate::*;
use std::sync::Mutex;

/// (id, definition) for every line of the built-in catalog.
pub fn catalog() -> impl Iterator<Item = (String, App)> {
    include_str!("../catalog.txt").lines().filter_map(|l| l.split_once('|')).flat_map(|(category, apps)| {
        apps.split(';').filter_map(move |a| {
            let (name, package) = a.split_once('=')?;
            let id = name.to_lowercase().replace('+', "p").chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            let app = App {
                name: name.into(),
                detect: name.into(),
                args: Vec::new(),
                version_skip: 0,
                category: category.into(),
                source: Source::Winget { id: package.into() },
            };
            Some((id, app))
        })
    })
}

type Cache = Mutex<Option<std::result::Result<(String, String), String>>>;
/// (installed packages as JSON, upgrade table); one slow call for all apps.
static STATE: Cache = Mutex::new(None);

fn run(args: &[&str]) -> Result<std::process::Output> {
    Ok(quiet("winget").args(args).args(["--accept-source-agreements", "--disable-interactivity"]).output()?)
}

fn state() -> std::result::Result<(String, String), String> {
    let mut cache = STATE.lock().unwrap_or_else(|e| e.into_inner());
    cache
        .get_or_insert_with(|| {
            let file = std::env::temp_dir().join(format!("launcher-winget-{}.json", std::process::id()));
            let path = file.to_string_lossy().into_owned();
            run(&["export", "-o", &path, "--include-versions", "--source", "winget"]).map_err(|_| "WinGet is not available (install App Installer)".to_string())?;
            let installed = fs::read_to_string(&file).map_err(|_| "WinGet returned no list".to_string())?;
            let _ = fs::remove_file(file);
            let upgrades = run(&["upgrade", "--source", "winget"]).map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
            Ok((installed, upgrades))
        })
        .clone()
}

fn version_in(export: &str, id: &str) -> Option<String> {
    let json: serde_json::Value = serde_json::from_str(export).ok()?;
    let found = json["Sources"].as_array()?.iter().filter_map(|s| s["Packages"].as_array()).flatten();
    let package = found.into_iter().find(|p| p["PackageIdentifier"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(id)))?;
    Some(package["Version"].as_str().unwrap_or("").to_string())
}

/// Fresh list of (WinGet package ids, programs WinGet cannot reinstall).
pub fn all_installed() -> Result<(Vec<String>, Vec<String>)> {
    let file = std::env::temp_dir().join(format!("launcher-all-{}.json", std::process::id()));
    let out = run(&["export", "-o", &file.to_string_lossy(), "--source", "winget"])?;
    let json: serde_json::Value = serde_json::from_str(&fs::read_to_string(&file)?)?;
    let _ = fs::remove_file(file);
    let ids = json["Sources"].as_array().into_iter().flatten()
        .filter_map(|s| s["Packages"].as_array()).flatten()
        .filter_map(|p| p["PackageIdentifier"].as_str().map(String::from)).collect();
    let text = String::from_utf8_lossy(&out.stdout);
    let manual = text.lines()
        .filter_map(|l| l.split_once("not available from any source: "))
        .map(|p| p.1.trim().to_string()).collect();
    Ok((ids, manual))
}

pub fn installed(id: &str) -> Option<String> {
    version_in(&state().ok()?.0, id)
}

/// Forget the cached lists, so the next question asks WinGet again.
pub fn refresh() {
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The newer version from the upgrade table ("... id installed available source").
pub fn available(id: &str) -> Option<String> {
    let table = state().ok()?.1;
    let mut words = table.split_whitespace().skip_while(|w| !w.eq_ignore_ascii_case(id));
    words.nth(2).map(String::from)
}

pub fn has_update(id: &str) -> bool {
    state().is_ok_and(|(_, table)| table.split_whitespace().any(|word| word.eq_ignore_ascii_case(id)))
}

/// Install or upgrade one package.
pub fn run_app(id: &str, do_install: bool) -> Result<String> {
    state()?;
    let current = installed(id);
    let update = has_update(id);
    if let Some(v) = &current {
        if !update {
            return Ok(format!("already installed ({v})"));
        }
    }
    if !do_install {
        return Ok(if update { "a new version is available".into() } else { "will install with WinGet".into() });
    }
    let action = if current.is_some() { "upgrade" } else { "install" };
    let out = run(&[action, "--id", id, "--exact", "--source", "winget", "--silent", "--accept-package-agreements"])?;
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    if !out.status.success() {
        return Err(format!("WinGet error 0x{:08X}", out.status.code().unwrap_or(-1)).into());
    }
    let v = installed(id).ok_or("WinGet finished, but the package is not listed")?;
    Ok(format!("installed and confirmed ({v})"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_valid_and_unique() {
        let all: Vec<_> = catalog().collect();
        let mut ids: Vec<&String> = all.iter().map(|a| &a.0).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
        assert!(all.len() > 70 && all.iter().all(|(id, a)| security::validate(a).is_ok() && security::trusted(id, a)));
    }

    #[test]
    fn every_catalog_app_has_an_icon_site() {
        let sites = include_str!("../icons.txt");
        for (id, _) in catalog() {
            assert!(sites.split_whitespace().any(|p| p.split_once('=').is_some_and(|p| p.0 == id)), "{id}");
        }
    }

    #[test]
    fn reads_export() {
        let json = r#"{"Sources":[{"Packages":[{"PackageIdentifier":"Git.Git","Version":"2.5"}]}]}"#;
        assert_eq!(version_in(json, "git.git").as_deref(), Some("2.5"));
        assert_eq!(version_in(json, "Git"), None);
    }
}
