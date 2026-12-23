//! 🧾️ Content references, their limits and typed refusals (`🔣️.json`).

/// 🧱️ Bytes of every chunk but the last.
pub const CONTENT_CHUNK_BYTES: usize = 262_144;
/// 🕰️ How long content nothing refers to is kept.
pub const CONTENT_UNREFERENCED_GRACE_MS: u64 = 24 * 60 * 60 * 1000;
/// ⏳️ The first and the longest pause before asking again.
pub const CONTENT_RETRY_MS: (u64, u64) = (500, 30_000);

/// 🏷️ The file types an edit may name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentMediaType {
    Png,
    Jpeg,
    Webp,
    Ttf,
    Otf,
}

impl ContentMediaType {
    /// 🔤️ The wire spelling.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Ttf => "font/ttf",
            Self::Otf => "font/otf",
        }
    }

    /// 🔎️ Reads the wire spelling.
    pub fn parse(name: &str) -> Option<Self> {
        [Self::Png, Self::Jpeg, Self::Webp, Self::Ttf, Self::Otf].into_iter().find(|kind| kind.name() == name)
    }

    /// 📏️ Largest file of this type.
    pub const fn maximum_bytes(self) -> u64 {
        match self {
            Self::Png | Self::Jpeg | Self::Webp => 67_108_864,
            Self::Ttf | Self::Otf => 33_554_432,
        }
    }
}

/// ⛔️ Why content was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentFault {
    ReferenceInvalid,
    Unsupported,
    TooLarge,
    Damaged,
}

impl ContentFault {
    /// 🔤️ The language neutral code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::ReferenceInvalid => "content.reference-invalid",
            Self::Unsupported => "content.unsupported",
            Self::TooLarge => "content.too-large",
            Self::Damaged => "content.damaged",
        }
    }

    /// 🗣️ The notice in English and German.
    pub const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::ReferenceInvalid => ("This file reference is not valid.", "Dieser Dateiverweis ist ungültig."),
            Self::Unsupported => ("This file type is not supported.", "Dieser Dateityp wird nicht unterstützt."),
            Self::TooLarge => ("This file is too large.", "Diese Datei ist zu groß."),
            Self::Damaged => ("This data is damaged and was refused.", "Diese Daten sind beschädigt und wurden abgelehnt."),
        }
    }
}

/// 🪪️ Everything an edit says about a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentReference {
    pub digest: [u8; 32],
    pub byte_size: u64,
    pub media_type: ContentMediaType,
}

impl ContentReference {
    /// 🛂️ Admits a 64 character lower case hex digest and a size within the limit of the type.
    pub fn parse(digest: &str, byte_size: u64, media_type: &str) -> Result<Self, ContentFault> {
        if digest.len() != 64 || !digest.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) || byte_size == 0 {
            return Err(ContentFault::ReferenceInvalid);
        }
        let media_type = ContentMediaType::parse(media_type).ok_or(ContentFault::Unsupported)?;
        if byte_size > media_type.maximum_bytes() {
            return Err(ContentFault::TooLarge);
        }
        let mut bytes = [0; 32];
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&digest[index * 2..index * 2 + 2], 16).map_err(|_| ContentFault::ReferenceInvalid)?;
        }
        Ok(Self { digest: bytes, byte_size, media_type })
    }

    /// 🔢️ Chunks the file travels in.
    pub fn chunk_count(self) -> usize {
        (self.byte_size as usize).div_ceil(CONTENT_CHUNK_BYTES)
    }

    /// 📏️ Exact length of chunk `ordinal`.
    pub fn chunk_length(self, ordinal: usize) -> Result<usize, ContentFault> {
        if ordinal >= self.chunk_count() {
            return Err(ContentFault::ReferenceInvalid);
        }
        Ok((self.byte_size as usize - ordinal * CONTENT_CHUNK_BYTES).min(CONTENT_CHUNK_BYTES))
    }
}
