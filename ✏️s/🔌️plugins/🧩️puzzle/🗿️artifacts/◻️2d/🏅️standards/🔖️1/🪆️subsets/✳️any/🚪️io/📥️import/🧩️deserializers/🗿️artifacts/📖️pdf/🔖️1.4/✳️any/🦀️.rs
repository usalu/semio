//! 📥️ puzzle2d ← pdf: the node-link picture read back through the shared board recogniser (`IoFidelity::Lossy`).
use crate::standards::v1::subsets::any::io::import::deserializers::board::{read_board, BoardFormat};
use crate::Puzzle2dSnapshot;
use semio_framework_diagnostic::notice::Noticed;

pub fn register() {}

pub fn deserialize_reporting(bytes: &[u8]) -> Result<Noticed<Puzzle2dSnapshot>, semio_framework_diagnostic::TextError> {
    read_board(bytes, BoardFormat::Pdf)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Puzzle2dSnapshot, semio_framework_diagnostic::TextError> {
    Ok(deserialize_reporting(bytes)?.value)
}
