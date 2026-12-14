//! Read-only: lists hardware and drivers, never installs anything.
use crate::{Result, quiet};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Report {
    pub summary: String,
    pub checked: bool,
    pub drivers: Vec<Driver>,
}

#[derive(Deserialize)]
pub struct Driver {
    pub name: String,
    pub id: String,
    pub version: String,
    pub date: String,
    pub problem: bool,
    pub update: String,
    /// The offered package is dated after the installed driver.
    #[serde(default)]
    pub newer: bool,
}

const SCRIPT: &str = r#"
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
$gpu = (Get-CimInstance Win32_VideoController).Name -join ', '
$ram = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB)
$mb = Get-CimInstance Win32_BaseBoard
$bad = @(Get-CimInstance Win32_PnPEntity | Where-Object { $_.ConfigManagerErrorCode -ne 0 })
$checked = $true; $ups = @()
try {
  $r = (New-Object -ComObject Microsoft.Update.Session).CreateUpdateSearcher().Search("IsInstalled=0 and Type='Driver'")
  $ups = @($r.Updates)
} catch { $checked = $false }
$used = @{}
$list = @(Get-CimInstance Win32_PnPSignedDriver | Where-Object DeviceName | ForEach-Object {
  $d = $_
  $u = $ups | Where-Object { $_.DriverHardwareID -and $d.DeviceID -like ($_.DriverHardwareID + '*') } | Select-Object -First 1
  if ($u) { $used[$u.Title] = $true }
  if (-not ($u -or $d.DeviceClass -in 'DISPLAY','NET','MEDIA','BLUETOOTH' -or $bad.PNPDeviceID -contains $d.DeviceID)) { return }
  $newer = [bool]($u -and $d.DriverDate -and $u.DriverVerDate -and $u.DriverVerDate.Date -gt $d.DriverDate.Date)
  @{ name = "$($d.DeviceName)"; id = "$($d.DeviceID)"; version = "$($d.DriverVersion)"; date = $(if ($d.DriverDate) { $d.DriverDate.ToString('yyyy-MM-dd') } else { '' }); problem = ($bad.PNPDeviceID -contains $d.DeviceID); update = "$($u.Title)"; newer = $newer }
})
$list += @($bad | Where-Object { $list.id -notcontains $_.PNPDeviceID } | ForEach-Object { @{ name = "$($_.Name)"; id = "$($_.PNPDeviceID)"; version = ''; date = ''; problem = $true; update = '' } })
$list += @($ups | Where-Object { -not $used[$_.Title] } | Sort-Object Title -Unique | ForEach-Object { @{ name = "$($_.Title)"; id = "$($_.DriverHardwareID)"; version = ''; date = ''; problem = $false; update = "$($_.Title)" } })
@{ summary = "CPU: $cpu`nGPU: $gpu`nRAM: $ram GB`nBoard: $($mb.Manufacturer) $($mb.Product)"; checked = $checked; drivers = $list } | ConvertTo-Json -Depth 4
"#;

#[derive(Deserialize, Default)]
pub struct PcInfo {
    pub name: String,
    pub os: String,
    pub cpu: String,
    pub cpu_load: i32,
    pub gpu: String,
    pub ram: i32,
    pub ram_used: i32,
    pub disk: i32,
    pub disk_used: i32,
}

/// Any HTTP answer, even an error, means the network is there.
pub fn online() -> bool {
    !matches!(crate::agent().head("https://api.github.com").call(), Err(ureq::Error::Transport(_)))
}

