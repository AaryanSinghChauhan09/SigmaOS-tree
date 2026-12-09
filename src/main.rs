//! tree — SigmaOS tree(1)-compatible directory listing.

use sigmaos_tree_lib as tree;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opts = tree::TreeOptions {
        dirs_first: true,
        ..Default::default()
    };
    let mut paths: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--" {
            paths.extend(args[i + 1..].iter().cloned());
            break;
        } else if let Some(rest) = a.strip_prefix("--exclude-pattern=") {
            opts.exclude = Some(rest.to_string());
        } else if let Some(rest) = a.strip_prefix("--include=") {
            opts.include = Some(rest.to_string());
        } else if a == "--noreport" {
            opts.no_report = true;
        } else if a == "--help" || a == "-h" {
            eprintln!(
                "Usage: tree [OPTION]... [DIR]...\n\
                 -a            all files, including hidden\n\
                 -d            directories only\n\
                 -L level      max display depth\n\
                 -f            full path prefix\n\
                 -I pattern    exclude matching entries\n\
                 -P pattern    include only matching files\n\
                 --noreport    omit the directory/file summary"
            );
            return ExitCode::SUCCESS;
        } else if a.starts_with('-') && a.len() > 1 {
            let mut it = a[1..].chars();
            for c in it.by_ref() {
                match c {
                    'a' => opts.all = true,
                    'd' => opts.dirs_only = true,
                    'f' => opts.full_path = true,
                    'L' => {
                        // -L may be attached (-L2) or separate (-L 2)
                        let val = if it.as_str().is_empty() {
                            i += 1;
                            args.get(i).cloned().unwrap_or_default()
                        } else {
                            it.as_str().to_string()
                        };
                        match tree::parse_depth(&val) {
                            Ok(d) => opts.max_depth = Some(d),
                            Err(e) => {
                                eprintln!("tree: {e}");
                                return ExitCode::from(1);
                            }
                        }
                        break;
                    }
                    'I' => {
                        let val = if it.as_str().is_empty() {
                            i += 1;
                            args.get(i).cloned().unwrap_or_default()
                        } else {
                            it.as_str().to_string()
                        };
                        opts.exclude = Some(val);
                        break;
                    }
                    'P' => {
                        let val = if it.as_str().is_empty() {
                            i += 1;
                            args.get(i).cloned().unwrap_or_default()
                        } else {
                            it.as_str().to_string()
                        };
                        opts.include = Some(val);
                        break;
                    }
                    _ => {
                        eprintln!("tree: invalid option -- '{c}'");
                        return ExitCode::from(1);
                    }
                }
            }
        } else {
            paths.push(a.clone());
        }
        i += 1;
    }
    if paths.is_empty() {
        paths.push(".".to_string());
    }
    let mut rc = ExitCode::SUCCESS;
    for p in &paths {
        let path = PathBuf::from(p);
        match tree::render_text(&path, &opts) {
            Ok(s) => print!("{s}"),
            Err(e) => {
                eprintln!("tree: {e}");
                rc = ExitCode::from(1);
            }
        }
    }
    rc
}
