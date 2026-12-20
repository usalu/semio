//! 🪞️ Mutation source mirror of the dsl derive expansion: a Cargo run against a closed workspace (`.cache/w/<digest>` below a checkout) hands the compiler source paths that cross directory links of the mirror. The derive refuses every other symlink; it admits a link only when the mirror declares itself and the link is the exact alias of the checkout path it stands for, then expands against that checkout path. See [`super`].

use super::*;
use super::source_authority::mutation_authority_io_refusal;

/// 🏷️ Name of the declaration the closed-workspace builder writes into the root of every mirror (`materializeClosedWorkspaceV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure`, policy `mirror.file`).
#[doc(hidden)] pub const MUTATION_MIRROR_MARKER: &str = ".semio-mirror.json";

/// 🪪️ Schema id the declaration must carry (policy `mirror.schema` of the closed-workspace schema).
#[doc(hidden)] pub const MUTATION_MIRROR_SCHEMA: &str = "semio.cargo.closed-workspace-mirror/v1";

/// 🗺️ A declared mirror: its `view` directory (holding the declaration) and the real checkout `root` every link of the view aliases.
#[derive(Debug)]
pub(super) struct SourceMirror {
    view: PathBuf,
    root: PathBuf,
}

impl SourceMirror {
    /// 🔎️ The mirror a link of the raw source path lies in: the nearest ancestor of the link that holds a declaration and is itself reached through plain directories only (the compiler's working directory is the physical one, so only the source path names the view); a declaration deeper in the checkout is reached through links and never counts. `None` when there is none.
    pub(super) fn declared(link: &Path) -> Result<Option<SourceMirror>, String> {
        for view in link.ancestors().skip(1).take_while(|ancestor| crate::compiler_resources::inside_input_root_v1(ancestor)) {
            let marker = view.join(MUTATION_MIRROR_MARKER);
            match crate::compiler_resources::lstat_v1(&marker) {
                Ok(metadata) if metadata.file_type().is_file() => {
                    if Self::plain(view)? { return Self::parse(view, &marker).map(Some); }
                }
                Ok(_) => return Err("mirror declaration is not a regular file".to_string()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(mutation_authority_io_refusal(&error)),
            }
        }
        Ok(None)
    }

    fn plain(view: &Path) -> Result<bool, String> {
        for ancestor in view.ancestors() {
            match crate::compiler_resources::lstat_v1(ancestor) {
                Ok(metadata) if metadata.file_type().is_symlink() => return Ok(false),
                Ok(_) => {}
                Err(error) => return Err(mutation_authority_io_refusal(&error)),
            }
        }
        Ok(true)
    }

    fn parse(view: &Path, marker: &Path) -> Result<SourceMirror, String> {
        let bytes = fs::read(marker).map_err(|error| mutation_authority_io_refusal(&error))?;
        let declaration: serde_json::Value = serde_json::from_slice(&bytes).map_err(|error| format!("mirror declaration: {error}"))?;
        if declaration.get("schema").and_then(serde_json::Value::as_str) != Some(MUTATION_MIRROR_SCHEMA) { return Err("mirror declaration declares another schema".to_string()); }
        let root = declaration.get("root").and_then(serde_json::Value::as_str).map(PathBuf::from).filter(|root| root.is_absolute() && root.components().all(|component| !matches!(component, Component::CurDir | Component::ParentDir))).ok_or_else(|| "mirror declaration root is not a normalized absolute path".to_string())?;
        Ok(SourceMirror { view: view.to_path_buf(), root })
    }

    /// 🔗️ Admits one link of the view: it must alias exactly the checkout path at the same position below the root, so following it can never leave the checkout or reach another place of it.
    pub(super) fn admit(&self, link: &Path) -> Result<(), String> {
        let position = link.strip_prefix(&self.view).map_err(|_| "mirror link lies outside its view".to_string())?;
        let target = fs::read_link(link).map_err(|error| mutation_authority_io_refusal(&error))?;
        let target = match target.to_str().and_then(|text| text.strip_prefix(r"\\?\").or_else(|| text.strip_prefix(r"\??\"))) { Some(plain) => PathBuf::from(plain), None => target };
        if target != self.root.join(position) { return Err("mirror link is not the alias of its checkout path".to_string()); }
        Ok(())
    }

    /// 📍️ The checkout path of a normalized view path.
    pub(super) fn checkout(&self, normalized: &Path) -> Result<PathBuf, String> {
        let position = normalized.strip_prefix(&self.view).map_err(|_| "source lies outside its mirror".to_string())?;
        Ok(self.root.join(position))
    }
}
