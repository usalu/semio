//! 📼️ Positional byte storage of the log: a file or a memory buffer. See [`super`].

use super::LogError;
use std::fs::File;
use std::io;

#[cfg(unix)]
fn read_at(file: &File, buffer: &mut [u8], offset: u64) -> io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(file, buffer, offset)
}

#[cfg(windows)]
fn read_at(file: &File, buffer: &mut [u8], offset: u64) -> io::Result<usize> {
    std::os::windows::fs::FileExt::seek_read(file, buffer, offset)
}

#[cfg(unix)]
fn write_at(file: &File, buffer: &[u8], offset: u64) -> io::Result<usize> {
    std::os::unix::fs::FileExt::write_at(file, buffer, offset)
}

#[cfg(windows)]
fn write_at(file: &File, buffer: &[u8], offset: u64) -> io::Result<usize> {
    std::os::windows::fs::FileExt::seek_write(file, buffer, offset)
}

pub(crate) enum Backing {
    File(File),
    Memory(Vec<u8>),
}

impl Backing {
    pub fn len(&self) -> Result<u64, LogError> {
        match self {
            Self::File(file) => Ok(file.metadata()?.len()),
            Self::Memory(bytes) => Ok(bytes.len() as u64),
        }
    }

    pub fn read(&self, offset: u64, length: usize) -> Result<Vec<u8>, LogError> {
        match self {
            Self::File(file) => {
                let mut bytes = vec![0_u8; length];
                let mut done = 0;
                while done < length {
                    match read_at(file, &mut bytes[done..], offset + done as u64) {
                        Ok(0) => return Err(LogError::Corrupt("short read".into())),
                        Ok(read) => done += read,
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                        Err(error) => return Err(error.into()),
                    }
                }
                Ok(bytes)
            }
            Self::Memory(bytes) => {
                let end = usize::try_from(offset).ok().and_then(|start| start.checked_add(length).map(|end| (start, end)));
                end.and_then(|(start, end)| bytes.get(start..end)).map(<[u8]>::to_vec).ok_or_else(|| LogError::Corrupt("short read".into()))
            }
        }
    }

    pub fn read_up_to(&self, offset: u64, length: usize) -> Result<Vec<u8>, LogError> {
        let available = self.len()?.saturating_sub(offset).min(length as u64) as usize;
        self.read(offset, available)
    }

    pub fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<(), LogError> {
        match self {
            Self::File(file) => {
                let mut done = 0;
                while done < bytes.len() {
                    match write_at(file, &bytes[done..], offset + done as u64) {
                        Ok(0) => return Err(LogError::Io("write returned zero".into())),
                        Ok(written) => done += written,
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                        Err(error) => return Err(error.into()),
                    }
                }
                Ok(())
            }
            Self::Memory(buffer) => {
                let end = offset as usize + bytes.len();
                if buffer.len() < end {
                    buffer.resize(end, 0);
                }
                buffer[offset as usize..end].copy_from_slice(bytes);
                Ok(())
            }
        }
    }

    pub fn truncate(&mut self, len: u64) -> Result<(), LogError> {
        match self {
            Self::File(file) => file.set_len(len).map_err(Into::into),
            Self::Memory(bytes) => {
                bytes.truncate(len as usize);
                Ok(())
            }
        }
    }

    pub fn sync(&self) -> Result<(), LogError> {
        match self {
            Self::File(file) => file.sync_data().map_err(Into::into),
            Self::Memory(_) => Ok(()),
        }
    }
}
