//! 🧬️ The schema of an export size request and its refusals (`🔣️.json`).

/// 💯️ The largest percentage a request may name.
pub const MAXIMUM_PERCENT: u32 = 1_600;

/// 📏️ How large an export is. All fields absent keeps the canvas size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScaleRequest {
    pub percent: Option<u32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub pixelated: bool,
}

/// ⛔️ Why an export size is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScaleError {
    Invalid,
    TooLarge,
    TooSmall,
}

impl ScaleError {
    pub fn code(self) -> &'static str {
        match self {
            Self::Invalid => "raster.export.scale-invalid",
            Self::TooLarge => "raster.export.scale-too-large",
            Self::TooSmall => "raster.export.scale-too-small",
        }
    }
}
