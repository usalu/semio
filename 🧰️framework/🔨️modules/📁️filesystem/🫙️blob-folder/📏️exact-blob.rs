//! 📏️ Reads the exact physical extent of one blob in caller-owned fragments.

use super::{regular_file::open_blob_read, BlobAddress, BlobError, GUEST_BLOB_MAXIMUM_BYTES};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// 🧱️ Maximum physical payload produced by one descriptor read.
pub const EXACT_BLOB_FRAGMENT_MAX_BYTES: usize = 256;

/// 📥️ The bytes read or the checked end of the declared physical extent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExactBlobRead { Bytes(usize), End }

enum State { Reading(usize), End, Failed }

/// 📂️ Retains the exact opened file while a worker verifies its bytes.
pub struct ExactBlobFile {
    file: File,
    address: BlobAddress,
    state: State,
}

impl ExactBlobFile {
    pub(super) fn open(path: &Path, address: BlobAddress, length: usize) -> Result<Option<Self>, BlobError> {
        if length == 0 { return Err(BlobError::Malformed(address)); }
        if length > GUEST_BLOB_MAXIMUM_BYTES { return Err(BlobError::Extent(length)); }
        let file = match open_blob_read(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        if file.metadata()?.len() != length as u64 { return Err(BlobError::Malformed(address)); }
        Ok(Some(Self { file, address, state: State::Reading(length) }))
    }

    /// 📌️ Whether the handle is at byte zero of this exact address and extent.
    pub fn starts_at(&self, address: &BlobAddress, length: usize) -> bool {
        self.address == *address && matches!(self.state, State::Reading(remaining) if remaining == length)
    }

    /// 🪙️ Payload budget for the next read, including the final one-byte EOF probe.
    pub fn next_read_bytes(&self) -> usize {
        match self.state {
            State::Reading(remaining) => remaining.clamp(1, EXACT_BLOB_FRAGMENT_MAX_BYTES),
            State::End | State::Failed => 0,
        }
    }

    /// 🧩️ Reads one bounded fragment into the caller's slot or checks EOF as a separate step.
    pub fn read_step(&mut self, output: &mut [u8]) -> Result<ExactBlobRead, BlobError> {
        let remaining = match self.state {
            State::End => return Ok(ExactBlobRead::End),
            State::Failed => return Err(BlobError::Malformed(self.address)),
            State::Reading(remaining) => remaining,
        };
        if remaining == 0 {
            if self.file.read(&mut [0])? == 0 {
                self.state = State::End;
                return Ok(ExactBlobRead::End);
            }
            return self.malformed();
        }
        let wanted = output.len().min(remaining).min(EXACT_BLOB_FRAGMENT_MAX_BYTES);
        if wanted == 0 { return Err(io::Error::other("blob fragment output is empty").into()); }
        let size = self.file.read(&mut output[..wanted])?;
        if size == 0 { return self.malformed(); }
        self.state = State::Reading(remaining - size);
        Ok(ExactBlobRead::Bytes(size))
    }

    fn malformed(&mut self) -> Result<ExactBlobRead, BlobError> {
        self.state = State::Failed;
        Err(BlobError::Malformed(self.address))
    }
}
