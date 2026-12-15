//! SigmaOS-tree — tree(1)-compatible recursive directory listing.
//!
//! Renders a directory hierarchy using the classic `├──`/`└──`/`│` box
//! drawing characters, with `-a` (all entries), `-d` (directories only),
//! `-L` (max depth), `-f` (full path prefix), `-I`/`-P` glob filters, and
//! the trailing `N directories, M files` report.
//!
//! Part of the SigmaOS multi-repository component ecosystem. This crate
//! declares its interface in `COMPONENT.toml` (`provides` / `depends_on`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fs;
use std::path::{Path, PathBuf};

/// Errors raised by this component.
#[derive(Debug, thiserror::Error)]
pub enum ComponentError {
    /// I/O failure while scanning the tree.
    #[error("{path}: {source}")]
    Io {
        /// Path that failed.
        path: String,
        /// Underlying error.
        source: std::io::Error,
    },
    /// Invalid depth argument.
    #[error("invalid level depth: {0}")]
    BadDepth(String),
    /// Invalid command-line usage.
    #[error("{0}")]
    Usage(String),
}

/// Result alias for component operations.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// Options controlling tree output (subset of tree(1) flags).
#[derive(Debug, Clone, Default)]
pub struct TreeOptions {
    /// `-a`: include hidden (dot) entries.
    pub all: bool,
    /// `-d`: list directories only.
    pub dirs_only: bool,
    /// `-L N`: descend at most N levels (None = unlimited).
    pub max_depth: Option<u32>,
    /// `-f`: prefix each line with the full path.
    pub full_path: bool,
    /// `-I pattern`: exclude entries matching the glob.
    pub exclude: Option<String>,
    /// `-P pattern`: include only entries matching the glob.
    pub include: Option<String>,
    /// `--noreport`: suppress the trailing directory/file count.
    pub no_report: bool,
    /// Sort entries with directories first (tree default behaviour).
    pub dirs_first: bool,
}

/// A rendered tree plus summary counts.
#[derive(Debug, Default)]
pub struct TreeResult {
    /// Rendered lines (no trailing newline on the last).
    pub lines: Vec<String>,
    /// Number of directories listed (excluding the root).
    pub dir_count: usize,
    /// Number of non-directory entries listed.
    pub file_count: usize,
}

#[derive(Debug)]
struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    is_symlink: bool,
}

fn read_entries(dir: &Path, opts: &TreeOptions) -> ComponentResult<Vec<Entry>> {
    let rd = fs::read_dir(dir).map_err(|e| ComponentError::Io {
        path: dir.display().to_string(),
        source: e,
    })?;
    let mut out = Vec::new();
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().into_owned();
        if !opts.all && name.starts_with('.') {
            continue;
        }
        if name == "." || name == ".." {
            continue;
        }
        let ft = ent.file_type().ok();
        let is_dir = ft.map(|t| t.is_dir()).unwrap_or(false);
        let is_symlink = ft.map(|t| t.is_symlink()).unwrap_or(false);
        // -d keeps directories (and symlinks to dirs are shown as dirs by
        // upstream only with -l; we treat symlink-to-dir as non-dir here).
        if opts.dirs_only && !is_dir {
            continue;
        }
        if let Some(pat) = &opts.exclude {
            if glob_match(pat, &name) {
                continue;
            }
        }
        if let Some(pat) = &opts.include {
            // Files must match; directories are always kept so traversal
            // can find matches at deeper levels (like upstream -P).
            if !is_dir && !glob_match(pat, &name) {
                continue;
            }
        }
        out.push(Entry {
            name,
            path: ent.path(),
            is_dir,
            is_symlink,
        });
    }
    out.sort_by(|a, b| {
        if opts.dirs_first && a.is_dir != b.is_dir {
            return b.is_dir.cmp(&a.is_dir);
        }
        a.name.to_lowercase().cmp(&b.name.to_lowercase())
    });
    Ok(out)
}

