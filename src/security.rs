//! Nothing runs just because a JSON file says so.
use crate::*;
use std::collections::BTreeMap;

macro_rules! builtin { ($($id:literal),*) => { &[$(($id, include_str!(concat!("../apps/", $id, ".json")))),*] } }

/// Definitions compiled into the program.
const BUILTIN: &[(&str, &str)] = builtin!("brave", "discord", "rustyfiles", "steam", "win-animacije",
    "win-dijagnostika", "win-dvr", "win-ekstenzije", "win-gamebar", "win-gamemode", "win-grafika", "win-lokacija",
    "win-napajanje", "win-oglasi", "win-pozadinske", "win-prilagodjeno", "win-sistemski", "win-skriveni",
    "win-start", "win-startup", "win-tamna", "win-taskview", "win-thispc", "win-transparentnost");

fn text_ok(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.len() <= max && !s.chars().any(char::is_control)
}

/// Is this registry value one the program itself knows about?
fn known_value(v: &RegValue) -> bool {
    BUILTIN.iter().filter_map(|(_, t)| serde_json::from_str::<App>(t).ok()).any(|a| match a.source {
        Source::Setting { values, .. } => values.iter().any(|k| k.key == v.key && k.name == v.name && k.data == v.data && k.off == v.off && k.default == v.default),
        _ => false,
    })
}

pub fn validate(app: &App) -> Result<()> {
    let fail = |why: &str| -> Result<()> { Err(format!("rejected: {why}").into()) };
    if !text_ok(&app.name, 80) {
        return fail("naziv");
    }
    if app.args.len() > 8 || app.args.iter().any(|a| !text_ok(a, 100) || a.contains(['"', '&', '|', '<', '>', '^', '%'])) {
        return fail("parametri");
    }
    match &app.source {
        Source::Github { repo, asset } => {
            let part = |p: &str| !p.is_empty() && !p.starts_with('.') && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
            if !text_ok(&app.detect, 80) || repo.split('/').count() != 2 || !repo.split('/').all(part) || !part(asset) || !asset.to_lowercase().ends_with(".exe") {
                return fail("GitHub source");
            }
        }
        Source::Url { url, publisher } => {
            let host = url.strip_prefix("https://").and_then(|r| r.split(['/', '?']).next()).unwrap_or("");
            if !text_ok(&app.detect, 80) || !host.contains('.') || host.contains('@') || !text_ok(publisher, 100) || publisher.trim().len() < 4 {
                return fail("direct link or publisher");
            }
        }
        Source::Winget { id } => {
            if id.len() > 100 || !id.contains('.') || id.starts_with('-') || !id.chars().all(|c| c.is_ascii_alphanumeric() || ".-_+".contains(c)) {
                return fail("WinGet ID");
            }
        }
        Source::Setting { values, open, .. } => {
            if values.iter().any(|v| !known_value(v)) {
                return fail("unknown Registry value");
            }
            if !open.is_empty() && !open.starts_with("ms-settings:") {
                return fail("link not allowed");
            }
        }
    }
    Ok(())
}

/// Kept on this PC, not on the USB stick, so a changed stick cannot approve itself.
fn approvals_file() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Launcher").join("approved.json")
}

fn approvals() -> BTreeMap<String, String> {
    fs::read_to_string(approvals_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn trusted(id: &str, app: &App) -> bool {
    let Ok(now) = serde_json::to_string(app) else { return false };
    let built = BUILTIN.iter().any(|(b, t)| {
        *b == id && serde_json::from_str::<App>(t).ok().and_then(|a| serde_json::to_string(&a).ok()) == Some(now.clone())
    });
    let listed = winget::catalog().any(|(b, a)| b == id && serde_json::to_string(&a).ok() == Some(now.clone()));
    built || listed || approvals().get(id) == Some(&now)
}

pub fn approve(id: &str, app: &App) -> Result<()> {
    validate(app)?;
    let mut all = approvals();
    all.insert(id.into(), serde_json::to_string(app)?);
    let file = approvals_file();
    fs::create_dir_all(file.parent().ok_or("folder missing")?)?;
    config::write_atomic(&file, &serde_json::to_string_pretty(&all)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_are_valid() {
        for (id, text) in BUILTIN {
            let app: App = serde_json::from_str(text).unwrap();
            assert!(validate(&app).is_ok() && trusted(id, &app), "{id}");
        }
    }

    #[test]
    fn rejects_changed_setting_data() {
        let text = include_str!("../apps/win-ekstenzije.json");
        let mut app: App = serde_json::from_str(text).unwrap();
        if let Source::Setting { values, .. } = &mut app.source {
            values[0].data = 3;
        }
        assert!(validate(&app).is_err());
    }

    #[test]
    fn rejects_dangerous_files() {
        for bad in [
            r#"{"name":"x","detect":"x","source":{"type":"url","url":"https://a.com/x.exe","publisher":""}}"#,
            r#"{"name":"x","detect":"x","source":{"type":"url","url":"http://a.com/x.exe","publisher":"Valve"}}"#,
            r#"{"name":"x","source":{"type":"setting","values":[{"key":"HKCU\\Software\\Run","name":"x","data":1,"off":0}]}}"#,
        ] {
            assert!(validate(&serde_json::from_str(bad).unwrap()).is_err(), "{bad}");
        }
    }
}
