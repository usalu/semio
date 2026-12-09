//! 🛤️ Lexical `node:path` posix semantics on slash-separated strings, plus real paths without the Windows verbatim prefix.
//! @see https://nodejs.org/api/path.html

use semio_framework_repo_discovery::collation::byte_cmp;
use std::cmp::Ordering;
use std::path::Path;

/// 🔤️ The one string order of the census: UTF-8 byte order, the twin of `projectionByteCompare`.
pub fn compare(left: &str, right: &str) -> Ordering { byte_cmp(left, right) }

/// 📏️ JavaScript `string.length`.
pub fn length(text: &str) -> usize { text.encode_utf16().count() }

/// 🧹️ `path.normalize` without a trailing separator.
pub fn normalize(path: &str) -> String {
    let rooted = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => if parts.last().is_some_and(|last| *last != "..") { parts.pop(); } else if !rooted { parts.push(".."); },
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    match (rooted, joined.is_empty()) { (true, _) => format!("/{joined}"), (false, true) => ".".to_owned(), (false, false) => joined }
}

/// 🔗️ `path.join`.
pub fn join(base: &str, tail: &str) -> String { normalize(&format!("{base}/{tail}")) }

/// 🧭️ `path.resolve(from, to)` for an absolute `from`.
pub fn resolve(from: &str, to: &str) -> String { if to.starts_with('/') { normalize(to) } else { normalize(&format!("{from}/{to}")) } }

/// 📂️ `path.dirname`.
pub fn dirname(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rfind('/') { Some(0) => "/".to_owned(), Some(index) => trimmed[..index].to_owned(), None => if path.starts_with('/') { "/".to_owned() } else { ".".to_owned() } }
}

/// 🏷️ `path.basename`.
pub fn basename(path: &str) -> String { path.trim_end_matches('/').rsplit('/').next().unwrap_or_default().to_owned() }

/// 🧷️ `path.extname`.
pub fn extname(path: &str) -> String {
    let name = basename(path);
    match name.rfind('.') { Some(index) if index > 0 && !name.chars().all(|c| c == '.') => name[index..].to_owned(), _ => String::new() }
}

/// ↔️ `path.relative(from, to)` with forward slashes.
pub fn relative(from: &str, to: &str) -> String {
    let (from, to) = (normalize(from), normalize(to));
    let split = |text: &str| -> Vec<String> { text.split('/').filter(|part| !part.is_empty()).map(str::to_owned).collect() };
    let (from, to) = (split(&from), split(&to));
    let common = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    from[common..].iter().map(|_| "..".to_owned()).chain(to[common..].iter().cloned()).collect::<Vec<_>>().join("/")
}

/// 🪞️ Forward-slash form of an operating-system path.
pub fn slashed(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    text.strip_prefix("//?/").map_or(text.clone(), str::to_owned)
}

/// 🪞️ `fs.realpathSync`, or `None` when the path cannot be resolved.
pub fn real(path: &str) -> Option<String> { std::fs::canonicalize(path).ok().map(|resolved| slashed(&resolved)) }

/// 📄️ True for an existing regular file, following links like `statSync(...).isFile()`.
pub fn is_file(path: &str) -> bool { std::fs::metadata(path).is_ok_and(|meta| meta.is_file()) }

/// 📚️ Directory entries without following links, sorted by bytes like the operating-system listing; unreadable directories are empty.
pub fn entries(path: &str) -> Vec<(String, bool, bool)> {
    let Ok(reader) = std::fs::read_dir(path) else { return Vec::new() };
    let mut rows: Vec<(String, bool, bool)> = reader.flatten().filter_map(|entry| {
        let kind = entry.file_type().ok()?;
        Some((entry.file_name().to_string_lossy().into_owned(), kind.is_dir(), kind.is_file()))
    }).collect();
    rows.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
    rows
}
