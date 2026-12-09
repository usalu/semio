//! 🌲️ The ONE walk of the repository tree for schema work: dot directories, discovery skip directories, symbolic links, declared git submodules and
//! the taxonomy's opaque path exclusions are never entered; names are visited in byte order.
//! Approximation: Unicode NFC is the identity (the standard library carries no normalization tables); the real checkout holds no path that NFC changes.
//! @see ../../🧾️schema-scope-catalog/🟦️.ts (`walkSchemaTree`, `gitSubmodulePaths`)

use crate::taxonomy::Taxonomy;
use crate::{Log, Stop};
use semio_framework_repo_command_context::Context;
use semio_framework_repo_discovery::emoji_identity::nfc;
use semio_framework_repo_js_regex::Regex;
use semio_framework_repo_discovery::owner_markers::is_discovery_skip_directory;
use std::path::Path;

/// 🌲️ Repository-relative directories and files, byte-sorted per directory in pre-order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Walk {
    pub directories: Vec<String>,
    pub files: Vec<String>,
}

const PROGRESS_STEP: usize = 20_000;

/// 🐙️ The repository-relative paths `.gitmodules` declares, read from the declaration file and never from a `git` subprocess.
pub fn git_submodule_paths(root: &Path) -> Vec<String> {
    let Ok(bytes) = std::fs::read(root.join(".gitmodules")) else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes);
    let Ok(declaration) = Regex::new(r"^[\t ]*path[\t ]*=[\t ]*(.+?)[\t ]*$", "mu") else { return Vec::new() };
    let mut paths: Vec<String> = declaration
        .find_iter(&text)
        .into_iter()
        .filter_map(|found| found.group(&text, 1).map(str::to_owned))
        .map(|path| {
            let slashed = path.replace('\\', "/");
            nfc(slashed.strip_prefix("./").unwrap_or(&slashed).trim_end_matches('/'))
        })
        .filter(|path| !path.is_empty())
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

/// 🚧️ The opaque path prefixes of one taxonomy and repository: declared exclusions plus git submodules, NFC.
pub fn opaque_prefixes(root: &Path, taxonomy: &Taxonomy) -> Vec<String> { taxonomy.opaque_paths.iter().cloned().chain(git_submodule_paths(root)).map(|prefix| nfc(&prefix)).collect() }

struct Walker<'a, 'c, 'l> {
    context: &'a Context<'c>,
    log: &'a Log<'l>,
    root: &'a Path,
    opaque: Vec<String>,
    seen: usize,
    walk: Walk,
}

impl Walker<'_, '_, '_> {
    fn is_opaque(&self, key: &str) -> bool { self.opaque.iter().any(|prefix| key == prefix || (key.starts_with(prefix.as_str()) && key.as_bytes().get(prefix.len()) == Some(&b'/'))) }

    fn visit(&mut self, relative_directory: &str) -> Result<(), Stop> {
        if self.context.stopped() { return Err(Stop::Cancelled); }
        let Ok(reader) = std::fs::read_dir(self.root.join(relative_directory)) else { return Ok(()) };
        let mut entries: Vec<(String, std::fs::FileType)> = reader
            .filter_map(Result::ok)
            .filter_map(|entry| Some((entry.file_name().into_string().ok()?, entry.file_type().ok()?)))
            .collect();
        entries.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
        for (name, kind) in entries {
            if kind.is_symlink() { continue; }
            let relative = if relative_directory.is_empty() { name.clone() } else { format!("{relative_directory}/{name}") };
            if self.is_opaque(&nfc(&relative)) { continue; }
            if kind.is_dir() {
                if is_discovery_skip_directory(&name) || name.starts_with('.') { continue; }
                self.walk.directories.push(relative.clone());
                self.seen += 1;
                if self.seen % PROGRESS_STEP == 0 {
                    let (en, de) = (format!("walking the tree: {} directories", self.seen), format!("Baum wird durchlaufen: {} Verzeichnisse", self.seen));
                    self.log.line(&self.context.say(en, de));
                }
                self.visit(&relative)?;
            } else if kind.is_file() { self.walk.files.push(relative); }
        }
        Ok(())
    }
}

/// 🚶️ Walks the repository tree below `under` (empty for the whole checkout); a cancellation stops between directories.
pub fn walk_schema_tree(context: &Context<'_>, log: &Log<'_>, taxonomy: &Taxonomy, under: &str) -> Result<Walk, Stop> {
    let mut walker = Walker { context, log, root: context.root, opaque: opaque_prefixes(context.root, taxonomy), seen: 0, walk: Walk::default() };
    walker.visit(under.trim_end_matches('/'))?;
    Ok(walker.walk)
}
