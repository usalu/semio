//! 🔭️ One integration test target of `semio-s-artifact-cad-cad-model`: the document contract, the sqlite and binary snapshot laws and the retirement law, linked once instead of four times (each former target linked the whole static closure of the crate).

#[path = "../🪪️document/🦀️.rs"]
mod cad_model_document_contract;
#[path = "../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs"]
mod cad_io_sqlite_snapshot;
#[path = "../../../🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs"]
mod cad_binary_snapshot;
#[path = "../../📎️references/🧪️tests/⚖️retirement-law/🦀️.rs"]
mod retirement_law;
