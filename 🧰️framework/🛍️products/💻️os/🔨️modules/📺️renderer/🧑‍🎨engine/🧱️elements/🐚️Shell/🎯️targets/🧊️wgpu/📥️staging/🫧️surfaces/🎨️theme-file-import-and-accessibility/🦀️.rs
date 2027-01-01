//! 🫧️ `shell-surfaces` staging of `theme-file-import-and-accessibility`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region 📤️FileOpenImport
/// 📤️ One file a picker handed back. The NAME is half the payload, not decoration: every import leaf
/// in the repo resolves the file's format from its extension (`document_io::import_row_for_name`),
/// so a shell that hands over contents alone can only guess.
pub struct OpenedFile {
    pub name: String,
    pub contents: String,
}

/// 🚧️ Why a picker answered no file although a person chose one: the `shell.documentTransfer.<notice>` code and the file named in it, never a silent cancel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileOpenRefusal {
    pub notice: &'static str,
    pub file: String,
    pub maximum_bytes: Option<u32>,
}

/// 📤️ What one picker round trip answered: the files, or the refusal that explains why there are none; both empty is a person's cancel.
#[derive(Default)]
pub struct FileOpenAnswer {
    pub opened: Vec<OpenedFile>,
    pub refusal: Option<FileOpenRefusal>,
}

/// 📥️ The files one picker answered, with the verb their chunks go to.
pub struct PickedImport {
    pub owner: (String, u32),
    pub refusal: Option<FileOpenRefusal>,
    pub controller_id: String,
    pub import_action: String,
    pub args: Option<semio_framework::DslValue>,
    pub opened: Vec<OpenedFile>,
    pub multiple: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_catalog: Option<NativePickedCatalog>,
}

/// 🪪️ Document actor identity captured by the shell before a native catalog file is read.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeCatalogDocument {
    pub document: String,
    pub binding_generation: u64,
    pub actor_generation: u64,
}

#[cfg(not(target_arch = "wasm32"))]
pub use semio_renderer_wgpu_native_archive::native_portable_catalog::NativeCatalogAttachments;

/// 📦️ A picked catalog's private attachment source and the captured actor identity.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub struct NativePickedCatalog {
    pub destination: NativeCatalogDocument,
    pub attachments: NativeCatalogAttachments,
}

/// 🧺️ A browser selection held without reading its file bytes.
#[cfg(target_arch = "wasm32")]
pub struct HeldPickSelection {
    pub owner: (String, u32),
    pub accept: String,
    pub controller_id: String,
    pub import_action: String,
    pub args: Option<semio_framework::DslValue>,
    pub multiple: bool,
    pub read_as: Option<String>,
    pub max_file_bytes: Option<u32>,
    pub vector_picture_maximum_pixels: Option<u32>,
    pub refusal: Option<FileOpenRefusal>,
    pub files: Vec<(u32, String)>,
}

//#endregion 📤️FileOpenImport

