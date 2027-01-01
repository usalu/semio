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

#[path = "📥️verified-blob.rs"]
pub mod verified_blob;

#[path = "📂️range-source-probe.rs"]
pub mod range_source_probe;

#[path = "🧰️range-read-driver.rs"]
pub mod range_read_driver;

#[cfg(not(target_arch = "wasm32"))]
#[path = "🧵️range-read-job.rs"]
pub mod range_read_job;

#[path = "📤️range-collector.rs"]
pub mod range_collector;

#[path = "📤️range-handback.rs"]
pub mod range_handback;

#[path = "📥️range-recipient.rs"]
pub mod range_recipient;

#[cfg(test)]
#[path = "🔏️committed-evidence.rs"]
mod committed_evidence;

#[path = "🧺️selected-roster.rs"]
pub mod selected_roster;
