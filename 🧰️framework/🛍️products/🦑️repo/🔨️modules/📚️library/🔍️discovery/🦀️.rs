//! 🔍️ Repository discovery foundation shared by the native workspace commands: the taxonomy document, no-follow source access, owner
//! markers, the package scan, surface roots and Rust crate entries. Every walk takes a cancellation probe and reports a visit count.
//!
//! Public API in one place (stable names, consumed by `examples` and the semantic census):
//! - [`taxonomy::Taxonomy::load`] reads `📚️library/🔣️taxonomy.json` and the generated-directory policy; typed helpers `text`, `list`,
//!   `canonical_primary_filename`, `mapped_filename`, `contract_filename`, `is_excluded`, `area_of`, and the raw `document()`.
//! - [`repository_scan::discover_packages`] returns every marked [`repository_scan::DiscoveredPackage`] sorted like the TypeScript scan.
//! - [`crate_entries::discover_crate_dirs`] returns the Rust crates with their declared entry file, role, owner and plugin id.
//! - [`surface::surface_roots`], [`source_access`] (no-follow reads and walks), [`owner_markers::strip_emoji`], [`collation`].
//! @see 🔭️repository-scan/🟦️.ts

#[path = "🔤️collation/🦀️.rs"]
pub mod collation;
#[path = "🧩️emoji-identity/🦀️.rs"]
pub mod emoji_identity;
#[path = "🗂️file-kind-resolution/🦀️.rs"]
pub mod file_kinds;
#[path = "🧱️package-implementation-admission/🦀️.rs"]
pub mod package_admission;
#[path = "🏷️package-source-classification/🦀️.rs"]
pub mod package_source;
#[path = "📂️semantic-directory-kinds/🦀️.rs"]
pub mod directory_kinds;
#[path = "🎯️taxonomy-path-matching/🦀️.rs"]
pub mod path_matching;
#[path = "🏛️crate-entries/🦀️.rs"]
pub mod crate_entries;
#[path = "🪧️owner-markers/🦀️.rs"]
pub mod owner_markers;
#[path = "📏️path-budget/🦀️.rs"]
pub mod path_budget;
#[path = "✅️owned-file-approvals/🦀️.rs"]
pub mod owned_files;
#[path = "📦️package-projection-contracts/🦀️.rs"]
pub mod package_contracts;
#[path = "🎁️package-projection/🦀️.rs"]
pub mod package_projection;
#[path = "🔭️repository-scan/🦀️.rs"]
pub mod repository_scan;
#[path = "📖️source-access/🦀️.rs"]
pub mod source_access;
#[path = "🗺️surface/🦀️.rs"]
pub mod surface;
#[path = "👁️visibility/🦀️.rs"]
pub mod visibility;
#[path = "🔐️taxonomy-authority/🦀️.rs"]
pub mod taxonomy;

/// 🛑️ Why a discovery walk ended early.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    Cancelled,
    Failed(String),
}

impl From<String> for Stop {
    fn from(message: String) -> Self { Stop::Failed(message) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
