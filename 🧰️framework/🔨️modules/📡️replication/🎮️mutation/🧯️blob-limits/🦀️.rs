//! 🧯️ The configured limits of stored content, checked before an edit is made and again by the authority. What a reference
//! is and how a line names it is `🧱️byte-reference`. The TypeScript twin is `🟦️.ts`, the defaults are in `🧬️schema/🔣️.json`.

use crate::byte_reference::StoredReference;
use std::collections::HashSet;

/// 🔢️ The decoded pixels of an image tree, zero for a file. Read from the line alone, so the limit is checked before any
/// blob moves. The stored bytes of a reference are not in the line: whoever holds its blobs counts them.
pub const fn reference_pixels(reference: &StoredReference) -> u64 {
    match reference {
        StoredReference::Image(image) => (image.width as u64).saturating_mul(image.height as u64),
        StoredReference::Bytes(_) => 0,
    }
}

/// ⚙️ The limits of stored content; a host configures them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobLimits {
    pub blob_bytes: u64,
    pub document_bytes: u64,
    pub unconfirmed_bytes: u64,
    pub transfers: u32,
    pub picture_pixels: u64,
}

impl Default for BlobLimits {
    fn default() -> Self {
        Self { blob_bytes: 64 * 1024 * 1024, document_bytes: 1024 * 1024 * 1024, unconfirmed_bytes: 256 * 1024 * 1024, transfers: 8, picture_pixels: 100_000_000 }
    }
}

impl BlobLimits {
    /// 🧰️ The defaults with whatever a host's configuration overrides; a value that is not a positive whole number is
    /// refused by name.
    pub fn configured(blob_bytes: Option<&str>, document_bytes: Option<&str>, unconfirmed_bytes: Option<&str>, transfers: Option<&str>, picture_pixels: Option<&str>) -> Result<Self, &'static str> {
        fn read(value: Option<&str>, default: u64, name: &'static str) -> Result<u64, &'static str> {
            value.map_or(Ok(default), |value| value.parse().ok().filter(|number| *number > 0).ok_or(name))
        }
        let default = Self::default();
        Ok(Self {
            blob_bytes: read(blob_bytes, default.blob_bytes, "blob bytes")?,
            document_bytes: read(document_bytes, default.document_bytes, "document bytes")?,
            unconfirmed_bytes: read(unconfirmed_bytes, default.unconfirmed_bytes, "unconfirmed bytes")?,
            transfers: u32::try_from(read(transfers, u64::from(default.transfers), "transfers")?).map_err(|_| "transfers")?,
            picture_pixels: read(picture_pixels, default.picture_pixels, "picture pixels")?,
        })
    }
}

/// 🗣️ One notice, English and German.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobNotice {
    pub en: &'static str,
    pub de: &'static str,
}

/// 🚫️ Which limit refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobLimitRefusal {
    BlobTooLarge,
    PictureTooLarge,
    DocumentFull,
    UploadsFull,
    Busy,
}

impl BlobLimitRefusal {
    /// 🏷️ The stable code a host sends.
    pub const fn code(self) -> &'static str {
        match self {
            Self::BlobTooLarge => "sync.blob-too-large",
            Self::PictureTooLarge => "sync.picture-too-large",
            Self::DocumentFull => "sync.document-full",
            Self::UploadsFull => "sync.uploads-full",
            Self::Busy => "sync.blob-busy",
        }
    }

    /// 🗣️ The sentence a person reads.
    pub const fn notice(self) -> BlobNotice {
        match self {
            Self::BlobTooLarge => BlobNotice { en: "This picture or file is too large to add.", de: "Dieses Bild oder diese Datei ist zu gross zum Hinzufügen." },
            Self::PictureTooLarge => BlobNotice { en: "This picture has too many pixels to add.", de: "Dieses Bild hat zu viele Pixel zum Hinzufügen." },
            Self::DocumentFull => BlobNotice { en: "This document has no room for more pictures and files.", de: "Dieses Dokument hat keinen Platz für weitere Bilder und Dateien." },
            Self::UploadsFull => BlobNotice { en: "Wait until earlier uploads have finished, then try again.", de: "Warten Sie, bis frühere Uploads abgeschlossen sind, und versuchen Sie es erneut." },
            Self::Busy => BlobNotice { en: "Too many transfers are running. Try again shortly.", de: "Zu viele Übertragungen laufen gleichzeitig. Bitte gleich erneut versuchen." },
        }
    }
}

/// 🚦️ Whether `added` may join a document that holds `held`, while the author has `unconfirmed_bytes` of earlier additions on
/// their way. Every reference comes with the bytes it takes as stored and sent. A producer asks before it makes the edit.
pub fn blob_limit_refusal(limits: BlobLimits, held: &[(StoredReference, u64)], unconfirmed_bytes: u64, added: &[(StoredReference, u64)]) -> Option<BlobLimitRefusal> {
    let mut seen = HashSet::new();
    let total: u64 = held.iter().filter(|(reference, _)| seen.insert(*reference)).fold(0, |total, (_, bytes)| total.saturating_add(*bytes));
    let mut new = 0u64;
    for (reference, bytes) in added {
        if reference_pixels(reference) > limits.picture_pixels {
            return Some(BlobLimitRefusal::PictureTooLarge);
        }
        if *bytes > limits.blob_bytes {
            return Some(BlobLimitRefusal::BlobTooLarge);
        }
        if seen.insert(*reference) {
            new = new.saturating_add(*bytes);
        }
    }
    if new > 0 && total.saturating_add(new) > limits.document_bytes {
        return Some(BlobLimitRefusal::DocumentFull);
    }
    (new > 0 && unconfirmed_bytes.saturating_add(new) > limits.unconfirmed_bytes).then_some(BlobLimitRefusal::UploadsFull)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
