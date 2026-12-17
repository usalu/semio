//! 🪟️ Reads physical allocation from a held NTFS file or directory.

use super::{Facts, windows_records};
use crate::native;
use std::{fs::File, io};

const FILE_STANDARD_INFO: u32 = 1;
const FILE_STREAM_INFO: u32 = 7;
const ERROR_HANDLE_EOF: i32 = 38;
const STREAM_WORDS: usize = 8192;

pub(super) struct Probe { streams: Vec<u64> }

impl Default for Probe {
    fn default() -> Self { Self { streams: vec![0; STREAM_WORDS] } }
}

impl Probe {
    pub(super) fn facts(&mut self, file: &File) -> io::Result<Facts> {
        let observed = native::stamp(file)?;
        let mut fixed = [0; 3];
        native::information(file, FILE_STANDARD_INFO, &mut fixed)?;
        let record = windows_records::standard(windows_records::bytes(&fixed))?;
        let native_kind = observed.mode & 0o170000;
        let regular = native_kind == 0o100000;
        let directory = native_kind == 0o040000;
        if (!regular && !directory) || record.directory != directory || record.links != observed.links
            || regular && record.size != observed.length
        {
            return Err(io::Error::other("Original allocation entry changed"));
        }
        let streams = match native::information(file, FILE_STREAM_INFO, &mut self.streams) {
            Ok(()) => windows_records::stream_bytes(windows_records::bytes(&self.streams))?,
            Err(error) if error.raw_os_error() == Some(ERROR_HANDLE_EOF) && (directory || record.allocation == 0) => 0,
            Err(error) => return Err(error),
        };
        let bytes = if directory {
            record.allocation.checked_add(streams).ok_or(io::ErrorKind::InvalidData)?
        } else {
            record.allocation.max(streams)
        };
        if native::stamp(file)? != observed { return Err(io::Error::other("Allocation entry changed during observation")); }
        Ok(Facts { key: observed.identity, links: observed.links, identity: observed, bytes, regular, directory })
    }
}
