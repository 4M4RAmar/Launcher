//! Core: no UI code here, so the window in phase 2 can reuse it.
pub mod backup;
pub mod config;
pub mod hardware;
pub mod probe;
pub mod security;
pub mod transfer;
pub mod winget;

/// Largest installer we accept.
pub const MAX_LOG: usize = 50;
const MAX_DOWNLOAD: u64 = 1_500_000_000;

const KEYS: [&str; 3] = [
    r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
];


use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io, io::Write, path::{Path, PathBuf}, process::Command, time::Duration};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Serialize, Deserialize)]
pub struct App {
    pub name: String,
    /// Exact DisplayName in "Installed apps".
    #[serde(default)]
    pub detect: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// Leading parts of the installed version to ignore (Brave adds the Chromium number).
    #[serde(default)]
    pub version_skip: usize,
    pub source: Source,
    #[serde(default = "utilities")]
    pub category: String,
}

fn utilities() -> String {
    "Utilities".into()
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Source {
    Github { repo: String, asset: String },
    Url { url: String, publisher: String },
    Winget { id: String },
    /// A Windows setting made of per-user registry numbers.
    Setting {
        #[serde(default)]
        values: Vec<RegValue>,
        #[serde(default)]
        info: String,
        #[serde(default)]
        risk: String,
        #[serde(default)]
        recommended: Option<bool>,
        /// A Windows Settings page, for things that are safer to change by hand.
        #[serde(default)]
        open: String,
    },
}

#[derive(Serialize, Deserialize)]
pub struct RegValue {
    pub key: String,
    pub name: String,
    pub data: u32,
    /// Value written when the setting is switched off.
    pub off: u32,
    /// What Windows assumes when the value does not exist.
    #[serde(default)]
    pub default: u32,
}

pub struct Release {
    pub size: Option<u64>,
    pub url: String,
    pub version: Option<String>,
    pub sha256: Option<String>,
    pub publisher: Option<String>,
}

pub fn load_app(root: &Path, id: &str) -> Result<App> {
    if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err("invalid app name".into());
    }
    let file = root.join("apps").join(format!("{id}.json"));
    if !file.is_file() {
        if let Some((_, app)) = winget::catalog().find(|(c, _)| c == id) {
            return Ok(app);
        }
    }
    let text = fs::read_to_string(file)?;
    if text.len() > 20_000 {
        return Err("rejected: definition is too large".into());
    }
    let app: App = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
    security::validate(&app)?;
    Ok(app)
}

pub(crate) fn quiet(program: &str) -> Command {
    #[allow(unused_mut)]
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join("System32");
    let path = match program {
        _ if !cfg!(windows) => PathBuf::from(program),
        "powershell" => system.join(r"WindowsPowerShell\v1.0\powershell.exe"),
        "winget" => PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(r"Microsoft\WindowsApps\winget.exe"),
        other => system.join(format!("{other}.exe")),
    };
    #[allow(unused_mut)]
    let mut c = Command::new(path);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // CREATE_NO_WINDOW
    c
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .https_only(true)
        .user_agent("launcher/0.1")
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(60))
        .build()
}

/// Also serves as the internet check: a failure here is reported per app.
pub fn resolve(app: &App) -> Result<Release> {
    match &app.source {
        Source::Setting { .. } => Err("a setting is not downloaded".into()),
        Source::Winget { .. } => Err("WinGet downloads it itself".into()),
        Source::Url { url, publisher } => Ok(Release {
            size: None,
            url: url.clone(),
            version: None,
            sha256: None,
            publisher: Some(publisher.clone()),
        }),
        Source::Github { repo, asset } => {
            let api = format!("https://api.github.com/repos/{repo}/releases/latest");
            let json: serde_json::Value = match agent().get(&api).call() {
                Ok(r) => r.into_json()?,
                Err(ureq::Error::Status(403 | 429, _)) => {
                    return Err("GitHub rate limit, try again later".into());
                }
                Err(e) => return Err(format!("cannot reach GitHub: {e}").into()),
            };
            let found = json["assets"]
                .as_array()
                .and_then(|a| a.iter().find(|x| x["name"] == asset.as_str()))
                .ok_or_else(|| format!("file {asset} is not in the latest release"))?;
            let sha256 = found["digest"]
                .as_str()
                .and_then(|d| d.strip_prefix("sha256:"))
                .ok_or("GitHub gave no SHA-256, not installing")?;
            Ok(Release {
                size: found["size"].as_u64(),
                url: found["browser_download_url"].as_str().ok_or("no link")?.into(),
                version: json["tag_name"].as_str().map(|t| t.trim_start_matches('v').into()),
                sha256: Some(sha256.into()),
                publisher: None,
            })
        }
    }
}

