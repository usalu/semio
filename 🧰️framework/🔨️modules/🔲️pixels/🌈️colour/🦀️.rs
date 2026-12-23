//! 🌈️ Brings decoded pixels to 8-bit sRGB: the embedded ICC profile of a PNG, JPEG, TIFF or WebP file is read from its
//! container and applied to the RGBA8 pixels, and 16-bit samples are reduced with correct rounding.
//! See [ICC.1](https://www.color.org/specification/ICC.1-2022-05.pdf).

#[path = "📦️containers/🦀️.rs"]
mod containers;
#[path = "📐️profile/🦀️.rs"]
mod profile;

pub use containers::{embedded_profile, Embedded};
pub use profile::ColourTransform;

/// 📦️ The largest profile that is read.
pub const MAXIMUM_PROFILE_BYTES: usize = 4 * 1024 * 1024;

/// ⛔️ Why the pixels of a file with a profile cannot be brought to sRGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourRefusal {
    /// 🧩️ A profile kind without matrix and tone curves: CMYK, Lab, lookup tables, or one that does not match the image.
    Unsupported,
    /// 💔️ The profile or its place in the file is damaged or too large.
    Damaged,
}

impl ColourRefusal {
    pub fn code(self) -> &'static str {
        match self {
            Self::Unsupported => "raster.import.profile-unsupported",
            Self::Damaged => "raster.import.profile-damaged",
        }
    }

    /// 🗣️ The English and German sentence shown to people.
    pub fn message(self) -> &'static str {
        match self {
            Self::Unsupported => "This kind of colour profile is not supported (only RGB matrix and grey profiles). Convert the image to sRGB and import it again. | Diese Art von Farbprofil wird nicht unterstützt (nur RGB-Matrix- und Graustufenprofile). Wandle das Bild in sRGB um und importiere es erneut.",
            Self::Damaged => "The colour profile in this image is damaged. Save the image without a profile or as sRGB and import it again. | Das Farbprofil in diesem Bild ist beschädigt. Speichere das Bild ohne Profil oder als sRGB und importiere es erneut.",
        }
    }
}

/// 🔎️ The conversion the pixels decoded from `file` need: `None` without a profile or with one that already means sRGB.
pub fn transform_for(file: &[u8]) -> Result<Option<Box<ColourTransform>>, ColourRefusal> {
    match embedded_profile(file)? {
        Some(embedded) => ColourTransform::new(&embedded.profile, embedded.grey),
        None => Ok(None),
    }
}

/// ➗️ A 16-bit sample as the nearest 8-bit sample, `round(value / 257)`; there are no ties.
pub const fn reduce_16(value: u16) -> u8 {
    ((value as u32 + 128) / 257) as u8
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
