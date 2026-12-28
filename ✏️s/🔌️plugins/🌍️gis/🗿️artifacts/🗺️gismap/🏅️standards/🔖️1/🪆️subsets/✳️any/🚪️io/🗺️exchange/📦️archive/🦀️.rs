//! 📦️ The bounded ZIP container of KMZ files and zipped Shapefiles over the framework's archive reader and writer.
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::import_error;
use semio_framework_deflate::checksum::crc32_update;
use semio_framework_deflate::zip_archive::{ZipArchive, ZipWriter};
use semio_framework_deflate::{InflateOutcome, Inflater};
use semio_framework_diagnostic::TextError;
use std::collections::VecDeque;
use std::ops::Range;

/// 🧮️ The most entries an imported archive may list.
pub const MAX_ENTRIES: usize = 1_024;
/// 💣️ The most bytes the read entries of an imported archive may unpack to.
pub const MAX_UNPACKED_BYTES: usize = 32 * 1024 * 1024;

struct Entry {
    name: String,
    deflated: bool,
    data: Range<usize>,
    crc: u32,
    size: usize,
}

/// 🗜️ The picked entries of one archive, inflated in bounded steps and checked against their sizes and CRC-32.
pub struct Unpacking {
    pending: VecDeque<Entry>,
    inflater: Inflater,
    next: Option<u8>,
    read: usize,
    content: Vec<u8>,
    checksum: u32,
    unpacked: Vec<(String, Vec<u8>)>,
}

fn refused(label: &str, reason: impl std::fmt::Display) -> TextError {
    import_error(label, format!("the archive {reason}"))
}

impl Unpacking {
    /// 🔎️ Lists the entries `wanted` keeps, within [`MAX_UNPACKED_BYTES`] together.
    pub fn open(label: &str, bytes: &[u8], wanted: impl Fn(&str) -> bool) -> Result<Self, TextError> {
        let archive = ZipArchive::parse(bytes).map_err(|error| refused(label, error))?;
        if archive.entries().len() > MAX_ENTRIES {
            return Err(refused(label, format!("lists more than {MAX_ENTRIES} entries")));
        }
        let mut total = 0usize;
        let mut pending = VecDeque::new();
        for header in archive.entries().iter().filter(|header| wanted(&header.name)) {
            total = total.saturating_add(header.raw_len as usize);
            if total > MAX_UNPACKED_BYTES {
                return Err(refused(label, format!("unpacks to more than {} MB", MAX_UNPACKED_BYTES / (1024 * 1024))));
            }
            if !matches!(header.method, 0 | 8) {
                return Err(refused(label, format!("uses compression method {}", header.method)));
            }
            let data = archive.data_range(header).map_err(|error| refused(label, error))?;
            pending.push_back(Entry { name: header.name.clone(), deflated: header.method == 8, data, crc: header.crc, size: header.raw_len as usize });
        }
        Ok(Self { pending, inflater: Inflater::new(), next: None, read: 0, content: Vec::new(), checksum: 0, unpacked: Vec::new() })
    }

    /// ▶️ Unpacks about `budget` bytes of the same `bytes`; the named contents once all are out.
    pub fn step(&mut self, label: &str, bytes: &[u8], budget: usize) -> Result<Option<Vec<(String, Vec<u8>)>>, TextError> {
        let mut spent = 0;
        while let Some(entry) = self.pending.front() {
            if spent >= budget {
                return Ok(None);
            }
            let stored = &bytes[entry.data.clone()];
            let before = self.content.len();
            let mut finished = false;
            if entry.deflated {
                while !finished && self.content.len() - before < budget - spent {
                    if self.next.is_none() && self.read < stored.len() {
                        self.next = Some(stored[self.read]);
                        self.read += 1;
                    }
                    match self.inflater.advance(&mut self.next, self.read >= stored.len()).map_err(|error| refused(label, format!("cannot be inflated: {error:?}")))? {
                        InflateOutcome::NeedInput => {}
                        InflateOutcome::Wrote(byte) if self.content.len() < entry.size => self.content.push(byte),
                        InflateOutcome::Wrote(_) => return Err(refused(label, "holds more than it declares")),
                        InflateOutcome::Done => finished = true,
                    }
                }
            } else {
                let take = (budget - spent).min(stored.len() - self.read);
                self.content.extend_from_slice(&stored[self.read..self.read + take]);
                self.read += take;
                finished = self.read == stored.len();
            }
            self.checksum = crc32_update(self.checksum, &self.content[before..]);
            spent += self.content.len() - before + 1;
            if finished {
                if self.content.len() != entry.size || self.checksum != entry.crc {
                    return Err(refused(label, format!("fails its checksum in {}", entry.name)));
                }
                self.unpacked.extend(self.pending.pop_front().map(|entry| (entry.name, std::mem::take(&mut self.content))));
                (self.inflater, self.next, self.read, self.checksum) = (Inflater::new(), None, 0, 0);
            }
        }
        Ok(Some(std::mem::take(&mut self.unpacked)))
    }
}

/// 📤️ One deflated archive of the named files.
pub fn packed(label: &str, files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, TextError> {
    let failed = |error: semio_framework_deflate::zip_archive::ZipArchiveError| import_error(label, error);
    let mut writer = ZipWriter::new();
    for (name, content) in files {
        writer.add(name, content).map_err(failed)?;
    }
    writer.finish().map_err(failed)
}
