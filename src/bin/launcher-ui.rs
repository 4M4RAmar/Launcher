#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use launcher::*;
use slint::{Model, ModelRc, SharedString, VecModel, Weak};
use std::{rc::Rc, sync::{Arc, Mutex}, thread};

slint::slint! {
    import { CheckBox, Switch, Button, ComboBox, LineEdit, ScrollView, Palette } from "std-widgets.slint";
    export struct Row { id: string, name: string, status: string, checked: bool, failed: bool, icon: image, has-icon: bool, installed: bool, glyph: string, index: int, category: string, details: string, update: bool, trusted: bool }
    export struct Dev { name: string, info: string, status: string, warn: bool, link: string }
    export struct Tweak { id: string, name: string, current: bool, wanted: bool, error: string, header: string, info: string, link: string, restorable: bool }
    export struct Snap { name: string, text: string }
    export struct Pc { name: string, os: string, cpu: string, cpu-load: int, gpu: string, ram: int, ram-used: int, disk: int, disk-used: int }
    component Card inherits Rectangle {
        in property <string> title;
        in property <string> value;
        in property <string> note;
        in property <int> percent: -1;
        background: #1b1e27; border-radius: 14px; border-width: 1px; border-color: #2a2e3b;
        height: 108px; horizontal-stretch: 1; preferred-width: 0px;
        VerticalLayout {
            padding: 14px; spacing: 6px;
            Text { text: title; color: #9aa0b0; font-size: 12px; }
            Text { text: value; color: white; font-size: 17px; font-weight: 700; overflow: elide; }
            Text { text: note; color: #7f96ff; font-size: 12px; overflow: elide; }
            if percent >= 0: Rectangle { height: 4px; border-radius: 2px; background: #2a2e3b;
                Rectangle { x: 0; height: 100%; border-radius: 2px; width: parent.width * clamp(percent, 0, 100) / 100; background: #4f6ef7; } }
        }
    }
    export struct Move { key: string, header: string, title: string, note: string, on: bool }
    export struct Res { id: string, name: string, detail: string, status: string, kind: int }
    export component Main inherits Window {
        title: "Launcher";
        icon: @image-url("assets/launcher.png");
        preferred-width: 1040px; preferred-height: 680px;
        min-width: 900px; min-height: 560px;
        background: #14161c;
        in property <[Row]> rows;
        in property <[Row]> view;
        in-out property <string> search;
        in-out property <string> category: "All categories";
        in-out property <string> state: "All";
        property <string> selected;
        property <int> selected-index: -1;
        callback approve(int);
        in-out property <string> new-category: "Utilities";
        callback filter();
        in property <bool> busy;
        in property <string> message;
        in property <[string]> assets;
        in property <[string]> profiles;
        in-out property <string> profile-name;
        callback pick-profile(string);
        callback save-profile();
        in-out property <string> name;
        in-out property <string> link;
        in-out property <string> extra;
        in-out property <string> args;
        
        
        
        
        property <string> confirm;
        in property <[Snap]> snaps;
        callback backup-now();
        property <bool> creating;
        in-out property <string> viewing;
        in-out property <string> view-title: "Backup contents";
        callback backup-delete(string);
        callback backup-create(bool, bool, bool, bool);
        callback backup-view(string);
        callback backup-save-as(string);
        callback backup-import();
        in property <bool> popup;
        in property <string> popup-title;
        in property <string> popup-now;
        in property <int> percent;
        in property <[Res]> results;
        callback stop();
        callback close-popup();
        in property <bool> was-install;
        in property <int> found-updates;
        in property <int> found-errors;
        callback again(int);
        in property <[Move]> moves;
        in property <bool> suggest-drivers;
        callback save-system();
        callback load-system();
        callback pick-move(int, bool);
        callback apply-system();
        callback write-system();
        callback plan-system();
        in-out property <int> step;
        in property <string> move-info;
        in property <string> plan;
        callback mark-all(bool);
        callback export-config();
        callback import-config();
        in-out property <string> page: "home";
        in property <Pc> pc;
        in property <string> online: "Checking connection...";
        in property <string> logs;
        in property <int> installed-count;
        in property <int> update-count;
        in property <string> driver-state;
        in property <string> activity;
        callback home();
        callback check();
        callback backup-restore(string);
        callback backup-open(string);
        in property <[Tweak]> tweaks;
        callback want(int, bool);
        callback apply-tweaks();
        callback restore(int);
        in property <[Dev]> devices;
        in property <string> summary;
        callback scan();
        callback open-source(string);
        callback toggle(int, bool);
        callback start(bool);
        callback retry();
        callback update-all();
        callback find();
        callback add();
        init => { Palette.color-scheme = ColorScheme.dark; }
        HorizontalLayout {
        Rectangle {
            width: 190px; background: #101218;
            VerticalLayout {
                padding: 12px; spacing: 4px; alignment: LayoutAlignment.start;
                HorizontalLayout {
                    padding-bottom: 14px; spacing: 10px;
                    Image { source: @image-url("assets/launcher.png"); width: 34px; height: 34px; }
                    Text { text: "Launcher"; font-size: 20px; font-weight: 700; color: white; vertical-alignment: center; }
                }
                for tab in [{ id: "home", t: "Dashboard" }, { id: "apps", t: "Applications" }, { id: "settings", t: "Windows settings" },
                    { id: "hw", t: "Hardware" }, { id: "move", t: "System transfer" }, { id: "backup", t: "Backup" }, { id: "logs", t: "Logs" }, { id: "add", t: "+ Add app" }]:
                    Rectangle {
                        height: 38px; border-radius: 9px;
                        background: page == tab.id ? #252c48 : nav.has-hover ? #1b1e27 : transparent;
                        Rectangle { x: 0; width: 3px; height: 18px; border-radius: 2px; background: page == tab.id ? #4f6ef7 : transparent; }
                        Text { x: 14px; text: tab.t; color: page == tab.id ? white : #9aa0b0; }
                        nav := TouchArea { clicked => { page = tab.id; confirm = ""; home(); } }
                    }
            }
        }
        VerticalLayout {
            padding: 18px; spacing: 12px;
            HorizontalLayout {
                spacing: 12px;
                height: 36px;
                Text { text: page == "home" ? "System overview" : page == "apps" ? "Applications" : page == "settings" ? "Windows settings"
                    : page == "hw" ? "Hardware" : page == "move" ? "System transfer" : page == "backup" ? "Backup" : page == "logs" ? "Logs" : "Add app";
                    color: white; font-size: 22px; font-weight: 700; vertical-alignment: center; }
                Rectangle { horizontal-stretch: 1; }
                LineEdit { width: 280px; placeholder-text: "Search apps..."; text <=> search; edited => { page = "apps"; filter(); } }
            }
            if page == "home": VerticalLayout {
                spacing: 10px; alignment: LayoutAlignment.start;
                Text { text: pc.name == "" ? "Reading PC information..." : pc.name + "  |  " + pc.os; color: #9aa0b0; }
                HorizontalLayout {
                    spacing: 10px;
                    Card { title: "Installed from list"; value: installed-count; note: "Updates (GitHub): " + update-count; }
                    Card { title: "Drivers"; value: "Last scan"; note: driver-state; }
                    Card { title: "Backups"; value: snaps.length; note: snaps.length > 0 ? snaps[0].text : "none yet"; }
                }
                HorizontalLayout {
                    spacing: 8px;
                    Button { text: "Check for updates"; enabled: !busy; clicked => { check(); } }
                    Button { text: "Update installed"; enabled: !busy; clicked => { page = "apps"; update-all(); } }
                    Button { text: "Full backup"; enabled: !busy; clicked => { backup-now(); } }
                    Button { text: "Scan drivers"; enabled: !busy; clicked => { page = "hw"; scan(); } }
                }
                Text { text: "Recent activity"; color: #7f96ff; font-weight: 700; }
                Text { text: activity; color: #9aa0b0; font-size: 12px; wrap: word-wrap; }
            }
            if page == "move": VerticalLayout {
                spacing: 8px; alignment: LayoutAlignment.stretch;
                HorizontalLayout {
                    spacing: 8px; height: 34px;
                    Button { text: "Scan this PC"; enabled: !busy; clicked => { save-system(); } }
                    Button { text: "Load saved system"; enabled: !busy; clicked => { load-system(); } }
                    Rectangle { horizontal-stretch: 1; }
                    if step == 1: Button { text: "Save to file..."; primary: true; enabled: !busy; clicked => { write-system(); } }
                    if step == 2: Button { text: "Continue"; primary: true; enabled: !busy; clicked => { plan-system(); } }
                    if step == 3: Button { text: "Back"; clicked => { step = 2; } }
                    if step == 3: Button { text: "Start"; primary: true; enabled: !busy; clicked => { apply-system(); } }
                }
                Text { text: move-info; color: #c5c9d6; wrap: word-wrap; }
                if step == 0: Rectangle { vertical-stretch: 1; }
                if step == 1 || step == 2: ScrollView {
                    VerticalLayout {
                        spacing: 2px; alignment: LayoutAlignment.start;
                        for m[i] in moves: VerticalLayout {
                            if m.header != "": Text { text: m.header; color: #7f96ff; font-weight: 700; }
                            HorizontalLayout {
                                spacing: 10px;
                                CheckBox { width: 300px; text: m.title; checked: m.on; toggled => { pick-move(i, self.checked); } }
                                Text { text: m.note; color: #9aa0b0; font-size: 12px; vertical-alignment: center; overflow: elide; }
                            }
                        }
                    }
                }
                if step == 3: Text { text: plan; color: white; wrap: word-wrap; vertical-alignment: top; }
            }
            if page == "logs": ScrollView {
                VerticalLayout { alignment: LayoutAlignment.start;
                    Text { text: "The log is cleared automatically after 50 entries."; color: #ffb454; font-size: 12px; }
                    Text { text: logs; color: #c5c9d6; font-size: 12px; wrap: word-wrap; } }
            }
            if page == "hw": VerticalLayout {
                spacing: 8px;
                Button { text: "Scan"; primary: true; enabled: !busy; clicked => { scan(); } }
                Rectangle { background: #3a2c12; border-radius: 10px;
                    VerticalLayout { padding: 10px;
                        Text { color: #ffcf7a; wrap: word-wrap;
                            text: "Warning: do not install old driver packages if Wi-Fi, network, sound and graphics work normally. A newer date does not guarantee a better driver. Make a restore point before changing drivers."; } } }
                Text { text: summary; color: white; }
                ScrollView {
                    VerticalLayout {
                        spacing: 6px; alignment: LayoutAlignment.start;
                        for d in devices: Rectangle {
                            background: #1d2029; border-radius: 10px;
                            HorizontalLayout {
                                padding: 10px; spacing: 10px;
                                VerticalLayout {
                                    horizontal-stretch: 1;
                                    Text { text: d.name; color: white; overflow: elide; }
                                    Text { text: d.info; color: #9aa0b0; font-size: 11px; }
                                    Text { text: d.status; color: d.warn ? #ffb454 : #9aa0b0; wrap: word-wrap; }
                                }
                                Button { text: "Open source"; clicked => { open-source(d.link); } }
                            }
                        }
                    }
                }
            }
            if page == "apps" || page == "settings": HorizontalLayout {
                spacing: 8px;
                Text { text: "Profile:"; color: #9aa0b0; vertical-alignment: center; }
                ComboBox { model: profiles; current-index: -1; enabled: !busy; selected(v) => { pick-profile(v); } }
                LineEdit { placeholder-text: "Profile name"; text <=> profile-name; }
                Button { text: "Save selected"; enabled: !busy; clicked => { save-profile(); } }
            }
            if page == "backup": VerticalLayout {
                spacing: 8px;
                HorizontalLayout {
                    spacing: 8px;
                    Button { text: "Create backup..."; primary: true; enabled: !busy;
                        clicked => {
                            if (snaps.length >= 10) {
                                view-title = "Backup limit reached";
                                viewing = "You already have 10 backups. Delete an old one, then create a new one.";
                            } else { creating = true; }
                        } }
                    Button { text: "Import backup..."; enabled: !busy; clicked => { backup-import(); } }
                    Text { text: snaps.length + " of 10 backups"; color: snaps.length >= 10 ? #ffb454 : #9aa0b0; vertical-alignment: center; }
                }
                ScrollView {
                    VerticalLayout {
                        spacing: 6px; alignment: LayoutAlignment.start;
                        if snaps.length == 0: Text { text: "No backups yet."; color: #9aa0b0; }
                        for b in snaps: HorizontalLayout {
                            spacing: 8px;
                            Text { text: b.text; color: white; vertical-alignment: center; horizontal-stretch: 1; overflow: elide; }
                            Button { text: "View"; clicked => { view-title = "Backup contents"; backup-view(b.name); } }
                            Button { text: confirm == "del-" + b.name ? "Confirm delete" : "Delete"; enabled: !busy;
                                clicked => { if (confirm == "del-" + b.name) { confirm = ""; backup-delete(b.name); } else { confirm = "del-" + b.name; } } }
                            Button { text: "Save as..."; enabled: !busy; clicked => { backup-save-as(b.name); } }
                            Button { text: "Folder"; clicked => { backup-open(b.name); } }
                            Button { text: confirm == b.name ? "Confirm restore" : "Restore"; enabled: !busy;
                                clicked => { if (confirm == b.name) { confirm = ""; backup-restore(b.name); } else { confirm = b.name; } } }
                        }
                    }
                }
            }
            if page == "settings": ScrollView {
                VerticalLayout {
                    spacing: 6px; alignment: LayoutAlignment.start;
                    for t[i] in tweaks: VerticalLayout {
                      spacing: 4px;
                      if t.header != "": Text { text: t.header; color: #7f96ff; font-size: 17px; font-weight: 700; }
                      Rectangle {
                        background: #1d2029; border-radius: 10px;
                        HorizontalLayout {
                            padding: 12px; spacing: 12px;
                            VerticalLayout {
                                horizontal-stretch: 1;
                                Text { text: t.name; color: white; font-weight: 600; }
                                Text { text: t.info; color: #c5c9d6; font-size: 12px; wrap: word-wrap; }
                                Text { text: t.error != "" ? t.error : t.link != "" ? "Changed in Windows Settings" : (t.current ? "Now: on" : "Now: off") + (t.wanted != t.current ? "  →  will be " + (t.wanted ? "on" : "off") : "");
                                    color: t.error != "" ? #ff8589 : t.wanted != t.current ? #ffb454 : #9aa0b0; font-size: 12px; }
                            }
                            if t.restorable: Button { text: "Restore previous"; enabled: !busy; clicked => { restore(i); } }
                            if t.link != "": Button { text: "Open"; clicked => { open-source(t.link); } }
                            if t.link == "": Switch { text: t.wanted ? "Enable" : "Disable"; checked: t.wanted; enabled: !busy; toggled => { want(i, self.checked); } }
                        }
                      }
                    }
                }
            }
            if page == "apps": HorizontalLayout {
                spacing: 8px;
                ComboBox { model: ["All categories", "Gaming", "Browser", "Communication", "Security", "Utilities", "Development", "Multimedia"];
                    current-value <=> category; selected => { filter(); } }
                ComboBox { model: ["All", "Installed", "Not installed", "Update available"];
                    current-value <=> state; selected => { filter(); } }
            }
            if page == "apps": ScrollView {
                property <int> cols: max(1, floor(self.visible-width / 126px));
                viewport-height: ceil(view.length / cols) * 136px;
                for row[i] in view: Rectangle {
                    x: mod(i, parent.cols) * 126px;
                    y: floor(i / parent.cols) * 136px;
                    width: 118px; height: 128px;
                    border-radius: 14px;
                    border-width: 2px;
                    border-color: row.failed ? #e5484d : row.checked ? #4f6ef7 : transparent;
                    background: row.checked ? #252c48 : touch.has-hover ? #262a35 : #1d2029;
                    touch := TouchArea { enabled: !busy; clicked => { selected = row.details; selected-index = row.index; toggle(row.index, !row.checked); } }
                    VerticalLayout {
                        padding: 6px; spacing: 4px; alignment: center;
                        HorizontalLayout {
                            alignment: center;
                            Rectangle {
                                width: 42px; height: 42px; border-radius: 10px;
                                background: row.has-icon ? transparent : #3a4160;
                                if row.has-icon: Image { source: row.icon; width: 42px; height: 42px; }
                                if !row.has-icon: Text { text: row.glyph; font-size: 20px; color: white; }
                            }
                        }
                        Text { text: row.name; color: white; font-weight: 600; horizontal-alignment: center; overflow: elide; }
                        Text { text: row.status; color: row.failed ? #ff8589 : #9aa0b0; font-size: 11px;
                            horizontal-alignment: center; wrap: word-wrap; height: 30px; overflow: elide; }
                    }
                }
            }
            if page == "add": VerticalLayout {
                spacing: 8px; alignment: LayoutAlignment.start;
                Text { text: "1. Paste a GitHub repository or a direct link to an installer (.exe)"; color: #9aa0b0; }
                HorizontalLayout {
                    spacing: 8px;
                    LineEdit { placeholder-text: "https://..."; text <=> link; horizontal-stretch: 1; }
                    Button { text: "Check link"; primary: true; enabled: !busy; clicked => { find(); } }
                }
                if assets.length > 0: HorizontalLayout { spacing: 8px;
                    Text { text: "Release file:"; color: #9aa0b0; vertical-alignment: center; }
                    ComboBox { model: assets; current-value <=> extra; } }
                Text { text: "2. Check the details"; color: #9aa0b0; }
                LineEdit { placeholder-text: "Name, exactly as in Settings → Apps"; text <=> name; }
                LineEdit { placeholder-text: "Signature publisher (direct link) or release file name (GitHub)"; text <=> extra; }
                LineEdit { placeholder-text: "Silent install parameters, e.g. /S"; text <=> args; }
                ComboBox { model: ["Gaming", "Browser", "Communication", "Security", "Utilities", "Development", "Multimedia"]; current-value <=> new-category; }
                Button { text: "3. Add app"; primary: true; enabled: !busy; clicked => { add(); } }
            }
            if page == "apps" && selected != "": HorizontalLayout {
                spacing: 8px;
                Text { text: selected; color: #c5c9d6; font-size: 12px; wrap: word-wrap; horizontal-stretch: 1; }
                if selected-index >= 0 && !rows[selected-index].trusted: Button { text: "Approve source"; clicked => { approve(selected-index); } }
            }
            HorizontalLayout {
                spacing: 8px;
                Text { text: message; color: #9aa0b0; vertical-alignment: center; horizontal-stretch: 1; wrap: word-wrap; }
                if page == "settings": Button { text: "Apply changes"; primary: true; enabled: !busy; clicked => { apply-tweaks(); } }
                if page == "apps": Button { text: "Update installed"; enabled: !busy; clicked => { update-all(); } }
                if page == "apps": Button { text: "Retry failed"; enabled: !busy; clicked => { retry(); } }
                if page == "apps": Button { text: "Select all"; enabled: !busy; clicked => { mark-all(true); } }
                if page == "apps": Button { text: "Deselect all"; enabled: !busy; clicked => { mark-all(false); } }
                if suggest-drivers && !busy: Button { text: "Check drivers"; clicked => { page = "hw"; scan(); } }
                if page == "apps": Button { text: "Preview"; enabled: !busy; clicked => { start(false); } }
                if page == "apps": Button { text: "Install selected"; primary: true; enabled: !busy; clicked => { start(true); } }
            }
            Rectangle { height: 1px; background: #2a2e3b; }
            Text { text: online + (pc.name == "" ? "" : "   |   " + pc.name) + (busy ? "   |   Working..." : "   |   Ready"); color: #6f7585; font-size: 11px; }
        }
        }
        if viewing != "": Rectangle {
            background: #000000b0;
            TouchArea { }
            Rectangle {
                width: min(parent.width - 60px, 700px); height: min(parent.height - 60px, 520px);
                background: #161922; border-radius: 16px;
                VerticalLayout {
                    padding: 18px; spacing: 10px;
                    Text { text: view-title; color: white; font-size: 18px; font-weight: 700; }
                    ScrollView { VerticalLayout { alignment: LayoutAlignment.start; Text { text: viewing; color: #c5c9d6; wrap: word-wrap; } } }
                    Button { text: "Close"; clicked => { viewing = ""; } }
                }
            }
        }
        if creating: Rectangle {
            background: #000000b0;
            TouchArea { }
            Rectangle {
                width: 360px; height: 300px; background: #161922; border-radius: 16px;
                VerticalLayout {
                    padding: 18px; spacing: 8px;
                    Text { text: "What to back up"; color: white; font-size: 18px; font-weight: 700; }
                    s := CheckBox { text: "Windows settings"; checked: true; }
                    p := CheckBox { text: "Launcher profiles"; checked: true; }
                    a := CheckBox { text: "Installed programs list"; checked: true; }
                    d := CheckBox { text: "Driver versions"; checked: true; }
                    Button { text: "Select everything"; clicked => { s.checked = true; p.checked = true; a.checked = true; d.checked = true; } }
                    HorizontalLayout {
                        spacing: 8px; alignment: LayoutAlignment.end;
                        Button { text: "Cancel"; clicked => { creating = false; } }
                        Button { text: "Create"; primary: true; enabled: !busy;
                            clicked => { creating = false; backup-create(s.checked, p.checked, a.checked, d.checked); } }
                    }
                }
            }
        }
        if popup: Rectangle {
            background: #000000b0;
            TouchArea { }
            Rectangle {
                width: min(parent.width - 60px, 760px); height: min(parent.height - 60px, 520px);
                background: #161922; border-radius: 16px; border-width: 1px; border-color: #343a4d;
                VerticalLayout {
                    padding: 18px; spacing: 10px;
                    Text { text: popup-title; color: white; font-size: 18px; font-weight: 700; }
                    Text { text: popup-now; color: #c5c9d6; font-size: 12px; wrap: word-wrap; }
                    HorizontalLayout {
                        spacing: 10px;
                        VerticalLayout { alignment: LayoutAlignment.center; horizontal-stretch: 1;
                            Rectangle { height: 8px; border-radius: 4px; background: #2a2e3b;
                                Rectangle { x: 0; height: 100%; border-radius: 4px; background: #4f6ef7; width: parent.width * clamp(percent, 0, 100) / 100; } } }
                        Text { text: percent + "%"; color: white; }
                    }
                    ScrollView {
                        VerticalLayout {
                            spacing: 4px; alignment: LayoutAlignment.start;
                            for r in results: Rectangle {
                                background: #1d2029; border-radius: 8px;
                                border-width: r.kind > 0 ? 1px : 0px;
                                border-color: r.kind >= 2 ? #e5484d : #ffb454;
                                VerticalLayout {
                                    padding: 8px; spacing: 2px;
                                    HorizontalLayout {
                                        Text { text: r.name; color: white; font-weight: 600; horizontal-stretch: 1; }
                                        Text { text: r.status; font-size: 12px; color: r.kind >= 2 ? #ff8589 : r.kind == 1 ? #ffb454 : #7fd6a0; }
                                    }
                                    Text { text: r.detail; color: #9aa0b0; font-size: 11px; wrap: word-wrap; }
                                }
                            }
                        }
                    }
                    if suggest-drivers && !busy: Text { text: "New system? Check the drivers on the Hardware page."; color: #ffb454; }
                    HorizontalLayout {
                        alignment: LayoutAlignment.end; spacing: 8px;
                        if busy: Button { text: "Stop after this one"; clicked => { stop(); } }
                        if !busy && !was-install && found-updates > 0: Button { text: "Update (" + found-updates + ")"; primary: true; clicked => { again(1); } }
                        if !busy && found-errors > 0: Button { text: "Try again (" + found-errors + ")"; primary: true; clicked => { again(2); } }
                        if !busy: Button { text: "Close"; clicked => { close-popup(); } }
                    }
                }
            }
        }
    }
}

fn source_of(app: &App) -> String {
    match &app.source {
        Source::Github { repo, .. } => format!("GitHub: {repo}"),
        Source::Url { url, .. } => url.split('/').nth(2).unwrap_or("direct link").to_string(),
        Source::Winget { id } => format!("WinGet: {id}"),
        Source::Setting { .. } => "Windows".into(),
    }
}

/// Set by "Zaustavi"; checked between apps, never in the middle of an installer.
static STOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn row(id: &str) -> Row {
    let mut r = Row { category: "Utilities".into(), id: id.into(), name: id.into(), glyph: "?".into(), ..Default::default() };
    match load_app(&root(), id) {
        Ok(app) => {
            let package = matches!(app.source, Source::Winget { .. });
            let version = if package { None } else { installed_version(&app) };
            if matches!(app.source, Source::Setting { .. }) {
                r.glyph = "W".into();
                r.status = if version.is_some() { "on" } else { "Windows setting" }.into();
                r.name = app.name.into();
                return r;
            }
            r.installed = version.is_some();
            r.status = version.map_or("not installed".into(), |v| format!("installed ({v})")).into();
            r.trusted = security::trusted(id, &app);
            if package {
                r.status = "checking...".into();
            }
            r.glyph = app.name.chars().next().map(String::from).unwrap_or_default().into();
            r.category = app.category.into();
            r.name = app.name.into();
        }
        Err(e) => r.status = format!("invalid definition: {e}").into(),
    }
    r
}

fn show_icon(r: &mut Row, path: &std::path::Path) {
    if let Ok(image) = slint::Image::load_from_path(path) {
        r.icon = image;
        r.has_icon = true;
    }
}

/// Icons are slow to extract the first time, so they arrive in the background.
fn load_icons(ui: &Main) {
    let ids: Vec<String> = ui.get_rows().iter().map(|r| r.id.to_string()).collect();
    let weak = ui.as_weak();
    let list = generation();
    thread::spawn(move || {
        for (i, id) in ids.into_iter().enumerate() {
            let Ok(app) = load_app(&root(), &id) else { continue };
            if let Some(path) = icon(&root(), &id, &app) {
                post(&weak, move |ui| if generation() == list { edit(&ui, i, |r| show_icon(r, &path)) });
            }
        }
    });
}

fn edit(ui: &Main, i: usize, change: impl FnOnce(&mut Row)) {
    if let Some(mut r) = ui.get_rows().row_data(i) {
        change(&mut r);
        ui.get_rows().set_row_data(i, r);
        refilter(ui);
    }
}

fn refilter(ui: &Main) {
    let (search, category, state) = (ui.get_search().to_lowercase(), ui.get_category(), ui.get_state());
    let view: Vec<Row> = ui.get_rows().iter()
        .filter(|r| r.name.to_lowercase().contains(&search))
        .filter(|r| category == "All categories" || r.category == category)
        .filter(|r| match state.as_str() {
            "Installed" => r.installed,
            "Not installed" => !r.installed,
            "Update available" => r.update,
            _ => true,
        })
        .collect();
    ui.set_view(ModelRc::from(Rc::new(VecModel::from(view))));
    ui.set_installed_count(ui.get_rows().iter().filter(|r| r.installed).count() as i32);
    ui.set_update_count(ui.get_rows().iter().filter(|r| r.update).count() as i32);
}

fn details(app: &App, download: Option<u64>) -> String {
    let source = match &app.source {
        Source::Github { repo, .. } => format!("GitHub Releases ({repo})"),
        Source::Url { url, .. } => format!("Direct HTTPS ({})", url.split('/').nth(2).unwrap_or("?")),
        Source::Setting { .. } => "Windows".into(),
        Source::Winget { id } => format!("WinGet ({id})"),
    };
    let mut text = format!("{}  |  {}  |  Source: {source}", app.name, app.category);
    if let Source::Url { publisher, .. } = &app.source {
        text += &format!("  |  Signature: {publisher}");
    }
    if !app.args.is_empty() {
        text += &format!("  |  Parameters: {}", app.args.join(" "));
    }
    if let Some(e) = find_entry(app) {
        text += &format!("  |  Version: {}  |  Publisher: {}", e.version, e.publisher);
        if e.size_kb > 0 {
            text += &format!("  |  Installed size: {} MB", e.size_kb / 1024);
        }
    }
    if let Some(bytes) = download {
        text += &format!("  |  Download: {} MB", bytes / 1_048_576);
    }
    text
}

/// Runs after start: only GitHub tells us the newest version.
fn check_updates(ui: &Main) {
    let ids: Vec<(usize, String)> = ui.get_rows().iter().map(|r| r.id.to_string()).enumerate().collect();
    let weak = ui.as_weak();
    let list = generation();
    thread::spawn(move || {
        for (i, id) in ids {
            let Ok(app) = load_app(&root(), &id) else { continue };
            let installed = installed_version(&app);
            let release = if matches!(app.source, Source::Github { .. }) { resolve(&app).ok() } else { None };
            let package_update = match &app.source {
                Source::Winget { id } if winget::has_update(id) => Some("WinGet".to_string()),
                _ => None,
            };
            let newer = match (&installed, &release) {
                (Some(v), Some(r)) if !is_current(v, r.version.as_deref(), app.version_skip) => r.version.clone(),
                _ => None,
            };
            let newer = newer.or(package_update);
            let text = details(&app, release.and_then(|r| r.size));
            let package = matches!(app.source, Source::Winget { .. });
            post(&weak, move |ui| if generation() == list && !ui.get_busy() { edit(&ui, i, |r| {
                r.details = text.into();
                if package {
                    r.installed = installed.is_some();
                    r.status = installed.as_ref().map_or("not installed".into(), |v| format!("installed ({v})")).into();
                }
                if let Some(v) = newer {
                    r.update = true;
                    r.status = format!("update available: {v}").into();
                }
            }) });
        }
    });
}

fn post(weak: &Weak<Main>, f: impl FnOnce(Main) + Send + 'static) {
    let _ = weak.upgrade_in_event_loop(f);
}

/// Runs the picked apps one by one on a worker thread.
fn work(ui: &Main, install: bool) {
    let jobs: Vec<(usize, String)> = ui.get_rows().iter().enumerate()
        .filter(|(_, r)| r.checked)
        .map(|(i, r)| (i, r.id.to_string()))
        .collect();
    if jobs.is_empty() {
        ui.set_message("Select at least one app.".into());
        return;
    }
    ui.set_busy(true);
    ui.set_message("".into());
    STOP.store(false, std::sync::atomic::Ordering::Relaxed);
    let results = Rc::new(VecModel::<Res>::default());
    ui.set_results(ModelRc::from(results));
    ui.set_popup(true);
    ui.set_was_install(install);
    ui.set_found_updates(0);
    ui.set_found_errors(0);
    ui.set_percent(0);
    ui.set_popup_title(if install { "Install and update" } else { "Scanning apps" }.into());
    ui.set_popup_now("Preparing...".into());
    let weak = ui.as_weak();
    thread::spawn(move || {
        let root = root();
        winget::refresh();
        let total = jobs.len();
        let (mut updates, mut errors) = (0, 0);
        let mut left: Vec<String> = jobs.iter().map(|(_, id)| id.clone()).collect();
        for (n, (i, id)) in jobs.into_iter().enumerate() {
            if STOP.load(std::sync::atomic::Ordering::Relaxed) {
                break;
            }
            // Saved before each app, so a restart or power cut keeps the rest.
            if install {
                let _ = config::save_pending(&root, &left);
            }
            let app = load_app(&root, &id).ok();
            let name = app.as_ref().map_or(id.clone(), |a| a.name.clone());
            let source = app.as_ref().map_or(String::new(), source_of);
            let old = app.as_ref().and_then(installed_version);
            let progress = |s: &str| {
                let status = SharedString::from(s);
                let now = SharedString::from(format!("{} of {total}: {name}  |  {s}  |  {source}", n + 1));
                let part = s.strip_suffix('%').and_then(|t| t.rsplit(' ').next()?.parse::<usize>().ok()).unwrap_or(0);
                let percent = ((n * 100 + part) / total) as i32;
                post(&weak, move |ui| {
                    ui.set_popup_now(now);
                    ui.set_percent(percent);
                    edit(&ui, i, |r| r.status = status);
                });
            };
            progress("checking...");
            let (msg, failed) = match run(&root, &id, install, &progress) {
                Ok(m) => (m, false),
                Err(e) => (format!("ERROR: {e}"), true),
            };
            log(&root, &format!("{id}: {msg}"));
            let now = app.as_ref().and_then(installed_version);
            let newer = match app.as_ref().map(|a| &a.source) {
                Some(Source::Winget { id }) if winget::has_update(id) => winget::available(id),
                _ => msg.strip_prefix("will install version: ").map(String::from),
            };
            let update = !install && !failed && old.is_some() && newer.is_some();
            let versions = match (&old, &now, &newer) {
                (Some(a), _, Some(b)) if !install => format!("old {a}  →  new {b}"),
                (Some(a), Some(b), _) if a != b => format!("old {a}  →  new {b}"),
                (_, Some(v), _) => format!("version {v}"),
                _ => "not installed".into(),
            };
            updates += usize::from(update);
            errors += usize::from(failed);
            let result = Res {
                id: id.clone().into(),
                name: name.clone().into(),
                detail: format!("{versions}  |  {source}").into(),
                status: if update { "needs update".into() } else { SharedString::from(msg.as_str()) },
                kind: if failed { 2 } else if update { 1 } else { 0 },
            };
            let done = ((n + 1) * 100 / total) as i32;
            post(&weak, move |ui| {
                if let Some(list) = ui.get_results().as_any().downcast_ref::<VecModel<Res>>() {
                    // Problems first, then updates.
                    let at = match result.kind {
                        2 => 0,
                        1 => list.iter().take_while(|r| r.kind == 2).count(),
                        _ => list.row_count(),
                    };
                    list.insert(at, result);
                }
                ui.set_percent(done);
                edit(&ui, i, |r| {
                    r.status = msg.into();
                    r.failed = failed;
                    r.installed = now.is_some();
                    r.update = update;
                });
            });
            if !failed {
                left.retain(|x| x != &id);
            }
        }
        let stopped = STOP.load(std::sync::atomic::Ordering::Relaxed);
        // After "Zaustavi" the user chose to stop, so nothing is left to resume.
        if install {
            let _ = config::save_pending(&root, if stopped { &[] } else { &left });
        }
        post(&weak, move |ui| {
            let end = if stopped { "Stopped" } else { "Done" };
            ui.set_popup_now(format!("{end}. To update: {updates}. Failed: {errors}.").into());
            load_icons(&ui);
            ui.set_found_updates(updates as i32);
            ui.set_found_errors(errors as i32);
            ui.set_busy(false);
            ui.set_message("Done.".into());
        });
    });
}

fn setting(id: &str) -> Option<(String, Vec<RegValue>)> {
    let app = load_app(&root(), id).ok()?;
    match app.source {
        Source::Setting { values, .. } => Some((app.name, values)),
        _ => None,
    }
}

fn edit_tweak(ui: &Main, i: usize, change: impl FnOnce(&mut Tweak)) {
    if let Some(mut t) = ui.get_tweaks().row_data(i) {
        change(&mut t);
        ui.get_tweaks().set_row_data(i, t);
    }
}

/// Grows on every reload; background results from an older list are dropped.
static GENERATION: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn generation() -> usize {
    GENERATION.load(std::sync::atomic::Ordering::SeqCst)
}

fn reload(ui: &Main) {
    GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let (mut rows, mut tweaks) = (Vec::new(), Vec::new());
    for id in list_apps(&root()) {
        if setting(&id).is_none() {
            let mut r = row(&id);
            r.index = rows.len() as i32;
            rows.push(r);
        } else if let Ok(app) = load_app(&root(), &id) {
            let on = installed_version(&app).is_some();
            let Source::Setting { values, info, risk, recommended, open } = app.source else { continue };
            let advice = match recommended { Some(true) => "on", Some(false) => "off", None => "your choice" };
            tweaks.push(Tweak {
                restorable: has_backup(&root(), &values),
                id: id.into(), name: app.name.into(), current: on, wanted: on, error: "".into(),
                header: app.category.into(),
                info: format!("{info}\nConsequence: {risk}\nRecommended: {advice}{}", values.iter()
                    .map(|v| format!("\nRegistry: {}\\{} (on {}, off {})", v.key, v.name, v.data, v.off))
                    .collect::<String>()).into(),
                link: if open.starts_with("ms-settings:") { open.into() } else { "".into() },
            });
        }
    }
    // Group by category; only the first row of a group keeps the header.
    tweaks.sort_by(|a, b| a.header.cmp(&b.header));
    let mut last = SharedString::new();
    for t in &mut tweaks {
        if t.header == last { t.header = "".into(); } else { last = t.header.clone(); }
    }
    ui.set_tweaks(ModelRc::from(Rc::new(VecModel::from(tweaks))));
    ui.set_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
    refilter(ui);
    load_icons(ui);
    check_updates(ui);
}

fn show_profiles(ui: &Main) {
    let names: Vec<SharedString> = list_profiles(&root()).into_iter().map(Into::into).collect();
    ui.set_profiles(ModelRc::from(Rc::new(VecModel::from(names))));
}

fn show_report(ui: &Main, report: hardware::Report) {
    let checked = report.checked;
    let mut drivers = report.drivers;
    drivers.sort_by_key(|d| (!d.problem, !d.newer, d.update.is_empty()));
    let devices: Vec<Dev> = drivers.into_iter().map(|d| {
        let status = if d.problem {
            "ERROR: device is not working or has no driver".into()
        } else if !d.update.is_empty() && d.newer {
            format!("NEWER: Windows Update has {}", d.update)
        } else if !d.update.is_empty() && d.version.starts_with("10.0.") {
            format!("OPTIONAL: the maker's driver exists, you use the Microsoft one. {}", d.update)
        } else if !d.update.is_empty() {
            "OPTIONAL: an older or unconfirmed package is offered, no need to install it".into()
        } else if checked {
            "Windows Update has nothing newer. The maker may have one.".into()
        } else {
            "UNKNOWN: Windows Update is not available".into()
        };
        Dev {
            info: format!("version {}  {}", hardware::shown_version(&d.id, &d.version), d.date).into(),
            warn: d.newer || d.problem,
            link: hardware::source(&d.id, !d.update.is_empty()).into(),
            status: status.into(),
            name: d.name.into(),
        }
    }).collect();
    let old = devices.iter().filter(|d| d.status.starts_with("NEWER")).count();
    let bad = devices.iter().filter(|d| d.status.starts_with("ERROR")).count();
    let secs = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs());
    let wu = if checked { "" } else { " (Windows Update unavailable)" };
    let _ = std::fs::create_dir_all(root().join("logs"));
    let _ = std::fs::write(root().join("logs/drivers.txt"),
        format!("newer drivers {old}, with errors {bad}{wu}, scanned {}", backup::date(secs)));
    ui.set_summary(report.summary.into());
    ui.set_devices(ModelRc::from(Rc::new(VecModel::from(devices))));
    ui.set_message("Nothing was installed, this is only an overview.".into());
}

fn refresh_home(ui: &Main) {
    ui.set_driver_state(std::fs::read_to_string(root().join("logs/drivers.txt")).unwrap_or_else(|_| "not scanned yet".into()).into());
    let log = std::fs::read_to_string(root().join("logs/launcher.log")).unwrap_or_default();
    let recent: Vec<String> = log.lines().rev()
        .filter(|l| !l.contains("before change"))
        .filter_map(|l| l.split_once(' '))
        .take(6)
        .map(|(t, text)| format!("{}  {text}", backup::date(t.parse().unwrap_or(0))))
        .collect();
    ui.set_activity(if recent.is_empty() { "No activity yet.".into() } else { recent.join("\n").into() });
    let all: Vec<String> = log.lines().rev().take(100).filter_map(|l| l.split_once(' '))
        .map(|(t, text)| format!("{}  {text}", backup::date(t.parse().unwrap_or(0))))
        .collect();
    ui.set_logs(if all.is_empty() { "No entries yet.".into() } else { all.join("\n").into() });
    show_backups(ui);
}

/// Read once, in the background.
fn load_pc(ui: &Main) {
    let weak = ui.as_weak();
    thread::spawn(move || {
        let online = if hardware::online() { "Online" } else { "Offline" };
        post(&weak, move |ui| ui.set_online(online.into()));
        let p = hardware::pc_info().unwrap_or_default();
        post(&weak, move |ui| ui.set_pc(Pc {
            name: p.name.into(), os: p.os.into(), cpu: p.cpu.into(), cpu_load: p.cpu_load, gpu: p.gpu.into(),
            ram: p.ram, ram_used: p.ram_used, disk: p.disk, disk_used: p.disk_used,
        }));
    });
}

/// Runs a backup job off the window thread, then refreshes the list.
fn background(ui: &Main, job: impl FnOnce() -> String + Send + 'static) {
    ui.set_busy(true);
    ui.set_message("Working...".into());
    let weak = ui.as_weak();
    thread::spawn(move || {
        let msg = job();
        post(&weak, move |ui| {
            show_backups(&ui);
            ui.set_busy(false);
            ui.set_message(msg.into());
        });
    });
}

fn show_backups(ui: &Main) {
    let snaps: Vec<Snap> = backup::list(&root()).into_iter().map(|(name, text)| Snap { name: name.into(), text: text.into() }).collect();
    ui.set_snaps(ModelRc::from(Rc::new(VecModel::from(snaps))));
}

fn show_system(ui: &Main, s: &transfer::System) {
    let mut list: Vec<Move> = Vec::new();
    let mut push = |header: &str, key: String, title: String, note: String, on: bool| {
        let first = !list.iter().any(|m| m.header == header);
        list.push(Move { key: key.into(), header: if first { header.into() } else { "".into() }, title: title.into(), note: note.into(), on });
    };
    for (id, on) in &s.settings {
        let name = load_app(&root(), id).map_or(id.clone(), |a| a.name);
        push("Windows settings", format!("s:{id}"), name, if *on { "on" } else { "off" }.into(), true);
    }
    let added = |a: &App| !matches!(a.source, Source::Winget { .. });
    for (id, app) in s.custom.iter().filter(|(_, a)| added(a)) {
        let kind = if s.apps.contains(id) { "a" } else { "d" };
        push("Apps you added", format!("{kind}:{id}"), app.name.clone(), source_of(app), true);
    }
    for id in s.apps.iter().filter(|id| !s.custom.get(*id).is_some_and(added)) {
        let local = load_app(&root(), id).ok();
        let Some(app) = s.custom.get(id).or(local.as_ref()) else { continue };
        push("Installed apps", format!("a:{id}"), app.name.clone(), source_of(app), true);
    }
    for name in &s.manual {
        push("Install by hand (no source)", "m:".into(), name.clone(), String::new(), false);
    }
    ui.set_moves(ModelRc::from(Rc::new(VecModel::from(list))));
}

fn main() -> std::result::Result<(), slint::PlatformError> {
    let ui = Main::new()?;
    reload(&ui);
    show_profiles(&ui);
    let w = ui.as_weak();
    ui.on_pick_profile(move |name| {
        let ui = w.unwrap();
        match load_profile(&root(), &name) {
            Ok(ids) => {
                let mut found = 0;
                for i in 0..ui.get_rows().row_count() {
                    edit(&ui, i, |r| {
                        r.checked = ids.iter().any(|id| id == r.id.as_str());
                        found += usize::from(r.checked);
                    });
                }
                for i in 0..ui.get_tweaks().row_count() {
                    edit_tweak(&ui, i, |t| {
                        t.wanted = t.current;
                        if ids.iter().any(|x| x == t.id.as_str()) {
                            t.wanted = true;
                            found += 1;
                        } else if ids.iter().any(|x| x.strip_prefix('!') == Some(t.id.as_str())) {
                            t.wanted = false;
                            found += 1;
                        }
                    });
                }
                ui.set_message(format!("Profile {name}: selected {found} of {}.", ids.len()).into());
                ui.set_profile_name(name);
            }
            Err(e) => ui.set_message(format!("Cannot load profile: {e}").into()),
        }
    });
    let w = ui.as_weak();
    ui.on_save_profile(move || {
        let ui = w.unwrap();
        let mut ids: Vec<String> = ui.get_rows().iter().filter(|r| r.checked).map(|r| r.id.to_string()).collect();
        // Settings are stored as "id" (enable) or "!id" (disable).
        ids.extend(ui.get_tweaks().iter().filter(|t| t.link.is_empty()).map(|t| if t.wanted { t.id.to_string() } else { format!("!{}", t.id) }));
        if ids.is_empty() {
            return ui.set_message("Select apps first.".into());
        }
        let name = ui.get_profile_name();
        match save_profile(&root(), &name, &ids) {
            Ok(()) => {
                show_profiles(&ui);
                ui.set_message(format!("Profile {name} saved.").into());
            }
            Err(e) => ui.set_message(format!("Not saved: {e}").into()),
        }
    });
    let w = ui.as_weak();
    ui.on_toggle(move |i, on| edit(&w.unwrap(), i as usize, |r| r.checked = on));
    let w = ui.as_weak();
    ui.on_start(move |install| work(&w.unwrap(), install));
    let w = ui.as_weak();
    ui.on_retry(move || {
        let ui = w.unwrap();
        for i in 0..ui.get_rows().row_count() {
            edit(&ui, i, |r| r.checked = r.failed);
        }
        work(&ui, true);
    });
    let w = ui.as_weak();
    ui.on_update_all(move || {
        let ui = w.unwrap();
        for i in 0..ui.get_rows().row_count() {
            edit(&ui, i, |r| r.checked = r.installed);
        }
        work(&ui, true);
    });
    let pending = config::load_pending(&root());
    if !pending.is_empty() {
        for i in 0..ui.get_rows().row_count() {
            edit(&ui, i, |r| r.checked = pending.iter().any(|id| id == r.id.as_str()));
        }
        ui.set_message("Installation was interrupted earlier. Click \"Install selected\" to continue.".into());
    }
    ui.on_open_source(|link| hardware::open(&link));
    let w = ui.as_weak();
    ui.on_scan(move || {
        let ui = w.unwrap();
        ui.set_busy(true);
        ui.set_message("Scanning, the Windows Update check can take a few minutes...".into());
        let weak = ui.as_weak();
        thread::spawn(move || {
            let report = hardware::scan().map_err(|e| e.to_string());
            post(&weak, move |ui| {
                ui.set_busy(false);
                match report {
                    Ok(report) => show_report(&ui, report),
                    Err(e) => ui.set_message(format!("Scan failed: {e}").into()),
                }
            });
        });
    });
    let w = ui.as_weak();
    ui.on_filter(move || refilter(&w.unwrap()));
    let w = ui.as_weak();
    ui.on_restore(move |i| {
        edit_tweak(&w.unwrap(), i as usize, |t| {
            let Some((_, values)) = setting(&t.id) else { return };
            match restore(&root(), &values) {
                Ok(()) => {
                    let on = load_app(&root(), &t.id).ok().and_then(|a| installed_version(&a)).is_some();
                    (t.current, t.wanted, t.restorable, t.error) = (on, on, false, "".into());
                }
                Err(e) => t.error = format!("ERROR: {e}").into(),
            }
        });
    });
    refresh_home(&ui);
    load_pc(&ui);
    let w = ui.as_weak();
    ui.on_home(move || refresh_home(&w.unwrap()));
    let w = ui.as_weak();
    ui.on_check(move || {
        let ui = w.unwrap();
        for i in 0..ui.get_rows().row_count() {
            edit(&ui, i, |r| r.checked = r.installed);
        }
        work(&ui, false);
    });
    ui.on_stop(|| STOP.store(true, std::sync::atomic::Ordering::Relaxed));
    let w = ui.as_weak();
    ui.on_close_popup(move || {
        let ui = w.unwrap();
        ui.set_popup(false);
        ui.set_suggest_drivers(false);
    });
    // 1 = update what the scan found, 2 = retry only what failed.
    let w = ui.as_weak();
    ui.on_again(move |kind| {
        let ui = w.unwrap();
        let ids: Vec<SharedString> = ui.get_results().iter().filter(|r| r.kind == kind).map(|r| r.id).collect();
        for i in 0..ui.get_rows().row_count() {
            edit(&ui, i, |r| r.checked = ids.contains(&r.id));
        }
        let install = kind == 1 || ui.get_was_install();
        work(&ui, install);
    });
    let w = ui.as_weak();
    ui.on_backup_view(move |name| {
        let text = backup::view(&root(), &name);
        w.unwrap().set_viewing(if text.is_empty() { "This backup is empty.".into() } else { text.into() });
    });
    let w = ui.as_weak();
    ui.on_backup_create(move |settings, profiles, programs, drivers| {
        let parts = [settings, profiles, programs, drivers];
        background(&w.unwrap(), move || match backup::create_parts(&root(), parts, "custom") {
            Ok(_) => "Backup created.".into(),
            Err(e) => format!("Backup failed: {e}"),
        });
    });
    let w = ui.as_weak();
    ui.on_backup_save_as(move |name| {
        let name = name.to_string();
        background(&w.unwrap(), move || match hardware::pick_folder("Where to save the backup") {
            Some(folder) => match backup::save_as(&root(), &name, &folder) {
                Ok(path) => format!("Saved to {}", path.display()),
                Err(e) => format!("Not saved: {e}"),
            },
            None => "Cancelled.".into(),
        });
    });
    let w = ui.as_weak();
    ui.on_backup_import(move || {
        background(&w.unwrap(), || match hardware::pick_folder("Choose a backup folder to import") {
            Some(folder) => match backup::import(&root(), &folder) {
                Ok(()) => "Backup imported.".into(),
                Err(e) => format!("Import failed: {e}"),
            },
            None => "Cancelled.".into(),
        });
    });
    let w = ui.as_weak();
    ui.on_backup_delete(move |name| {
        let name = name.to_string();
        background(&w.unwrap(), move || match backup::delete(&root(), &name) {
            Ok(()) => "Backup deleted.".into(),
            Err(e) => format!("Not deleted: {e}"),
        });
    });
    ui.on_backup_open(|name| hardware::open(&root().join("backups").join(name.as_str()).to_string_lossy()));
    let w = ui.as_weak();
    ui.on_backup_now(move || {
        let ui = w.unwrap();
        ui.set_busy(true);
        ui.set_message("Creating backup...".into());
        let weak = ui.as_weak();
        thread::spawn(move || {
            let msg = match backup::create(&root(), true) {
                Ok(_) => "Backup created.".to_string(),
                Err(e) => format!("Backup is incomplete: {e}"),
            };
            post(&weak, move |ui| {
                show_backups(&ui);
                ui.set_busy(false);
                ui.set_message(msg.into());
            });
        });
    });
    let w = ui.as_weak();
    ui.on_backup_restore(move |name| {
        let ui = w.unwrap();
        match backup::restore(&root(), &name) {
            Ok(n) => {
                reload(&ui);
                show_profiles(&ui);
                show_backups(&ui);
                ui.set_message(format!("Restored. Values changed: {n}.").into());
            }
            Err(e) => ui.set_message(format!("Restore failed: {e}").into()),
        }
    });
    let w = ui.as_weak();
    ui.on_approve(move |i| {
        let ui = w.unwrap();
        edit(&ui, i as usize, |r| match load_app(&root(), &r.id).and_then(|a| security::approve(&r.id, &a)) {
            Ok(()) => r.trusted = true,
            Err(e) => r.status = format!("ERROR: {e}").into(),
        });
    });
    let w = ui.as_weak();
    ui.on_export_config(move || {
        let ui = w.unwrap();
        ui.set_message(match config::export(&root()) {
            Ok(file) => format!("Exported to {}", file.display()).into(),
            Err(e) => format!("Export failed: {e}").into(),
        });
    });
    let w = ui.as_weak();
    ui.on_import_config(move || {
        let ui = w.unwrap();
        match config::import(&root()) {
            Ok((added, skipped)) => {
                reload(&ui);
                show_profiles(&ui);
                ui.set_message(format!("Imported: {added}, skipped: {skipped}. New apps need approval.").into());
            }
            Err(e) => ui.set_message(format!("Import failed: {e}").into()),
        }
    });
    // Marks what the current search and filters show.
    let w = ui.as_weak();
    ui.on_mark_all(move |on| {
        let ui = w.unwrap();
        let shown: Vec<usize> = ui.get_view().iter().map(|r| r.index as usize).collect();
        for i in shown {
            edit(&ui, i, |r| r.checked = on);
        }
    });
    let loaded = Arc::new(Mutex::new(transfer::System::default()));
    let (w, keep) = (ui.as_weak(), loaded.clone());
    ui.on_save_system(move || {
        let ui = w.unwrap();
        ui.set_busy(true);
        ui.set_step(0);
        ui.set_move_info("Scanning settings and installed apps...".into());
        let (weak, keep) = (ui.as_weak(), keep.clone());
        thread::spawn(move || {
            let found = transfer::scan(&root()).map_err(|e| e.to_string());
            post(&weak, move |ui| {
                ui.set_busy(false);
                match found {
                    Ok(s) => {
                        show_system(&ui, &s);
                        ui.set_move_info(format!("This PC: Windows {}. Untick what you do not want, then save.", s.windows).into());
                        ui.set_step(1);
                        *keep.lock().unwrap() = s;
                    }
                    Err(e) => ui.set_move_info(format!("Scan failed: {e}").into()),
                }
            });
        });
    });
    let (w, keep) = (ui.as_weak(), loaded.clone());
    ui.on_write_system(move || {
        let ui = w.unwrap();
        let on: Vec<String> = ui.get_moves().iter().filter(|m| m.on).map(|m| m.key.to_string()).collect();
        let has = |kind: &str, id: &str| on.contains(&format!("{kind}:{id}"));
        let mut s = keep.lock().unwrap();
        s.settings.retain(|id, _| has("s", id));
        s.apps.retain(|id| has("a", id));
        let apps = s.apps.clone();
        s.custom.retain(|id, _| apps.contains(id) || has("d", id));
        let Ok(text) = serde_json::to_string_pretty(&*s) else { return };
        let weak = ui.as_weak();
        ui.set_busy(true);
        thread::spawn(move || {
            let msg = match hardware::pick_file(true) {
                Some(file) => match config::write_atomic(&file, &text) {
                    Ok(()) => format!("Saved to {}", file.display()),
                    Err(e) => format!("Not saved: {e}"),
                },
                None => "Cancelled, nothing saved.".into(),
            };
            post(&weak, move |ui| { ui.set_busy(false); ui.set_move_info(msg.into()); });
        });
    });
    let (w, keep) = (ui.as_weak(), loaded.clone());
    ui.on_load_system(move || {
        let ui = w.unwrap();
        ui.set_busy(true);
        let (weak, keep) = (ui.as_weak(), keep.clone());
        thread::spawn(move || {
            let found = hardware::pick_file(false).map(|f| transfer::load(&root(), &f).map_err(|e| e.to_string()));
            let here = transfer::windows_version();
            post(&weak, move |ui| {
                ui.set_busy(false);
                match found {
                    Some(Ok(mut s)) => {
                        // This one exists only on Windows 10.
                        if here == 11 {
                            s.settings.remove("win-pozadinske");
                        }
                        show_system(&ui, &s);
                        let same = s.windows == here && here != 0;
                        let upgrade = s.windows == 10 && here == 11;
                        ui.set_move_info(if same {
                            format!("Saved on Windows {}, this PC is Windows {here}. Untick what you do not want, then Continue.", s.windows)
                        } else if upgrade {
                            "Saved on Windows 10, this PC is Windows 11. Allowed: apps are installed fresh, check the settings after the transfer.".to_string()
                        } else {
                            format!("Saved on Windows {}, this PC is Windows {here}. This direction is not allowed.", s.windows)
                        }.into());
                        ui.set_step(if same || upgrade { 2 } else { 0 });
                        *keep.lock().unwrap() = s;
                    }
                    Some(Err(e)) => ui.set_move_info(format!("Cannot load file: {e}").into()),
                    None => {}
                }
            });
        });
    });
    let w = ui.as_weak();
    ui.on_pick_move(move |i, on| {
        let ui = w.unwrap();
        if let Some(mut m) = ui.get_moves().row_data(i as usize) {
            m.on = on && m.key != "m:";
            ui.get_moves().set_row_data(i as usize, m);
        }
    });
    let w = ui.as_weak();
    ui.on_plan_system(move || {
        let ui = w.unwrap();
        let count = |kind: &str| ui.get_moves().iter().filter(|m| m.on && m.key.starts_with(kind)).count();
        ui.set_plan(format!("What happens now:\n\n1. A backup of current settings is made.\n2. {} Windows settings are applied.\n3. {} apps are checked and added to the launcher if missing.\n4. {} apps are installed, newest version. Installed ones are skipped or updated.\n5. You get a report.\n\nRecommended: keep the PC on power and online, close other programs, and check drivers afterwards. Drivers are never transferred.",
            count("s:"), count("a:") + count("d:"), count("a:")).into());
        ui.set_step(3);
    });
    let (w, keep) = (ui.as_weak(), loaded.clone());
    ui.on_apply_system(move || {
        let ui = w.unwrap();
        let system = keep.lock().unwrap();
        let chosen: Vec<String> = ui.get_moves().iter().filter(|m| m.on).map(|m| m.key.to_string()).collect();
        if let Err(e) = backup::create(&root(), false) {
            return ui.set_move_info(format!("Backup failed, nothing was changed: {e}").into());
        }
        let mut report = Vec::new();
        let mut note = |name: String, detail: &str, result: std::result::Result<(), String>| {
            let (status, kind) = match result { Ok(()) => ("done".to_string(), 0), Err(e) => (format!("ERROR: {e}"), 3) };
            log(&root(), &format!("{name}: {status}"));
            report.push(Res { id: "".into(), name: name.into(), detail: detail.into(), status: status.into(), kind });
        };
        for id in chosen.iter().filter_map(|k| k.strip_prefix("s:")) {
            let result = load_app(&root(), id).and_then(|app| apply(&root(), id, &app, system.settings[id]).map(|_| ()));
            note(id.to_string(), "Windows setting", result.map_err(|e| e.to_string()));
        }
        for id in chosen.iter().filter_map(|k| k.strip_prefix("a:").or(k.strip_prefix("d:"))) {
            if let Some(app) = system.custom.get(id) {
                note(app.name.clone(), "Added to launcher", transfer::add_custom(&root(), id, app).map_err(|e| e.to_string()));
            }
        }
        reload(&ui);
        let apps: Vec<&str> = chosen.iter().filter_map(|k| k.strip_prefix("a:")).collect();
        for i in 0..ui.get_rows().row_count() {
            edit(&ui, i, |r| r.checked = apps.contains(&r.id.as_str()));
        }
        ui.set_moves(ModelRc::default());
        ui.set_step(0);
        ui.set_move_info("Transfer started.".into());
        ui.set_suggest_drivers(true);
        if apps.is_empty() {
            ui.set_results(ModelRc::from(Rc::new(VecModel::from(report))));
            ui.set_popup_title("Transfer report".into());
            ui.set_popup_now("Done.".into());
            ui.set_percent(100);
            ui.set_found_updates(0);
            ui.set_found_errors(0);
            ui.set_popup(true);
        } else {
            work(&ui, true);
            if let Some(list) = ui.get_results().as_any().downcast_ref::<VecModel<Res>>() {
                report.into_iter().for_each(|r| list.push(r));
            }
        }
    });
    let w = ui.as_weak();
    ui.on_want(move |i, on| edit_tweak(&w.unwrap(), i as usize, |t| t.wanted = on));
    let w = ui.as_weak();
    ui.on_apply_tweaks(move || {
        let ui = w.unwrap();
        let mut changed = 0;
        if ui.get_tweaks().iter().any(|t| t.wanted != t.current) {
            // No backup, no change.
            if let Err(e) = backup::create(&root(), false) {
                return ui.set_message(format!("Backup failed, nothing was changed: {e}").into());
            }
            show_backups(&ui);
        }
        for i in 0..ui.get_tweaks().row_count() {
            edit_tweak(&ui, i, |t| {
                if t.wanted == t.current {
                    return;
                }
                match load_app(&root(), &t.id).and_then(|app| apply(&root(), &t.id, &app, t.wanted)) {
                    Ok(_) => {
                        t.current = t.wanted;
                        t.restorable = true;
                        t.error = "".into();
                        changed += 1;
                        log(&root(), &format!("{}: {}", t.id, if t.wanted { "enable" } else { "disable" }));
                    }
                    Err(e) => t.error = format!("ERROR: {e}").into(),
                }
            });
        }
        ui.set_message(format!("Changed: {changed}. Visible after sign-out or restart.").into());
    });
    let w = ui.as_weak();
    ui.on_find(move || {
        let ui = w.unwrap();
        let link = ui.get_link().trim().to_string();
        if !link.starts_with("https://") {
            return ui.set_message("Paste a link that starts with https://".into());
        }
        ui.set_busy(true);
        ui.set_message("Checking the link...".into());
        ui.set_assets(ModelRc::default());
        let weak = ui.as_weak();
        thread::spawn(move || {
            match github_repo(&link).filter(|_| !link.to_lowercase().ends_with(".exe")) {
                Some(repo) => {
                    let found = github_assets(&repo).map_err(|e| e.to_string());
                    post(&weak, move |ui| {
                        ui.set_busy(false);
                        match found {
                            Ok(list) if !list.is_empty() => {
                                let pick = list.iter().find(|n| n.to_lowercase().contains("setup")).unwrap_or(&list[0]).clone();
                                ui.set_name(repo.split('/').nth(1).unwrap_or("").into());
                                let list: Vec<SharedString> = list.into_iter().map(Into::into).collect();
                                ui.set_assets(ModelRc::from(Rc::new(VecModel::from(list))));
                                ui.set_extra(pick.into());
                                ui.set_message("Check the file and name, then add.".into());
                            }
                            Ok(_) => ui.set_message("The latest release has no .exe file.".into()),
                            Err(e) => ui.set_message(format!("Cannot read the release: {e}").into()),
                        }
                    });
                }
                None => {
                    let found = probe::link(&link).map_err(|e| e.to_string());
                    post(&weak, move |ui| {
                        ui.set_busy(false);
                        match found {
                            Ok(p) => {
                                ui.set_message(if p.publisher.is_empty() { "This installer is not signed, so it cannot be added." } else { "Details filled in. Check the name, then add." }.into());
                                ui.set_name(p.name.into());
                                ui.set_extra(p.publisher.into());
                                ui.set_args(p.args.into());
                            }
                            Err(e) => ui.set_message(e.to_string().into()),
                        }
                    });
                }
            }
        });
    });
    let w = ui.as_weak();
    ui.on_add(move || {
        let ui = w.unwrap();
        let (name, link, extra) = (ui.get_name().trim().to_string(), ui.get_link().trim().to_string(), ui.get_extra().trim().to_string());
        if name.is_empty() || extra.is_empty() || !link.starts_with("https://") {
            return ui.set_message("Check the link first, then fill in the name.".into());
        }
        let source = match github_repo(&link) {
            Some(repo) if !link.to_lowercase().ends_with(".exe") => Source::Github { repo, asset: extra },
            _ => Source::Url { url: link, publisher: extra },
        };
        let args = ui.get_args().split_whitespace().map(String::from).collect();
        let app = App { detect: name.clone(), name, args, version_skip: 0, source, category: ui.get_new_category().into() };
        match save_app(&root(), &app) {
            Ok(id) => {
                reload(&ui);
                ui.set_message(format!("Added: {id}").into());
            }
            Err(e) => ui.set_message(format!("Not added: {e}").into()),
        }
    });
    ui.run()
}