#[derive(Default, Debug)]
pub struct Entry {
    pub name: String,
    pub version: String,
    pub icon: String,
    pub location: String,
    pub publisher: String,
    /// EstimatedSize in KB.
    pub size_kb: u64,
}

/// Parses `reg query <Uninstall> /s` output.
pub fn parse_reg(out: &str) -> Vec<Entry> {
    let mut list = Vec::new();
    let mut e = Entry::default();
    for line in out.lines().chain(["HKEY_END"]) {
        if line.starts_with("HKEY_") {
            let done = std::mem::take(&mut e);
            if !done.name.is_empty() {
                list.push(done);
            }
        } else if let Some((key, value)) = line.trim().split_once("REG_SZ") {
            let value = value.trim().to_string();
            match key.trim() {
                "DisplayName" => e.name = value,
                "DisplayVersion" => e.version = value,
                "DisplayIcon" => e.icon = value,
                "InstallLocation" => e.location = value,
                "Publisher" => e.publisher = value,
                _ => {}
            }
        } else if let Some(v) = line.trim().strip_prefix("EstimatedSize").and_then(|r| r.split_once("0x")) {
            e.size_kb = u64::from_str_radix(v.1.trim(), 16).unwrap_or(0);
        }
    }
    list
}

pub fn find_entry(app: &App) -> Option<Entry> {
    let package = matches!(app.source, Source::Winget { .. });
    if let Source::Winget { id } = &app.source {
        winget::installed(id)?;
    }
    let name = app.detect.to_lowercase();
    KEYS.iter().find_map(|key| {
        let out = quiet("reg").args(["query", key, "/s"]).output().ok()?;
        parse_reg(&String::from_utf8_lossy(&out.stdout))
            .into_iter()
            // WinGet apps often carry a version in their name.
            .find(|e| e.name.to_lowercase() == name || (package && e.name.to_lowercase().starts_with(&format!("{name} "))))
    })
}

