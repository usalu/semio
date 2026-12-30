//! 📄️ Norm’s localized faults for the shared paid download-page producer.

use crate::export_faults::ExportFault;
use semio_plugin::{app::{ArtifactOutputChunks, OriginalDownloadPages}};
use std::ops::{Deref, DerefMut};

pub(crate) struct DownloadPages(OriginalDownloadPages);
impl DownloadPages {
    pub(crate) fn new(name: &'static str, mime: &'static str) -> Self {
        Self(OriginalDownloadPages::new(name, mime, || ExportFault::Size.into(), || ExportFault::Memory.into()))
    }
}
impl Deref for DownloadPages { type Target = OriginalDownloadPages; fn deref(&self) -> &Self::Target { &self.0 } }
impl DerefMut for DownloadPages { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 } }

#[cfg(test)]
#[path = "🧪️tests/🎬️harness.rs"]
pub(crate) mod harness;
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
