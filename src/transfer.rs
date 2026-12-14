//! "Moj sistem": what is installed and set up here, to repeat on a new PC. No versions, no drivers.
use crate::*;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Default)]
pub struct System {
    pub version: u32,
    /// 10 or 11.
    #[serde(default)]
    pub windows: u32,
    /// Launcher apps, by id.
    pub apps: Vec<String>,
    /// Definitions the other PC may not have (user-added and other WinGet packages).
    pub custom: BTreeMap<String, App>,
    pub settings: BTreeMap<String, bool>,
    /// Installed programs with no automatic source.
    pub manual: Vec<String>,
}

const SAME: [(&str, &str); 4] = [("googlechrome", "Google.Chrome.EXE"), ("brave", "Brave.Brave"), ("discord", "Discord.Discord"), ("steam", "Valve.Steam")];

pub fn windows_version() -> u32 {
    let out = quiet("reg").args(["query", r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion", "/v", "CurrentBuildNumber"]).output();
    let build: u32 = out.ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().last()?.parse().ok())
        .unwrap_or(0);
    match build {
        0 => 0,
        b if b >= 22000 => 11,
        _ => 10,
    }
}

/// Shared parts that apps pull in by themselves, and Windows components.
fn is_component(package: &str) -> bool {
    let p = package.to_lowercase();
    ["vcredist", "vclibs", "microsoft.dotnet.", "windowsappruntime", "ui.xaml", "edgewebview", "appinstaller", "gameinput",
     "xnaredist", "windowssdk", "windowsinstallationassistant", "nvidia.physx", "autodesk.singlesignon", "epiconlineservices"]
        .iter().any(|x| p.contains(x))
}

/// Drivers and system parts that must not show up as programs.
fn is_noise(name: &str) -> bool {
    let n = name.to_lowercase();
    ["driver package", "graphics driver", "processor graphics", "microsoft .net", "windows app runtime", "winappruntime",
     "microsoft visual c++", "windows package manager", "microsoft store", "windows sdk", "windows advanced settings"]
        .iter().any(|x| n.contains(x))
}

/// "qBittorrent" and "qBittorrent 5.0" are both qBittorrent.
fn same_program(installed: &str, app: &str) -> bool {
    let (i, a) = (installed.to_lowercase(), app.to_lowercase());
    i == a || i.strip_prefix(&a).is_some_and(|rest| {
        rest.trim_start().starts_with(|c: char| c.is_ascii_digit() || c == '(')
    })
}

/// Removes noise and duplicates; a "manual" program the launcher can install becomes an app.
fn clean(root: &Path, system: &mut System) {
    let custom = &system.custom;
    system.apps.retain(|id| !matches!(custom.get(id).map(|a| &a.source), Some(Source::Winget { id }) if is_component(id)));
    let kept = system.apps.clone();
    system.custom.retain(|id, a| kept.contains(id) || !matches!(&a.source, Source::Winget { id } if is_component(id)));
    let known: Vec<(String, String)> = list_apps(root).into_iter()
        .filter_map(|id| load_app(root, &id).ok().filter(|a| !matches!(a.source, Source::Setting { .. })).map(|a| (id, a.name)))
        .collect();
    let apps = &mut system.apps;
    system.manual.retain(|name| {
        if let Some((id, _)) = known.iter().find(|k| same_program(name, &k.1)) {
            if !apps.contains(id) {
                apps.push(id.clone());
            }
            return false;
        }
        !is_noise(name)
    });
    system.manual.sort();
    system.manual.dedup();
}

/// Reads this PC. Nothing is written.
pub fn scan(root: &Path) -> Result<System> {
    let (packages, manual) = winget::all_installed()?;
    let mut system = System { version: 1, windows: windows_version(), manual, ..Default::default() };
    let mut covered: Vec<String> = Vec::new();
    for id in list_apps(root) {
        let Ok(app) = load_app(root, &id) else { continue };
        if root.join("apps").join(format!("{id}.json")).is_file() && !matches!(app.source, Source::Setting { .. }) {
            system.custom.insert(id.clone(), load_app(root, &id)?);
        }
        let installed = installed_version(&app).is_some();
        match &app.source {
            Source::Setting { values, .. } => {
                if !values.is_empty() {
                    system.settings.insert(id, installed);
                }
                continue;
            }
            Source::Winget { id: package } => covered.push(package.to_lowercase()),
            _ => covered.extend(SAME.iter().filter(|s| s.0 == id).map(|s| s.1.to_lowercase())),
        }
        if installed {
            system.apps.push(id);
        }
    }
    for package in packages.iter().filter(|p| !covered.contains(&p.to_lowercase())) {
        let id: String = package.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).take(60).collect();
        let app = App {
            name: package.clone(),
            detect: package.clone(),
            args: Vec::new(),
            version_skip: 0,
            category: "Utilities".into(),
            source: Source::Winget { id: package.clone() },
        };
        if security::validate(&app).is_ok() {
            system.custom.insert(id.clone(), app);
            system.apps.push(id);
        }
    }
    clean(root, &mut system);
    Ok(system)
}

/// Reads the file and drops everything that does not pass validation.
pub fn load(root: &Path, file: &Path) -> Result<System> {
    if fs::metadata(file)?.len() > 1_000_000 {
        return Err("file is too large".into());
    }
    let mut system: System = serde_json::from_str(&fs::read_to_string(file)?)?;
    if system.version != 1 {
        return Err("unknown file version".into());
    }
    let safe = |id: &str| !id.is_empty() && id.len() <= 60 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    system.custom.retain(|id, app| safe(id) && !matches!(app.source, Source::Setting { .. }) && security::validate(app).is_ok());
    let custom = &system.custom;
    system.apps.retain(|id| safe(id) && (custom.contains_key(id) || load_app(root, id).is_ok()));
    clean(root, &mut system);
    system.settings.retain(|id, _| safe(id) && load_app(root, id).is_ok_and(|a| matches!(a.source, Source::Setting { .. })));
    Ok(system)
}

/// Call only after the user has seen the source and confirmed it.
pub fn add_custom(root: &Path, id: &str, app: &App) -> Result<()> {
    let file = root.join("apps").join(format!("{id}.json"));
    if !file.is_file() && !winget::catalog().any(|c| c.0 == id) {
        security::validate(app)?;
        config::write_atomic(&file, &serde_json::to_string_pretty(app)?)?;
    }
    // Approve what is now on disk only if it is what was shown.
    if serde_json::to_string(&load_app(root, id)?)? != serde_json::to_string(app)? {
        return Err("a different app with the same name exists".into());
    }
    security::approve(id, app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_noise_and_recognises_launcher_apps() {
        assert!(is_component("Microsoft.VCRedist.2015+.x64") && !is_component("Git.Git"));
        assert!(same_program("qBittorrent", "qBittorrent") && !same_program("Discord PTB", "Discord"));
        let mut system = System {
            manual: vec!["qBittorrent".into(), "NVIDIA Graphics Driver 582.78".into(), "WinOLS".into()],
            ..Default::default()
        };
        clean(Path::new("."), &mut system);
        assert_eq!(system.apps, ["qbittorrent"]);
        assert_eq!(system.manual, ["WinOLS"]);
    }
}
