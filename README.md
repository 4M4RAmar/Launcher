# Launcher

\<p align="center">
&#x20; \*\*A Windows application installer and system management tool.\*\*

Built with Rust and Slint.

\</p>

\<p align="center">   \<a href="[https://github.com/4M4RAmar/Launcher/releases/latest](https://github.com/4M4RAmar/Launcher/releases/latest)">     \<img src="[https://img.shields.io/github/v/release/4M4RAmar/Launcher?style=for-the-badge&color=blue](https://img.shields.io/github/v/release/4M4RAmar/Launcher?style=for-the-badge\&color=blue)" alt="Latest Release">   \</a>   \<a href="[https://github.com/4M4RAmar/Launcher/blob/main/LICENSE](https://github.com/4M4RAmar/Launcher/blob/main/LICENSE)">     \<img src="[https://img.shields.io/github/license/4M4RAmar/Launcher?style=for-the-badge](https://img.shields.io/github/license/4M4RAmar/Launcher?style=for-the-badge)" alt="License">   \</a>   \<a href="[https://github.com/4M4RAmar/Launcher](https://github.com/4M4RAmar/Launcher)">     \<img src="[https://img.shields.io/github/stars/4M4RAmar/Launcher?style=for-the-badge](https://img.shields.io/github/stars/4M4RAmar/Launcher?style=for-the-badge)" alt="GitHub Stars">   \</a> \</p>

\<p align="center">   \<a href="[https://github.com/4M4RAmar/Launcher/releases/latest](https://github.com/4M4RAmar/Launcher/releases/latest)">Download\</a> ·   \<a href="#features">Features\</a> ·   \<a href="#installation">Installation\</a> ·   \<a href="#about-the-project">About\</a> ·   \<a href="#roadmap">Roadmap\</a> \</p>

---

## Overview

Launcher is a portable Windows application installer and system management utility designed to make setting up and managing a Windows PC easier.

Instead of searching for applications individually, manually configuring Windows settings, and repeating the same setup process on every computer, Launcher brings these tasks together in one interface.

Built with **Rust** and **Slint**, the project combines application management, Windows configuration, hardware information, backups, profiles, and system transfer capabilities.

\<p align="center">
&#x20; \<img src="docs/screenshots/dashboard.png" alt="Launcher Dashboard" width="900">
\</p>

## Features

### Application Manager

Manage commonly used Windows applications from one place.

- 80+ application definitions.
- Applications organized into categories.
- Install applications through supported package sources.
- Update installed applications.
- Support for WinGet, GitHub Releases, and direct installers.
- Application definitions with source validation.
- Installation progress, retry, and update support.

### Windows Management

Manage supported Windows settings through a centralized interface.

- View available Windows tweaks.
- Read descriptions of individual settings.
- Enable or disable supported settings.
- Restore supported settings.
- Manage selected Windows preferences.

### Hardware & Driver Overview

Get an overview of your computer's hardware and driver information.

- Hardware inventory.
- CPU, GPU, memory, and system information.
- Driver information.
- Overview of detected hardware and driver status.

### System Transfer

Move supported configuration information between computers.

1. Scan the source PC.
2. Export the selected information into a transfer file.
3. Move the file to another computer.
4. Apply the supported configuration on the destination PC.

System transfer does not migrate hardware drivers or pin application versions.

### Profiles & Backups

Keep application selections and supported configuration data organized.

- Create and manage profiles.
- Save application selections.
- Import and export supported configuration data.
- Create backups.
- Restore supported backup data.

### Command Line Interface

Launcher also provides command-line functionality for application management.

```powershell
launcher.exe list
launcher.exe plan <app>
launcher.exe install <app>
```

## Application Catalog

The application catalog contains more than 80 application definitions.

Applications are organized into categories, including:

| Category      | Purpose                                  |
| ------------- | ---------------------------------------- |
| Browsers      | Web browsers and internet tools          |
| Gaming        | Gaming platforms and gaming utilities    |
| Communication | Messaging and communication applications |
| Security      | Security and network tools               |
| Utilities     | Everyday Windows utilities               |
| Multimedia    | Audio, video, and creative applications  |
| Development   | Developer tools and programming software |

The catalog can be expanded with additional application definitions.

## Installation

### Download

The recommended way to get Launcher is through GitHub Releases.

[**Download the latest release**](https://github.com/4M4RAmar/Launcher/releases/latest)

1. Download `Launcher-windows-x64.zip`.
2. Extract the archive to a folder of your choice.
3. Keep the `apps` directory alongside the executable.
4. Run `launcher-ui.exe`.

Launcher is designed to be portable and does not require a traditional installation wizard.

### Requirements

- Windows 10 or Windows 11.
- 64-bit Windows.
- Internet connection for online downloads and updates.
- WinGet (Microsoft App Installer).
- Administrator privileges for operations that require elevated permissions.

## Security

Security and user control are important parts of Launcher.

Current security-related mechanisms include:

- Validation of application definitions.
- Approval requirements for non-built-in application definitions.
- SHA-256 verification for supported GitHub downloads.
- Publisher signature verification for supported direct installers.
- WinGet-managed application installation.
- Backup functionality for supported configuration data.

### Important Notice

Launcher can install software and modify Windows settings. These operations may affect your system.

Always:

- Review application sources before installation.
- Read descriptions of Windows modifications.
- Create backups before significant changes.
- Use trusted application sources.
- Verify that you understand the operation before approving it.

The project is provided without warranty.

## Privacy

Launcher is designed as a local Windows utility.

Some functionality requires an internet connection, including application downloads, release information, updates, and application icons.

Application icons for applications that are not installed may be retrieved from Google's favicon service or GitHub.

Launcher does not imply that all operations are offline. Refer to the source code and application definitions for details about external connections.

## About the Project

Launcher started with a simple problem: I couldn't find a Windows setup and management tool that worked the way I wanted it to.

I wanted one application that could help me prepare a fresh Windows installation, install my preferred software, manage system settings, inspect hardware, and make it easier to move selected configurations between computers.

I looked for existing solutions, but none of them fully matched what I had in mind.

So I decided to build my own.

**Launcher is a personal project built through vibe coding and AI-assisted development.** I used AI as part of the development process to help turn an idea into a working application, while continuously shaping the features, structure, interface, and direction of the project.

It started as a personal solution to a problem I had. Eventually, I decided to share it publicly in the hope that it might be useful to someone else too.

This is an evolving project, and there is still plenty of room to improve it.

## Contributing

Feedback, bug reports, suggestions, and contributions are welcome.

If you find a problem or have an idea for a new feature, please open an issue:

[**Report an issue**](https://github.com/4M4RAmar/Launcher/issues)

## License

The Launcher source code is distributed under the MIT License.

The project uses Slint for its graphical interface. Slint has separate licensing terms. See the [Slint licensing information](https://slint.dev/).

---

\<p align="center">
&#x20; \*\*Launcher\*\*

One place to set up and manage your Windows PC.

Made to solve a personal problem. Shared in case it solves yours too.

\</p>
