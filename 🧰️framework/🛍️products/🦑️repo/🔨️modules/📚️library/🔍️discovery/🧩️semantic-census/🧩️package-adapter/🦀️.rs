//! 🧩️ Native `generate taxonomy package-adapter [preview|generate|check]`: emits or verifies exactly the schema-owned JCO Cargo library
//! adapter. `preview` prints the canonical node document, `generate` creates the absent adapter, `check` requires it unchanged.
//! @see ../../📽️projection/🧩️package-adapter/📦️publication/🟦️.ts
//! @see 🧫️fixtures/🔣️.json

use semio_framework_repo_command_context::Context;
use semio_framework_repo_discovery::{package_projection::adapter_preview, taxonomy::Taxonomy, Stop};
use std::io::Write;
use std::path::Path;

const CONTRACT_ID: &str = "jco-package-adapter";
const PACKAGE_ID: &str = "jcoprobe-guest";

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    bytes.chunks(3).map(|chunk| {
        let word = chunk.iter().enumerate().fold(0u32, |word, (index, byte)| word | (u32::from(*byte) << (16 - 8 * index)));
        (0..4).map(|index| if index <= chunk.len() { ALPHABET[(word >> (18 - 6 * index) & 63) as usize] as char } else { '=' }).collect::<String>()
    }).collect()
}

fn quote(text: &str) -> String { semio_framework_io_ordered_json::Json::str(text).compact() }

fn canonical_document(adapters: &[semio_framework_repo_discovery::package_projection::Adapter]) -> String {
    let mut rows: Vec<&semio_framework_repo_discovery::package_projection::Adapter> = adapters.iter().collect();
    rows.sort_by(|left, right| left.path.as_bytes().cmp(right.path.as_bytes()));
    let nodes: Vec<String> = rows.iter().map(|adapter| format!("{{\"bytesBase64\":{},\"mode\":420,\"nodeKind\":\"file\",\"path\":{}}}", quote(&base64(adapter.content.as_bytes())), quote(&adapter.path))).collect();
    format!("{{\"contractId\":{},\"nodes\":[{}],\"schemaVersion\":1,\"staleRemovals\":[]}}\n", quote(CONTRACT_ID), nodes.join(","))
}

#[cfg(unix)]
fn creation_options() -> std::fs::OpenOptions {
    use std::os::unix::fs::OpenOptionsExt;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true).mode(0o644);
    options
}

#[cfg(not(unix))]
fn creation_options() -> std::fs::OpenOptions {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    options
}

#[cfg(unix)]
fn mode_drifts(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::symlink_metadata(path).map_or(true, |metadata| metadata.permissions().mode() & 0o7777 != 0o644)
}

#[cfg(not(unix))]
fn mode_drifts(_path: &Path) -> bool { false }

/// ▶️ Runs one mode against a loaded taxonomy and returns what the command prints to standard output.
pub fn execute(root: &Path, taxonomy: &Taxonomy, mode: &str, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str)) -> Result<String, Stop> {
    if !["preview", "generate", "check"].contains(&mode) { return Err(Stop::Failed("Package adapter mode must be preview, generate, or check".to_owned())); }
    let adapters = adapter_preview(root, PACKAGE_ID, taxonomy, cancelled, progress)?;
    if mode == "preview" { return Ok(canonical_document(&adapters)); }
    progress("write");
    for adapter in &adapters {
        if cancelled() { return Err(Stop::Cancelled); }
        let path = root.join(&adapter.path);
        let manifest = path.parent().and_then(Path::parent).map(|directory| directory.join("Cargo.toml"));
        if !manifest.is_some_and(|manifest| manifest.exists()) { return Err(Stop::Failed("Package adapter generation requires its canonical Cargo manifest".to_owned())); }
        if path.exists() {
            let bytes = std::fs::read(&path).map_err(|error| Stop::Failed(error.to_string()))?;
            if String::from_utf8_lossy(&bytes) != adapter.content || mode_drifts(&path) { return Err(Stop::Failed(format!("Package adapter bytes or mode drift: {}", adapter.path))); }
            continue;
        }
        if mode == "check" { return Err(Stop::Failed(format!("Package adapter is absent: {}", adapter.path))); }
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|error| Stop::Failed(error.to_string()))?; }
        let mut file = creation_options().open(&path).map_err(|error| Stop::Failed(error.to_string()))?;
        file.write_all(adapter.content.as_bytes()).map_err(|error| Stop::Failed(error.to_string()))?;
    }
    Ok(String::new())
}

/// ▶️ Runs `generate taxonomy package-adapter [mode]` and returns the process exit code.
pub fn run(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mode = args.get(1).map_or("preview", String::as_str);
    let fail = |err: &mut dyn Write, message: String| { let _ = writeln!(err, "[generate taxonomy package-adapter] {message}"); 1 };
    let root = crate::paths::slashed(context.root);
    let Some(real) = crate::paths::real(&root) else { return fail(err, context.say("repository root cannot be resolved", "Repository-Wurzel kann nicht aufgelöst werden")) };
    let taxonomy = match Taxonomy::load(Path::new(&real)) { Ok(taxonomy) => taxonomy, Err(message) => return fail(err, message) };
    let progress = |phase: &str| {
        let (en, de) = match phase { "catalog" => ("validating the package catalog", "Paketkatalog wird geprüft"), "inputs" => ("reading the current package inputs", "aktuelle Paketeingaben werden gelesen"), "authority" => ("validating the package authority", "Paketautorität wird geprüft"), _ => ("writing the adapter", "Adapter wird geschrieben") };
        let _ = writeln!(std::io::stderr(), "[generate taxonomy package-adapter] {}", context.say(en, de));
    };
    match execute(Path::new(&real), &taxonomy, mode, context.cancelled, &progress) {
        Ok(document) => { let _ = out.write_all(document.as_bytes()); 0 }
        Err(Stop::Cancelled) => context.cancel(err, "generate taxonomy"),
        Err(Stop::Failed(message)) => fail(err, message),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
