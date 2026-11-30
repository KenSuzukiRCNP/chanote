//! Procedure-note vault: a folder of Markdown files (Obsidian-compatible), usually in
//! iCloud Drive. Only file I/O lives here; parsing, reference expansion and comparison
//! are done in the frontend (`src/lib/notes`).

use crate::{Error, Result};
use base64::Engine;
use serde::Serialize;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NoteFile {
    /// path relative to the vault root, "/"-separated
    pub path: String,
    /// modification time in ms since the epoch
    pub mtime: i64,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoteText {
    pub text: String,
    pub mtime: i64,
}

/// Folders never listed: attachments, the history of replaced versions, app folders.
const SKIP_DIRS: &[&str] = &["assets", "_履歴", ".obsidian", ".trash"];

/// Join a vault-relative path, refusing absolute paths and `..`.
pub fn resolve(root: &Path, rel: &str) -> Result<PathBuf> {
    let p = Path::new(rel);
    let bad = p.is_absolute()
        || p.components().any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)));
    if bad || rel.is_empty() {
        return Err(Error::Other(format!("invalid note path: {rel}")));
    }
    Ok(root.join(p))
}

fn mtime_ms(meta: &fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// All `*.md` files under the vault, sorted by path.
pub fn list(root: &Path) -> Result<Vec<NoteFile>> {
    if !root.is_dir() {
        return Err(Error::Other(format!("vault folder not found: {}", root.display())));
    }
    let mut out = Vec::new();
    walk(root, "", &mut out)?;
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

fn walk(dir: &Path, rel: &str, out: &mut Vec<NoteFile>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || SKIP_DIRS.contains(&name.as_str()) {
            continue;
        }
        let child_rel = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        let meta = entry.metadata()?;
        if meta.is_dir() {
            walk(&entry.path(), &child_rel, out)?;
        } else if name.ends_with(".md") {
            out.push(NoteFile { path: child_rel, mtime: mtime_ms(&meta), size: meta.len() });
        }
    }
    Ok(())
}

pub fn read(root: &Path, rel: &str) -> Result<NoteText> {
    let p = resolve(root, rel)?;
    let text = fs::read_to_string(&p)?;
    let mtime = mtime_ms(&fs::metadata(&p)?);
    Ok(NoteText { text, mtime })
}

/// Write a note. When `expected_mtime` is given and the file changed since (edited in
/// Obsidian or synced from the phone), nothing is written and an error is returned.
/// An existing file is first copied to `_履歴/<stamp>/<rel>`. Returns the new mtime.
pub fn write(root: &Path, rel: &str, text: &str, expected_mtime: Option<i64>, stamp: &str) -> Result<i64> {
    let p = resolve(root, rel)?;
    if p.exists() {
        let cur = mtime_ms(&fs::metadata(&p)?);
        if let Some(exp) = expected_mtime {
            if cur != exp {
                return Err(Error::Other(format!("{rel} was changed outside chanote; reload and try again")));
            }
        }
        let stamp = if stamp.is_empty() { "backup" } else { stamp };
        let bak = resolve(root, &format!("_履歴/{stamp}/{rel}"))?;
        if let Some(dir) = bak.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::copy(&p, &bak)?;
    } else if let Some(dir) = p.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = p.with_extension("md.chanote-tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, &p)?;
    Ok(mtime_ms(&fs::metadata(&p)?))
}

/// An image in the vault as a `data:` URL (for `![[assets/x.jpg]]`).
pub fn asset_data_url(root: &Path, rel: &str) -> Result<String> {
    let p = resolve(root, rel)?;
    let bytes = fs::read(&p)?;
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "heic" | "heif" => "image/heic",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    };
    Ok(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// Obsidian vaults kept in iCloud Drive on macOS (candidates for the vault setting).
pub fn suggest_vaults(home: &Path) -> Vec<String> {
    let base = home.join("Library/Mobile Documents/iCloud~md~obsidian/Documents");
    let mut out: Vec<String> = fs::read_dir(&base)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| e.path().is_dir() && !e.file_name().to_string_lossy().starts_with('.'))
                .map(|e| e.path().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vault() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("点前")).unwrap();
        fs::create_dir_all(d.path().join("assets")).unwrap();
        fs::create_dir_all(d.path().join(".obsidian")).unwrap();
        fs::write(d.path().join("点前/台子.md"), "# 台子\n").unwrap();
        fs::write(d.path().join("assets/x.md"), "not a note").unwrap();
        fs::write(d.path().join("assets/a.png"), [1u8, 2, 3]).unwrap();
        fs::write(d.path().join("readme.txt"), "x").unwrap();
        d
    }

    #[test]
    fn lists_markdown_only_and_skips_assets() {
        let d = vault();
        let l = list(d.path()).unwrap();
        assert_eq!(l.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), vec!["点前/台子.md"]);
    }

    #[test]
    fn refuses_escaping_paths() {
        let d = vault();
        assert!(read(d.path(), "../etc/passwd").is_err());
        assert!(read(d.path(), "/etc/passwd").is_err());
        assert!(write(d.path(), "../x.md", "x", None, "s").is_err());
    }

    #[test]
    fn write_backs_up_and_guards_mtime() {
        let d = vault();
        let t = read(d.path(), "点前/台子.md").unwrap();
        assert!(write(d.path(), "点前/台子.md", "# 台子\nnew\n", Some(t.mtime + 5), "s1").is_err());
        let m = write(d.path(), "点前/台子.md", "# 台子\nnew\n", Some(t.mtime), "s1").unwrap();
        assert!(m > 0);
        assert_eq!(read(d.path(), "点前/台子.md").unwrap().text, "# 台子\nnew\n");
        assert_eq!(fs::read_to_string(d.path().join("_履歴/s1/点前/台子.md")).unwrap(), "# 台子\n");
        // the history folder is not listed
        assert_eq!(list(d.path()).unwrap().len(), 1);
    }

    #[test]
    fn new_file_and_asset() {
        let d = vault();
        write(d.path(), "_提案/p.md", "x", None, "s").unwrap();
        assert!(d.path().join("_提案/p.md").exists());
        assert!(asset_data_url(d.path(), "assets/a.png").unwrap().starts_with("data:image/png;base64,"));
    }
}