fn glob_match(pat: &str, name: &str) -> bool {
    fn m(p: &[u8], s: &[u8]) -> bool {
        if p.is_empty() {
            return s.is_empty();
        }
        match p[0] {
            b'*' => (0..=s.len()).any(|i| m(&p[1..], &s[i..])),
            b'?' => !s.is_empty() && m(&p[1..], &s[1..]),
            c => !s.is_empty() && s[0] == c && m(&p[1..], &s[1..]),
        }
    }
    m(pat.as_bytes(), name.as_bytes())
}

fn display_name(e: &Entry, opts: &TreeOptions, root: &Path) -> String {
    let mut s = String::new();
    if opts.full_path {
        s.push_str(&e.path.to_string_lossy());
    } else {
        s.push_str(&e.name);
    }
    if e.is_symlink {
        // Show `name -> target` like tree does for links (target may be
        // unreadable; show link text best-effort).
        if let Ok(t) = fs::read_link(&e.path) {
            s.push_str(" -> ");
            s.push_str(&t.to_string_lossy());
        } else {
            s.push_str(" -> ?");
        }
    }
    if e.is_dir {
        s.push('/');
    }
    let _ = root;
    s
}

/// Render `root` as a tree. `root` itself is printed as the first line.
pub fn render(root: &Path, opts: &TreeOptions) -> ComponentResult<TreeResult> {
    if !root.exists() {
        return Err(ComponentError::Io {
            path: root.display().to_string(),
            source: std::io::Error::new(std::io::ErrorKind::NotFound, "no such file or directory"),
        });
    }
    let mut res = TreeResult::default();
    let root_label = if opts.full_path {
        root.to_string_lossy().into_owned()
    } else {
        root.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| root.to_string_lossy().into_owned())
            .trim_end_matches('/')
            .to_string()
    };
    let mut header = root_label;
    if root.is_dir() {
        header.push('/');
    }
    res.lines.push(header);

    fn walk(
        dir: &Path,
        prefix: &str,
        depth: u32,
        opts: &TreeOptions,
        res: &mut TreeResult,
        root: &Path,
    ) -> ComponentResult<()> {
        if let Some(max) = opts.max_depth {
            if depth >= max {
                return Ok(());
            }
        }
        let entries = read_entries(dir, opts)?;
        let n = entries.len();
        for (i, e) in entries.iter().enumerate() {
            let last = i + 1 == n;
            let connector = if last { "└── " } else { "├── " };
            let mut line = String::with_capacity(prefix.len() + 4 + e.name.len());
            line.push_str(prefix);
            line.push_str(connector);
            line.push_str(&display_name(e, opts, root));
            res.lines.push(line);
            if e.is_dir {
                res.dir_count += 1;
                let child_prefix = format!("{}{}", prefix, if last { "    " } else { "│   " });
                walk(&e.path, &child_prefix, depth + 1, opts, res, root)?;
            } else {
                res.file_count += 1;
            }
        }
        Ok(())
    }

    if root.is_dir() {
        walk(root, "", 0, opts, &mut res, root)?;
    }
    Ok(res)
}

/// Render to a single string including the report line (unless suppressed).
pub fn render_text(root: &Path, opts: &TreeOptions) -> ComponentResult<String> {
    let r = render(root, opts)?;
    let mut out = r.lines.join("\n");
    if !opts.no_report {
        let dirs = r.dir_count;
        let files = r.file_count;
        let dword = if dirs == 1 {
            "directory"
        } else {
            "directories"
        };
        let fword = if files == 1 { "file" } else { "files" };
        out.push_str(&format!("\n\n{dirs} {dword}, {files} {fword}\n"));
    } else {
        out.push('\n');
    }
    Ok(out)
}

/// Parse a depth argument like `2` (tree -L accepts a number).
pub fn parse_depth(s: &str) -> ComponentResult<u32> {
    s.parse::<u32>()
        .map_err(|_| ComponentError::BadDepth(s.to_string()))
}
