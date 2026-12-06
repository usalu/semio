//! 🪟️ Keeps a Windows publication stage exclusively owned until rename or exact-handle cleanup.

use super::native;
use std::{fs::File,io};

pub(super) struct StagedFile {
    file: File,
    committed: bool,
}

impl StagedFile {
    pub(super) fn create(directory:&File, name:&str) -> io::Result<Self> {
        Ok(Self { file:native::create_owned_stage(directory,name)?, committed:false })
    }

    pub(super) fn open(&mut self) -> &mut File { &mut self.file }

    pub(super) fn published(&mut self) { self.committed=true; }
}

impl Drop for StagedFile {
    fn drop(&mut self) {
        if !self.committed { let _=native::remove_owned_stage(&self.file); }
    }
}