pub fn pc_info() -> Result<PcInfo> {
    let script = r#"[Console]::OutputEncoding=[Text.Encoding]::UTF8
$o = Get-CimInstance Win32_OperatingSystem; $c = Get-CimInstance Win32_ComputerSystem
$d = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'"
$p = @(Get-CimInstance Win32_Processor)[0]
@{ name = "$($c.Name)"; os = "$($o.Caption) (build $($o.BuildNumber))"; cpu = "$($p.Name)".Trim(); cpu_load = [int]$p.LoadPercentage
   gpu = (Get-CimInstance Win32_VideoController).Name -join ', '; ram = [int][math]::Round($c.TotalPhysicalMemory / 1GB)
   ram_used = [int](100 - 100 * $o.FreePhysicalMemory / $o.TotalVisibleMemorySize)
   disk = [int][math]::Round($d.Size / 1GB); disk_used = [int](100 - 100 * $d.FreeSpace / $d.Size) } | ConvertTo-Json"#;
    let out = quiet("powershell").args(["-NoProfile", "-NonInteractive", "-Command", script]).output()?;
    Ok(serde_json::from_slice(&out.stdout)?)
}

pub fn scan() -> Result<Report> {
    let out = quiet("powershell").args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]).output()?;
    Ok(serde_json::from_slice(&out.stdout)?)
}

/// Fixed official pages only. A Windows Update package is looked up in Microsoft's catalog,
/// because Settings does not list optional or older ones.
pub fn source(id: &str, offered: bool) -> String {
    let id = id.to_uppercase();
    if offered {
        let hardware: Vec<&str> = id.split('\\').take(2).collect();
        let query: String = hardware.join("\\").chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c.to_string() } else { format!("%{:02X}", c as u32 & 0xFF) })
            .collect();
        return format!("https://www.catalog.update.microsoft.com/Search.aspx?q={query}");
    }
    if id.contains("VEN_10DE") {
        "https://www.nvidia.com/Download/index.aspx"
    } else if id.contains("VEN_1002") || id.contains("VEN_1022") {
        "https://www.amd.com/en/support/download/drivers.html"
    } else if id.contains("VEN_8086") {
        "https://www.intel.com/content/www/us/en/support/detect.html"
    } else {
        "ms-settings:windowsupdate"
    }
    .into()
}

/// NVIDIA's own number is hidden in the Windows one: 32.0.15.6094 -> 560.94
pub fn shown_version(id: &str, version: &str) -> String {
    let parts: Vec<&str> = version.split('.').collect();
    if id.to_uppercase().contains("VEN_10DE") && parts.len() == 4 && parts[3].len() == 4 {
        if let Some(last) = parts[2].chars().last() {
            let n = format!("{last}{}", parts[3]);
            return format!("{}.{}", &n[..3], &n[3..]);
        }
    }
    version.to_string()
}

pub fn open(target: &str) {
    let _ = quiet("rundll32").args(["url.dll,FileProtocolHandler", target]).spawn();
}

pub fn pick_folder(title: &str) -> Option<std::path::PathBuf> {
    let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; \
        $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = $env:LTITLE; \
        $o = New-Object System.Windows.Forms.Form -Property @{TopMost=$true}; if ($d.ShowDialog($o) -eq 'OK') { $d.SelectedPath }";
    let out = quiet("powershell").args(["-NoProfile", "-STA", "-Command", script]).env("LTITLE", title).output().ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!path.is_empty()).then(|| path.into())
}

/// Native Windows file window. Returns None if the user cancels.
pub fn pick_file(save: bool) -> Option<std::path::PathBuf> {
    let kind = if save { "SaveFileDialog" } else { "OpenFileDialog" };
    let script = format!(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.{kind}; $d.Filter = 'System file (*.json)|*.json'; $d.FileName = 'my-system.json'; \
         $o = New-Object System.Windows.Forms.Form -Property @{{TopMost=$true}}; if ($d.ShowDialog($o) -eq 'OK') {{ $d.FileName }}"
    );
    let out = quiet("powershell").args(["-NoProfile", "-STA", "-Command", &script]).output().ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!path.is_empty()).then(|| path.into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn catalog_search_by_hardware_id() {
        assert!(super::source(r"PCI\VEN_10EC&DEV_8168\3&1", true).ends_with("q=PCI%5CVEN_10EC%26DEV_8168"));
    }

    #[test]
    fn nvidia_version() {
        assert_eq!(super::shown_version(r"PCI\VEN_10DE&DEV_1", "32.0.15.6094"), "560.94");
    }
}
