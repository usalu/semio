//! 🧬️ The effects, retouch brushes and refusals of `🔣️.json`.

/// 🖊️ The most points of one stroke.
pub const MAXIMUM_STROKE_POINTS: usize = 8192;
/// 🔘️ The most stamps of one stroke.
pub const MAXIMUM_DABS: usize = 65_536;

/// 🎨️ Which colour channels a table changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Rgb,
    Red,
    Green,
    Blue,
}

/// 🌗️ The tones a dodge or burn weighs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TonalRange {
    Shadows,
    Midtones,
    Highlights,
    All,
}

/// 🎲️ How noise amounts are spread: evenly within the amount, or with the amount as standard deviation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Distribution {
    Uniform,
    Gaussian,
}

/// 🌈️ The form of a gradient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Linear,
    Radial,
}

/// 🛑️ A colour at a position `0..=65536` along a gradient.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct GradientStop {
    pub at: u32,
    pub color: [u8; 4],
}

/// ✨️ A colour change of each pixel that depends on the pixel, its position and these values only.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum Effect {
    Levels { channel: Channel, input_black: u8, input_white: u8, gamma: u32, output_black: u8, output_white: u8 },
    Curves { channel: Channel, points: Vec<[u8; 2]> },
    HueSaturation { hue: i32, saturation: i32, lightness: i32 },
    ColorBalance { shadows: [i32; 3], midtones: [i32; 3], highlights: [i32; 3], preserve_luminosity: bool },
    Threshold { level: u8 },
    Posterize { levels: u32 },
    Noise { seed: u32, amount: u8, distribution: Distribution, monochrome: bool },
    Gradient { shape: Shape, start: [i32; 2], end: [i32; 2], stops: Vec<GradientStop>, dither: bool, opacity: u8 },
    /// ☀️ `exposure` in hundredths of a stop and `offset` in thousandths act on linear light (gamma 2.2), `gamma` is in
    /// hundredths.
    Exposure { exposure: i32, offset: i32, gamma: u32 },
    /// 🎨️ `vibrance` scales the saturation of dull colours more than of vivid ones, `saturation` scales all alike.
    Vibrance { vibrance: i32, saturation: i32 },
    /// 🧊️ A colour lookup table of side `size`, mixed with the original by `amount` percent.
    Lut { size: u32, table: Vec<[u8; 3]>, amount: u8 },
}

/// 🖌️ What a retouch brush does under its stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retouch {
    Clone { offset: [i32; 2] },
    Heal { offset: [i32; 2] },
    Smudge,
    Dodge { range: TonalRange },
    Burn { range: TonalRange },
}

/// ✏️ A brush path: points and size in sixteenths of a pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub points: Vec<[i32; 2]>,
    pub size: u32,
    pub hardness: u8,
    pub strength: u8,
}

semio_framework_value::artifact_retire_leaf!(Channel, Distribution, Shape);

/// ⛔️ Why an effect or brush cannot run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdjustError {
    /// 🎚️ A value is outside its range.
    Parameter(&'static str),
    /// 🔲️ A window is empty or outside the largest image.
    Region,
    /// 🧮️ A buffer does not match its window.
    Samples,
    /// ⏳️ The result was asked for before the job was done.
    Unfinished,
}

impl std::fmt::Display for AdjustError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parameter(what) => formatter.write_str(what),
            Self::Region => formatter.write_str("Window out of range"),
            Self::Samples => formatter.write_str("Window samples do not match the rectangle"),
            Self::Unfinished => formatter.write_str("The job is not finished"),
        }
    }
}

impl std::error::Error for AdjustError {}
