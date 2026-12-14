use launcher::*;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = root();
    let cmd = args.first().map_or("", String::as_str);
    if !root.join("apps").is_dir() {
        println!("Folder 'apps' is missing. Put it next to launcher.exe.");
        std::process::exit(1);
    }
    if cmd == "list" {
        list_apps(&root).iter().for_each(|id| println!("{id}"));
        return;
    }
    if !matches!(cmd, "plan" | "install") || args.len() < 2 {
        println!("Usage: launcher list | plan <app>... | install <app>...");
        return;
    }
    let mut failed = false;
    for id in &args[1..] {
        let msg = run(&root, id, cmd == "install", &|s| println!("{id}: {s}")).unwrap_or_else(|e| {
            failed = true;
            format!("ERROR: {e}")
        });
        println!("{id}: {msg}");
        log(&root, &format!("{id}: {msg}"));
    }
    if failed {
        std::process::exit(1);
    }
}
