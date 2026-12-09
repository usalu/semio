//! 🤝️ Verifies the native frontend's registry binding before starting the pinned entry.

use std::ffi::{OsStr, OsString};
use std::fmt::Write as _;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

#[allow(dead_code)]
#[path = "../../../../../../🔨️modules/🔏️hash/🦀️.rs"]
mod hash;

#[path = "🔐️authority/🦀️.rs"]
mod authority;

const FLAG: &str = "--semio-repo-registry-handoff";
const REGISTRY: &str = env!("SEMIO_SEED_REGISTRY");
const AUTHORITY: &str = env!("SEMIO_SEED_AUTHORITY_SHA256");
const MAXIMUM_BYTES: u64 = 1 << 20;

fn reserved(argument: &OsStr) -> bool {
    let bytes = argument.as_encoded_bytes();
    bytes == FLAG.as_bytes() || bytes.strip_prefix(FLAG.as_bytes()).is_some_and(|tail| tail.starts_with(b"="))
}

fn selector(args: &[OsString]) -> Option<(Option<&Path>, &[OsString])> {
    let Some(first) = args.first() else { return Some((None, args)); };
    let (path, rest) = if first == "--repo" {
        (args.get(1)?.to_str()?, &args[2..])
    } else if let Some(path) = first.to_str().and_then(|word| word.strip_prefix("--repo=")) {
        (path, &args[1..])
    } else { return Some((None, args)); };
    if path.is_empty() || path.starts_with('-') || path.encode_utf16().count() > 256
        || rest.first().and_then(|word| word.to_str()).is_some_and(|word| word == "--repo" || word.starts_with("--repo=")) {
        return None;
    }
    Some((Some(Path::new(path)), rest))
}

fn ordinary_spelling(path: &Path) -> Option<String> {
    let path = path.to_str()?;
    #[cfg(windows)]
    let path = if let Some(rest) = path.strip_prefix(r"\\?\UNC\") { format!(r"\\{rest}") }
        else { path.strip_prefix(r"\\?\").unwrap_or(path).into() };
    #[cfg(unix)]
    let path = path.to_owned();
    Some(path)
}

fn json_string(source: &str) -> String {
    let mut value = String::from("\"");
    for character in source.chars() {
        match character {
            '"' => value.push_str("\\\""), '\\' => value.push_str("\\\\"), '\u{8}' => value.push_str("\\b"),
            '\t' => value.push_str("\\t"), '\n' => value.push_str("\\n"), '\u{c}' => value.push_str("\\f"), '\r' => value.push_str("\\r"),
            '\0'..='\u{1f}' => write!(value, "\\u{:04x}", character as u32).expect("string write"),
            _ => value.push(character),
        }
    }
    value.push('"');
    value
}

fn checkout(selected: Option<&Path>, root: &Path) -> Option<()> {
    if let Some(path) = selected { return (fs::canonicalize(path).ok()? == root).then_some(()); }
    let start = ["SEMIO_WORKSPACE_ROOT", "REPO_ROOT"].into_iter().filter_map(|name| std::env::var(name).ok())
        .find_map(|value| (!value.trim().is_empty()).then(|| PathBuf::from(value.trim())))
        .or_else(|| std::env::current_dir().ok())?;
    let source = fs::canonicalize(start).ok()?;
    for directory in source.ancestors().take(32) {
        if directory == root { return Some(()); }
        if !directory.starts_with(root) || ["📋️project.json", "package.json", REGISTRY].iter().all(|name| directory.join(name).is_file()) {
            return None;
        }
    }
    None
}

fn physical_file(path: &Path) -> Option<File> {
    if !fs::symlink_metadata(path).ok()?.is_file() { return None; }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_os = "macos")]
        options.custom_flags(0x100 | 0x4);
        #[cfg(target_os = "linux")]
        options.custom_flags(0x20000 | 0x800);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000);
    }
    options.open(path).ok()
}

#[cfg(unix)]
fn identity(facts: &Metadata) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    Some((facts.dev(), facts.ino()))
}

#[cfg(windows)]
fn identity(facts: &Metadata) -> Option<(u64, u64)> {
    use std::os::windows::fs::MetadataExt;
    Some((u64::from(facts.volume_serial_number()?), facts.file_index()?))
}

fn verified_registry(root: &Path, proof: &str) -> Option<()> {
    let path = root.join(REGISTRY);
    if fs::canonicalize(&path).ok()? != path { return None; }
    let file = physical_file(&path)?;
    let before = file.metadata().ok()?;
    if !before.is_file() || before.len() == 0 || before.len() > MAXIMUM_BYTES { return None; }
    let mut bytes = Vec::new();
    (&file).take(MAXIMUM_BYTES + 1).read_to_end(&mut bytes).ok()?;
    let current = physical_file(&path)?.metadata().ok()?;
    if fs::canonicalize(&path).ok()? != path || !current.is_file() || identity(&before)? != identity(&current)?
        || before.len() != bytes.len() as u64 || before.len() != current.len()
        || before.modified().ok()? != current.modified().ok()? || hash::sha256_hex(&bytes) != proof
        || hash::sha256_hex(authority::canonical(&bytes)?.as_bytes()) != AUTHORITY {
        return None;
    }
    Some(())
}

/// 🤝️ A checkout and the registry digest the native frontend vouched for.
pub(super) struct Binding {
    root: PathBuf,
    proof: String,
}

pub(super) fn bind<'a>(args: &'a [OsString], root: &Path) -> Option<(&'a [OsString], Option<Binding>)> {
    let Some(first) = args.first().filter(|word| reserved(word)) else {
        return (!args.iter().take_while(|word| *word != "--").any(|word| reserved(word))).then_some((args, None));
    };
    let (selected, rest) = selector(&args[1..])?;
    if args[1..].iter().any(|word| reserved(word)) { return None; }
    let root = root.canonicalize().ok()?;
    let spelling = ordinary_spelling(&root)?;
    if spelling.encode_utf16().count() > 256 { return None; }
    let head = format!("{FLAG}={{\"root\":{},\"sha256\":\"", json_string(&spelling));
    let proof = first.to_str()?.strip_prefix(head.as_str())?.strip_suffix("\"}")?;
    if proof.len() != 64 || !proof.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) { return None; }
    checkout(selected, &root)?;
    Some((rest, Some(Binding { root, proof: proof.to_owned() })))
}

pub(super) fn verify(binding: Option<&Binding>) -> bool {
    binding.is_none_or(|binding| verified_registry(&binding.root, &binding.proof).is_some())
}
