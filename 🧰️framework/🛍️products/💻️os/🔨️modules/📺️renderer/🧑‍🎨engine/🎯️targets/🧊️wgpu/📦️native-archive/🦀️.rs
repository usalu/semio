//! 📦️ Native archive, byte reference and staged download owners.

#[path = "../📂️shell-doc-open/📥️native-byte-staging.rs"]
pub mod native_byte_staging;
#[path = "../📂️shell-doc-open/📥️native-portable-catalog.rs"]
pub mod native_portable_catalog;
#[path = "📂️regular-file.rs"]
pub mod native_regular_file;
#[path = "../📂️shell-doc-open/📦️native-stored-zip.rs"]
pub mod native_stored_zip;
#[path = "../📂️shell-doc-open/📤️native-stored-download.rs"]
pub mod native_stored_download;
#[path = "../📂️shell-doc-open/🔐️native-current-byte-receipt.rs"]
pub mod native_current_byte_receipt;
#[path = "../📂️shell-doc-open/📋️native-retained-zip-plan.rs"]
pub mod native_retained_zip_plan;

#[path = "📜️archive-roster.rs"]
pub mod archive_roster;

#[path = "📋️retained-byte-plan.rs"]
pub mod retained_byte_plan;

#[cfg(test)]
#[path = "🔏️committed-evidence.rs"]
mod committed_evidence;

#[path = "🧺️selected-roster.rs"]
pub mod selected_roster;
