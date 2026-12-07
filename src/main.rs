//! sigmaos-xapp-thumbnailers — thumbnailer registry CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_xapp_thumbnailers::ThumbnailerRegistry`.
//! Persists to `$XDG_STATE_HOME/sigmaos/thumbnailers.json`.

use sigmaos_xapp_thumbnailers::{Thumbnailer, ThumbnailerRegistry};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{exit, Command};

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/thumbnailers.json")
}

fn load() -> ThumbnailerRegistry {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(r) = ThumbnailerRegistry::from_json(&text) {
                return r;
            }
        }
    }
    ThumbnailerRegistry::new()
}

fn save(r: &ThumbnailerRegistry) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    fs::write(&path, r.to_json().map_err(|e| e.to_string())?)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-xapp-thumbnailers <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <mime> <command-template>   placeholders: {{file}} {{size}} {{out}}");
    eprintln!("  remove <mime>");
    eprintln!("  list");
    eprintln!("  lookup <mime>");
    eprintln!("  render <mime> <file> [size] [out]");
    eprintln!("  run <mime> <file> [size] [out]   execute rendered command");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() != 3 {
                    return Err(
                        "usage: sigmaos-xapp-thumbnailers add <mime> <command-template>".into(),
                    );
                }
                let t = Thumbnailer::new(&args[1], &args[2]).map_err(|e| e.to_string())?;
                let mut r = load();
                r.add(t).map_err(|e| e.to_string())?;
                save(&r)?;
                println!("thumbnailer for '{}' added", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-xapp-thumbnailers remove <mime>".into());
                }
                let mut r = load();
                r.remove(&args[1]).map_err(|e| e.to_string())?;
                save(&r)?;
                println!("thumbnailer for '{}' removed", args[1]);
            }
            "list" => {
                for m in load().mimes() {
                    println!("{m}");
                }
            }
            "lookup" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-xapp-thumbnailers lookup <mime>".into());
                }
                let r = load();
                match r.lookup(&args[1]) {
                    Some(t) => println!("{} -> {}", t.mimetype, t.command),
                    None => println!("(no thumbnailer)"),
                }
            }
            "render" | "run" => {
                if args.len() < 3 {
                    return Err(format!(
                        "usage: sigmaos-xapp-thumbnailers {} <mime> <file> [size] [out]",
                        args[0]
                    ));
                }
                let r = load();
                let t = r
                    .lookup(&args[1])
                    .ok_or_else(|| format!("no thumbnailer for {}", args[1]))?
                    .clone();
                let size: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(128);
                let out = args
                    .get(4)
                    .cloned()
                    .unwrap_or_else(|| format!("{}.png", args[2]));
                let cmdline = t.render(&args[2], size, &out);
                if args[0] == "render" {
                    println!("{cmdline}");
                } else {
                    println!("+ {cmdline}");
                    let status = Command::new("sh")
                        .arg("-c")
                        .arg(&cmdline)
                        .status()
                        .map_err(|e| format!("failed to run command: {e}"))?;
                    exit(status.code().unwrap_or(1));
                }
            }
            "path" => println!("{}", state_path().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-xapp-thumbnailers: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
