//! 🧭️ Lexical path arithmetic over `/`-separated absolute paths, the subset of `node:path` the emitter model needs. Nothing touches the file system or the working directory, so one input has one answer on every host.
//! @see https://nodejs.org/api/path.html

/// 🧭️ Whether `path` starts at the root.
pub fn is_absolute(path: &str) -> bool { path.starts_with('/') }

/// 🧭️ The segments of a normalized absolute path, `.` dropped and `..` applied (never above the root).
fn segments(path: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part { "" | "." => {} ".." => { out.pop(); } other => out.push(other) }
    }
    out
}

/// 🧭️ Normalizes an absolute path; a relative one is returned normalized without a root.
pub fn resolve(path: &str) -> String {
    let joined = segments(path).join("/");
    if is_absolute(path) { format!("/{joined}") } else { joined }
}

/// 🧭️ Joins parts with `/` and normalizes the result (an empty part is skipped).
pub fn join(parts: &[&str]) -> String {
    let text = parts.iter().filter(|part| !part.is_empty()).copied().collect::<Vec<_>>().join("/");
    if text.is_empty() { return ".".to_owned(); }
    let normal = resolve(&text);
    if normal.is_empty() { ".".to_owned() } else { normal }
}

/// 🧭️ The path that leads from `from` to `to`, both absolute; empty when they are the same.
pub fn relative(from: &str, to: &str) -> String {
    let (from, to) = (segments(from), segments(to));
    let shared = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    from[shared..].iter().map(|_| "..").chain(to[shared..].iter().copied()).collect::<Vec<_>>().join("/")
}

/// 🔤️ Orders strings by UTF-16 code unit, the order of a JavaScript default `sort()`.
pub fn js_order(left: &str, right: &str) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

/// 📏️ The `length` JavaScript reports: UTF-16 code units.
pub fn js_length(text: &str) -> usize { text.encode_utf16().count() }
