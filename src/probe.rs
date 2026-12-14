//! Looks at a pasted link and works out the rest, so adding an app is one step.
use crate::*;

pub struct Probe {
    pub name: String,
    pub publisher: String,
    pub args: String,
}

/// Silent switch of the two most common installer makers.
fn silent_args(data: &[u8]) -> &'static str {
    let has = |m: &[u8]| data.windows(m.len()).any(|w| w == m);
    if has(b"Nullsoft") {
        "/S"
    } else if has(b"Inno Setup") {
        "/VERYSILENT /NORESTART"
    } else {
        ""
    }
}

/// Downloads the installer once, reads its signature and product name, and deletes it. Never runs it.
pub fn link(url: &str) -> Result<Probe> {
    let response = agent().get(url).call()?;
    let file = std::env::temp_dir().join(format!("launcher-probe-{}.exe", std::process::id()));
    let result = (|| {
        copy_limited(response.into_reader(), &mut fs::File::create(&file)?, MAX_DOWNLOAD)?;
        let data = fs::read(&file)?;
        if !data.starts_with(b"MZ") {
            return Err("this link is a web page, not an installer: copy the address of the download itself".into());
        }
        let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $s = Get-AuthenticodeSignature -LiteralPath $env:LFILE; \
                      (Get-Item -LiteralPath $env:LFILE).VersionInfo.ProductName; \
                      if ($s.Status -eq 'Valid') { $s.SignerCertificate.GetNameInfo('SimpleName', $false) }";
        let out = quiet("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script]).env("LFILE", &file).output()?;
        let text = String::from_utf8_lossy(&out.stdout);
        let mut lines = text.lines().map(str::trim);
        Ok(Probe {
            name: lines.next().unwrap_or("").to_string(),
            publisher: lines.next().unwrap_or("").to_string(),
            args: silent_args(&data).to_string(),
        })
    })();
    let _ = fs::remove_file(&file);
    result
}

#[cfg(test)]
mod tests {
    #[test]
    fn guesses_silent_switch() {
        assert_eq!(super::silent_args(b"..Nullsoft.."), "/S");
        assert_eq!(super::silent_args(b"plain"), "");
    }
}
