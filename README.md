# Launcher

A small portable tool for Windows 10/11, written in Rust with [Slint](https://slint.dev): install your apps on a new PC and bring your Windows settings with you.

## Features

- 80+ apps in categories, installed through WinGet, GitHub Releases or a direct signed installer
- System transfer: scan the old PC, save one file, apply it on the new one (no drivers, no version pinning)
- Windows settings with descriptions, enable/disable and restore
- Profiles, progress window with retry and update, hardware and driver overview, backups

## Requirements

Windows 10 or 11, internet access and WinGet ("App Installer"). Run as administrator.

## Use

Download `Launcher-windows-x64.zip` from Releases, extract it (a USB stick works) and start `launcher-ui.exe`.
The command line version is `launcher list | plan <app> | install <app>`.

## Build

Install Rust and the Visual Studio C++ Build Tools, then:

    cargo test
    cargo build --release

Copy the `apps` folder next to the built executables.

## Safety

App definitions are validated. Anything not built in must be approved before it is installed.
Downloads are checked by SHA-256 (GitHub), by signature publisher (direct links) or by WinGet.
Make a restore point before large changes. The software comes without warranty.

Icons for apps that are not installed are fetched once from Google's favicon service or GitHub.
App names and icons belong to their owners.

## License

MIT for this code. The UI uses Slint under its own license (GPLv3, royalty-free or commercial);
this project is made with Slint.