fn read_dword(v: &RegValue) -> Option<u32> {
    let out = quiet("reg").args(["query", &v.key, "/v", &v.name]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let hex = text.split_once("REG_DWORD")?.1.split_whitespace().next()?;
    u32::from_str_radix(hex.trim_start_matches("0x"), 16).ok()
}

/// Returns false if it was already set. Old values go to the log so they can be restored.
pub fn apply(root: &Path, id: &str, app: &App, on: bool) -> Result<bool> {
    security::validate(app)?;
    if !security::trusted(id, app) {
        return Err("setting is not approved".into());
    }
    let Source::Setting { values, .. } = &app.source else { return Err("not a setting".into()) };
    // The launcher runs as admin, so a file from the USB stick may only touch the user's own keys.
    if values.iter().any(|v| !v.key.starts_with("HKCU\\")) {
        return Err("only HKCU settings are allowed".into());
    }
    let mut changed = false;
    let mut done: Vec<(&RegValue, Option<u32>)> = Vec::new();
    for v in values {
        let old = read_dword(v);
        let want = if on { v.data } else { v.off };
        if old == Some(want) {
            continue;
        }
        // Only the first change is remembered, so restore returns the original.
        let mut saved = backup(root);
        saved.entry(format!("{}|{}", v.key, v.name)).or_insert(old);
        fs::write(root.join("settings-backup.json"), serde_json::to_string_pretty(&saved)?)?;
        let data = want.to_string();
        let ok = quiet("reg").args(["add", &v.key, "/v", &v.name, "/t", "REG_DWORD", "/d", &data, "/f"]).status()?.success();
        if !ok {
            // Put back what this call already changed.
            for (v, old) in done {
                let mut reg = quiet("reg");
                match old {
                    Some(d) => reg.args(["add", &v.key, "/v", &v.name, "/t", "REG_DWORD", "/d", &d.to_string(), "/f"]),
                    None => reg.args(["delete", &v.key, "/v", &v.name, "/f"]),
                };
                let _ = reg.status();
            }
            return Err(format!("cannot write {}", v.name).into());
        }
        done.push((v, old));
        changed = true;
    }
    Ok(changed)
}

type Backup = std::collections::BTreeMap<String, Option<u32>>;

fn backup(root: &Path) -> Backup {
    fs::read_to_string(root.join("settings-backup.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn has_backup(root: &Path, values: &[RegValue]) -> bool {
    let saved = backup(root);
    values.iter().any(|v| saved.contains_key(&format!("{}|{}", v.key, v.name)))
}

/// Puts back what was there before the first change (or removes the value if there was none).
pub fn restore(root: &Path, values: &[RegValue]) -> Result<()> {
    let mut saved = backup(root);
    for v in values.iter().filter(|v| v.key.starts_with("HKCU\\")) {
        let id = format!("{}|{}", v.key, v.name);
        let Some(old) = saved.get(&id).copied() else { continue };
        if old.is_some_and(|x| x > 4) {
            return Err("invalid value in backup".into());
        }
        let mut reg = quiet("reg");
        match old {
            Some(data) => reg.args(["add", &v.key, "/v", &v.name, "/t", "REG_DWORD", "/d", &data.to_string(), "/f"]),
            None => reg.args(["delete", &v.key, "/v", &v.name, "/f"]),
        };
        if !reg.status()?.success() {
            return Err(format!("cannot restore {}", v.name).into());
        }
        saved.remove(&id);
    }
    fs::write(root.join("settings-backup.json"), serde_json::to_string_pretty(&saved)?)?;
    Ok(())
}

pub fn installed_version(app: &App) -> Option<String> {
    if let Source::Winget { id } = &app.source {
        return winget::installed(id);
    }
    if let Source::Setting { values, .. } = &app.source {
        return (!values.is_empty() && values.iter().all(|v| read_dword(v).unwrap_or(v.default) == v.data)).then(|| "on".into());
    }
    find_entry(app).map(|e| e.version)
}

/// The user's own picture, the installed program's icon, or one from the official site.
pub fn icon(root: &Path, id: &str, app: &App) -> Option<PathBuf> {
    let folder = root.join("icons");
    let cached = ["png", "jpg"].iter().map(|x| folder.join(format!("{id}.{x}"))).find(|f| f.is_file());
    if cached.is_some() || matches!(app.source, Source::Setting { .. }) {
        return cached;
    }
    let file = folder.join(format!("{id}.png"));
    find_entry(app).and_then(|e| program_icon(root, &e, &file)).or_else(|| web_icon(&folder, id, app))
}

fn web_icon(folder: &Path, id: &str, app: &App) -> Option<PathBuf> {
    let listed = include_str!("../icons.txt").split_whitespace().filter_map(|p| p.split_once('=')).find(|p| p.0 == id);
    let site = |domain: &str| format!("https://www.google.com/s2/favicons?domain={domain}&sz=128");
    let url = match (listed, &app.source) {
        (Some((_, domain)), _) => site(domain),
        (None, Source::Github { repo, .. }) => format!("https://github.com/{}.png?size=128", repo.split('/').next()?),
        (None, Source::Url { url, .. }) => site(url.split('/').nth(2)?),
        _ => return None,
    };
    let mut data = Vec::new();
    copy_limited(agent().get(&url).call().ok()?.into_reader(), &mut data, 1_000_000).ok()?;
    let kind = if data.starts_with(b"\x89PNG") {
        "png"
    } else if data.starts_with(&[0xFF, 0xD8]) {
        "jpg"
    } else {
        return None;
    };
    let file = folder.join(format!("{id}.{kind}"));
    fs::create_dir_all(folder).ok()?;
    fs::write(&file, data).ok()?;
    Some(file)
}

fn program_icon(root: &Path, e: &Entry, file: &Path) -> Option<PathBuf> {
    let _ = fs::create_dir_all(root.join("icons"));
    let script = r#"
$src = ($env:LICON -replace ',\s*-?\d+$','').Trim('"')
if (-not $src -or -not (Test-Path -LiteralPath $src)) {
  $dir = $env:LDIR.Trim('"'); if (-not $dir) { exit }
  $src = (Get-ChildItem -LiteralPath $dir -File | Where-Object { $_.Extension -in '.ico','.exe' -and $_.Name -notmatch 'unins|update' } | Sort-Object Extension -Descending | Select-Object -First 1).FullName
}
if (-not $src) { exit }
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace W -Name U -MemberDefinition '[DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern uint PrivateExtractIcons(string f, int i, int x, int y, IntPtr[] h, uint[] id, uint n, uint flags);'
$h = New-Object IntPtr[] 1
[void][W.U]::PrivateExtractIcons($src, 0, 128, 128, $h, $null, 1, 0)
if ($h[0] -ne [IntPtr]::Zero) { [System.Drawing.Icon]::FromHandle($h[0]).ToBitmap().Save($env:LOUT, [System.Drawing.Imaging.ImageFormat]::Png) }
"#;
    let _ = quiet("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("LICON", &e.icon)
        .env("LDIR", &e.location)
        .env("LOUT", std::path::absolute(file).ok()?)
        .output();
    file.is_file().then(|| file.to_path_buf())
}

fn numbers(v: &str) -> Vec<u64> {
    v.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse().ok()).collect()
}

pub fn is_current(installed: &str, latest: Option<&str>, skip: usize) -> bool {
    match latest {
        None => true,
        Some(_) if numbers(installed).is_empty() => true,
        Some(l) => numbers(installed).into_iter().skip(skip).collect::<Vec<_>>() >= numbers(l),
    }
}

/// Some installers exit before they finish, so wait until the app really shows up.
pub fn wait_installed(app: &App, latest: Option<&str>) -> Result<String> {
    for _ in 0..45 {
        if let Some(v) = installed_version(app) {
            if is_current(&v, latest, app.version_skip) {
                return Ok(v);
            }
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    Err("installer finished, but the app (or new version) was not found".into())
}

/// Reports the download percentage while the file is read.
struct Counted<'a, R> {
    from: R,
    done: u64,
    total: Option<u64>,
    shown: u64,
    progress: &'a dyn Fn(&str),
}

impl<R: io::Read> io::Read for Counted<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.from.read(buf)?;
        self.done += n as u64;
        if let Some(total) = self.total.filter(|t| *t > 0) {
            let percent = (self.done * 100 / total).min(100);
            if percent != self.shown {
                self.shown = percent;
                (self.progress)(&format!("downloading {percent}%"));
            }
        }
        Ok(n)
    }
}

fn copy_limited(from: impl io::Read, to: &mut impl Write, max: u64) -> Result<()> {
    if io::copy(&mut io::Read::take(from, max + 1), to)? > max {
        return Err("download is too large, stopped".into());
    }
    Ok(())
}

fn signer_matches(signer: &str, publisher: &str) -> bool {
    signer.trim().eq_ignore_ascii_case(publisher.trim())
}

fn verify(file: &Path, release: &Release) -> Result<()> {
    if let Some(expected) = &release.sha256 {
        let mut hash = Sha256::new();
        io::copy(&mut fs::File::open(file)?, &mut hash)?;
        let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if !actual.eq_ignore_ascii_case(expected) {
            return Err("SHA-256 does not match".into());
        }
    }
    if let Some(publisher) = &release.publisher {
        // Path goes through an env var so it is never parsed as script.
        let script = "$s = Get-AuthenticodeSignature -LiteralPath $env:LFILE; \
                      if ($s.Status -eq 'Valid') { $s.SignerCertificate.GetNameInfo('SimpleName', $false) }";
        let out = quiet("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("LFILE", file)
            .output()?;
        let signer = String::from_utf8_lossy(&out.stdout).trim().to_lowercase();
        if !signer_matches(&signer, publisher) {
            return Err(format!("signature is not from \"{publisher}\" (file says: \"{signer}\")").into());
        }
    }
    Ok(())
}

/// Download, verify, run. Returns true if Windows asks for a restart.
pub fn install(root: &Path, id: &str, app: &App, release: &Release, progress: &dyn Fn(&str)) -> Result<bool> {
    let dir = root.join("downloads");
    fs::create_dir_all(&dir)?;
    let file = dir.join(format!("{id}.exe"));
    let result = (|| {
        let response = agent().get(&release.url).call()?;
        let total = response.header("Content-Length").and_then(|v| v.parse().ok()).or(release.size);
        let body = Counted { from: response.into_reader(), done: 0, total, shown: 0, progress };
        copy_limited(body, &mut fs::File::create(&file)?, MAX_DOWNLOAD)?;
        // Held open so nobody can swap the file between the check and the start.
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 1); // others may only read
        let _lock = options.open(&file)?;
        progress("checking file...");
        verify(&file, release)?;
        progress("installing...");
        let status = Command::new(&file).args(&app.args).status()?;
        match status.code() {
            Some(0) => Ok(false),
            Some(1641 | 3010) => Ok(true),
            code => Err(format!("installer returned error {code:?}").into()),
        }
    })();
    let _ = fs::remove_file(&file);
    result
}

pub fn root() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .filter(|p| p.join("apps").is_dir())
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn list_apps(root: &Path) -> Vec<String> {
    let mut ids: Vec<String> = fs::read_dir(root.join("apps"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect();
    ids.extend(winget::catalog().map(|(id, _)| id));
    ids.sort();
    ids.dedup();
    ids
}

/// "https://github.com/owner/repo/..." -> "owner/repo"
pub fn github_repo(link: &str) -> Option<String> {
    let mut parts = link.trim().strip_prefix("https://github.com/")?.split('/').filter(|p| !p.is_empty());
    Some(format!("{}/{}", parts.next()?, parts.next()?.trim_end_matches(".git")))
}

pub fn github_assets(repo: &str) -> Result<Vec<String>> {
    let api = format!("https://api.github.com/repos/{repo}/releases/latest");
    let json: serde_json::Value = agent().get(&api).call()?.into_json()?;
    Ok(json["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["name"].as_str())
        .filter(|n| n.to_lowercase().ends_with(".exe"))
        .map(String::from)
        .collect())
}

pub fn list_profiles(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join("profiles"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect();
    names.sort();
    names
}

fn profile_path(root: &Path, name: &str) -> Result<PathBuf> {
    let name = name.trim();
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || " -_".contains(c)) {
        return Err("profile name: letters, numbers, space, - or _".into());
    }
    Ok(root.join("profiles").join(format!("{name}.json")))
}

/// A profile is just the list of app ids. Saving under the same name replaces it.
pub fn save_profile(root: &Path, name: &str, ids: &[String]) -> Result<()> {
    let path = profile_path(root, name)?;
    fs::create_dir_all(root.join("profiles"))?;
    config::write_atomic(&path, &serde_json::to_string_pretty(ids)?)
}

pub fn load_profile(root: &Path, name: &str) -> Result<Vec<String>> {
    let ids: Vec<String> = serde_json::from_str(&fs::read_to_string(profile_path(root, name)?)?)?;
    let ok = |id: &String| {
        let id = id.strip_prefix('!').unwrap_or(id);
        !id.is_empty() && id.len() <= 60 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };
    if ids.len() > 500 || !ids.iter().all(ok) {
        return Err("profile is damaged or modified".into());
    }
    Ok(ids)
}

/// Never overwrites an existing app file.
pub fn save_app(root: &Path, app: &App) -> Result<String> {
    security::validate(app)?;
    let id: String = app.name.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if id.is_empty() {
        return Err("enter a name".into());
    }
    let file = fs::OpenOptions::new().write(true).create_new(true).open(root.join("apps").join(format!("{id}.json")))?;
    serde_json::to_writer_pretty(file, app)?;
    security::approve(&id, app)?;
    Ok(id)
}

/// Plan or install one app; shared by the command line and the window.
pub fn run(root: &Path, id: &str, do_install: bool, progress: &dyn Fn(&str)) -> Result<String> {
    let app = load_app(root, id)?;
    progress("checking...");
    if matches!(app.source, Source::Setting { .. }) {
        if installed_version(&app).is_some() {
            return Ok("already on".into());
        }
        if !do_install {
            return Ok("will turn this setting on".into());
        }
        apply(root, id, &app, true)?;
        return Ok("turned on (visible after sign-out or Explorer restart)".into());
    }
    if let Source::Winget { id: package } = &app.source {
        if do_install && !security::trusted(id, &app) {
            return Err("source is not approved: click the app, then \"Approve source\"".into());
        }
        progress(if do_install { "WinGet is working..." } else { "checking..." });
        return winget::run_app(package, do_install);
    }
    let release = resolve(&app)?;
    let latest = release.version.clone().unwrap_or_else(|| "najnovija".into());
    if let Some(v) = installed_version(&app) {
        if is_current(&v, release.version.as_deref(), app.version_skip) {
            let note = if release.version.is_none() { ", version is not checked" } else { "" };
            return Ok(format!("already installed ({v}){note}"));
        }
    }
    if !do_install {
        return Ok(format!("will install version: {latest}"));
    }
    if !security::trusted(id, &app) {
        return Err("source is not approved: click the app, then \"Approve source\"".into());
    }
    progress("downloading and installing...");
    if install(root, id, &app, &release, progress)? {
        return Ok("installed, restart required".into());
    }
    progress("verifying installation...");
    let v = wait_installed(&app, release.version.as_deref())?;
    Ok(format!("installed and confirmed ({v})"))
}

pub fn log(root: &Path, line: &str) {
    let _ = fs::create_dir_all(root.join("logs"));
    let file = root.join("logs/launcher.log");
    if fs::read_to_string(&file).is_ok_and(|t| t.lines().count() >= MAX_LOG) {
        let _ = fs::remove_file(&file);
        let _ = fs::remove_file(root.join("logs/launcher.old.log"));
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(root.join("logs/launcher.log")) {
        let secs = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs());
        let _ = writeln!(f, "{secs} {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_registry_blocks() {
        let out = "HKEY_X\\A\r\n    DisplayName    REG_SZ    Brave\r\n    DisplayVersion    REG_SZ    151.1.101.63\r\nHKEY_X\\B\r\n    DisplayName    REG_SZ    Steam\r\n";
        let list = parse_reg(out);
        assert_eq!((list[0].name.as_str(), list[0].version.as_str()), ("Brave", "151.1.101.63"));
        assert_eq!((list.len(), list[1].name.as_str()), (2, "Steam"));
    }

    #[test]
    fn saves_and_loads_profile() {
        let root = std::env::temp_dir().join(format!("launcher-test-{}", std::process::id()));
        save_profile(&root, "Gaming", &["steam".into()]).unwrap();
        assert_eq!(list_profiles(&root), ["Gaming"]);
        assert_eq!(load_profile(&root, "Gaming").unwrap(), ["steam"]);
        assert!(save_profile(&root, "../x", &[]).is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn stops_oversized_download() {
        assert!(copy_limited(&b"12345"[..], &mut Vec::new(), 5).is_ok());
        assert!(copy_limited(&b"123456"[..], &mut Vec::new(), 5).is_err());
    }

    #[test]
    fn checks_sha256_of_download() {
        let file = std::env::temp_dir().join(format!("launcher-hash-{}", std::process::id()));
        fs::write(&file, "abc").unwrap();
        let mut release = Release {
            size: None,
            url: String::new(),
            version: None,
            publisher: None,
            sha256: Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into()),
        };
        assert!(verify(&file, &release).is_ok());
        release.sha256 = Some("00".repeat(32));
        assert!(verify(&file, &release).is_err());
        let _ = fs::remove_file(file);
    }

    #[test]
    fn signer_must_match_exactly() {
        assert!(signer_matches("valve corp.", "Valve Corp."));
        assert!(!signer_matches("Valve Fake", "Valve"));
        assert!(!signer_matches("", "Valve Corp."));
    }

    #[test]
    fn log_is_cleared_after_fifty() {
        let root = std::env::temp_dir().join(format!("launcher-log-{}", std::process::id()));
        for i in 0..51 {
            log(&root, &i.to_string());
        }
        assert_eq!(fs::read_to_string(root.join("logs/launcher.log")).unwrap().lines().count(), 1);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn compares_versions() {
        assert!(is_current("151.1.101.63", Some("1.101.63"), 1));
        assert!(!is_current("0.8.9", Some("0.8.10"), 0));
        assert!(is_current("2.0", None, 0));
        assert!(is_current("", Some("1.0"), 0));
    }
}
