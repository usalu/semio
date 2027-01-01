//! 🧬️ The PSD document model. Layers are a tree, bottom-most first; samples are big-endian bytes at the document depth.

/// 🔢️ `8BPS` version: PSD (1) or the large-document PSB (2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum PsdVersion {
    #[default]
    Psd,
    Psb,
}

impl PsdVersion {
    /// 📏️ Largest width or height the format allows.
    pub const fn maximum_dimension(self) -> u32 {
        match self {
            Self::Psd => 30_000,
            Self::Psb => 300_000,
        }
    }
}

/// 🎨️ Colour mode of a header. A decoded document is always [`Self::Rgb`] or [`Self::Grayscale`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum PsdColorMode {
    Grayscale,
    Indexed,
    #[default]
    Rgb,
    Cmyk,
}

impl PsdColorMode {
    /// 🔢️ The header code.
    pub const fn code(self) -> u16 {
        match self {
            Self::Grayscale => 1,
            Self::Indexed => 2,
            Self::Rgb => 3,
            Self::Cmyk => 4,
        }
    }

    /// 🧮️ Colour channels of a pixel, transparency excluded.
    pub const fn channels(self) -> usize {
        match self {
            Self::Grayscale | Self::Indexed => 1,
            Self::Rgb => 3,
            Self::Cmyk => 4,
        }
    }

    /// 🏷️ The wire name of the projection schema.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Grayscale => "grayscale",
            Self::Indexed => "indexed",
            Self::Rgb => "rgb",
            Self::Cmyk => "cmyk",
        }
    }
}

macro_rules! blends {
    ($($variant:ident $key:literal $name:literal),* $(,)?) => {
        /// 🌓️ A layer blend mode; a key this codec does not know is kept.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
        pub enum PsdBlend {
            #[default]
            Normal,
            $($variant,)*
            Unknown([u8; 4]),
        }

        impl PsdBlend {
            /// 🔑️ The four byte key of the file.
            pub const fn key(self) -> [u8; 4] {
                match self {
                    Self::Normal => *b"norm",
                    $(Self::$variant => *$key,)*
                    Self::Unknown(key) => key,
                }
            }

            /// 🔎️ The mode of a key.
            pub fn from_key(key: [u8; 4]) -> Self {
                match &key {
                    b"norm" => Self::Normal,
                    $($key => Self::$variant,)*
                    _ => Self::Unknown(key),
                }
            }

            /// 🔎️ The mode of a wire name.
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    "normal" => Some(Self::Normal),
                    $($name => Some(Self::$variant),)*
                    _ => None,
                }
            }

            /// 🏷️ The wire name; raster's sixteen modes use raster's names.
            pub const fn name(self) -> &'static str {
                match self {
                    Self::Normal => "normal",
                    $(Self::$variant => $name,)*
                    Self::Unknown(_) => "unknown",
                }
            }
        }
    };
}

blends!(
    PassThrough b"pass" "passThrough", Dissolve b"diss" "dissolve", Darken b"dark" "darken", Multiply b"mul " "multiply",
    ColorBurn b"idiv" "colorBurn", LinearBurn b"lbrn" "linearBurn", DarkerColor b"dkCl" "darkerColor", Lighten b"lite" "lighten",
    Screen b"scrn" "screen", ColorDodge b"div " "colorDodge", LinearDodge b"lddg" "linearDodge", LighterColor b"lgCl" "lighterColor",
    Overlay b"over" "overlay", SoftLight b"sLit" "softLight", HardLight b"hLit" "hardLight", VividLight b"vLit" "vividLight",
    LinearLight b"lLit" "linearLight", PinLight b"pLit" "pinLight", HardMix b"hMix" "hardMix", Difference b"diff" "difference",
    Exclusion b"smud" "exclusion", Subtract b"fsub" "subtract", Divide b"fdiv" "divide", Hue b"hue " "hue",
    Saturation b"sat " "saturation", Color b"colr" "color", Luminosity b"lum " "luminosity",
);

/// 📐️ A rectangle in document pixels; right and bottom are exclusive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct PsdRect {
    pub top: i32,
    pub left: i32,
    pub bottom: i32,
    pub right: i32,
}

impl PsdRect {
    /// ↔️ Width, zero for an inverted rectangle.
    pub fn width(self) -> usize {
        usize::try_from(i64::from(self.right) - i64::from(self.left)).unwrap_or(0)
    }

    /// ↕️ Height, zero for an inverted rectangle.
    pub fn height(self) -> usize {
        usize::try_from(i64::from(self.bottom) - i64::from(self.top)).unwrap_or(0)
    }
}

/// 🧱️ A tagged additional-information block, kept as read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PsdBlock {
    pub signature: [u8; 4],
    pub key: [u8; 4],
    pub data: Vec<u8>,
}

impl PsdBlock {
    /// ➕️ A block with the ordinary signature.
    pub fn new(key: &[u8; 4], data: Vec<u8>) -> Self {
        Self { signature: *b"8BIM", key: *key, data }
    }
}

/// 🗃️ One image resource, kept as read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PsdResource {
    pub signature: [u8; 4],
    pub id: u16,
    pub name: Vec<u8>,
    pub data: Vec<u8>,
}

/// 🧩️ Samples of one channel. Ids: `0..` colour, `-1` transparency, `-2` layer mask, `-3` real layer mask.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PsdPlane {
    pub id: i16,
    pub data: Vec<u8>,
}

/// 🎭️ A layer mask: its rectangle, the coverage outside it, its flags and the remaining mask bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PsdMask {
    pub rect: PsdRect,
    pub default_color: u8,
    pub flags: u8,
    pub parameters: Vec<u8>,
}

impl PsdMask {
    /// 🚫️ Whether the mask is switched off.
    pub const fn disabled(&self) -> bool {
        self.flags & 2 != 0
    }

    /// 📐️ The rectangle of the `-3` channel: the last sixteen bytes of a long mask record.
    pub fn real_rect(&self) -> Option<PsdRect> {
        let tail = self.parameters.len().checked_sub(16).filter(|_| self.parameters.len() >= 18)?;
        let at = |index: usize| i32::from_be_bytes([self.parameters[tail + index], self.parameters[tail + index + 1], self.parameters[tail + index + 2], self.parameters[tail + index + 3]]);
        Some(PsdRect { top: at(0), left: at(4), bottom: at(8), right: at(12) })
    }
}

/// 📁️ The content of a group layer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PsdGroup {
    pub open: bool,
    pub children: Vec<PsdLayer>,
}

/// 🥞️ One layer or group. `blocks` holds every additional block except the name and section blocks, which are decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PsdLayer {
    pub name: String,
    pub rect: PsdRect,
    pub blend: PsdBlend,
    pub opacity: u8,
    pub clipping: bool,
    pub flags: u8,
    pub mask: Option<PsdMask>,
    pub blending_ranges: Vec<u8>,
    pub blocks: Vec<PsdBlock>,
    pub planes: Vec<PsdPlane>,
    pub group: Option<PsdGroup>,
}

impl Default for PsdLayer {
    fn default() -> Self {
        Self { name: String::new(), rect: PsdRect::default(), blend: PsdBlend::Normal, opacity: 255, clipping: false, flags: 0, mask: None, blending_ranges: Vec::new(), blocks: Vec::new(), planes: Vec::new(), group: None }
    }
}

impl PsdLayer {
    /// 👁️ Whether the layer is shown.
    pub const fn visible(&self) -> bool {
        self.flags & 2 == 0
    }

    /// 👁️ Shows or hides the layer.
    pub fn set_visible(&mut self, visible: bool) {
        self.flags = if visible { self.flags & !2 } else { self.flags | 2 };
    }

    /// 🧩️ The samples of a channel.
    pub fn plane(&self, id: i16) -> Option<&[u8]> {
        self.planes.iter().find(|plane| plane.id == id).map(|plane| plane.data.as_slice())
    }

    /// 🧱️ The data of the first block with `key`.
    pub fn block(&self, key: &[u8; 4]) -> Option<&[u8]> {
        self.blocks.iter().find(|block| &block.key == key).map(|block| block.data.as_slice())
    }
}

/// 📄️ A whole document. `composite` holds the merged planes: the colour channels, then transparency or extra channels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PsdDocument {
    pub version: PsdVersion,
    pub width: u32,
    pub height: u32,
    pub depth: u16,
    pub color_mode: PsdColorMode,
    pub source_color_mode: PsdColorMode,
    pub color_mode_data: Vec<u8>,
    pub resources: Vec<PsdResource>,
    pub layers: Vec<PsdLayer>,
    pub merged_alpha: bool,
    pub global_mask: Vec<u8>,
    pub blocks: Vec<PsdBlock>,
    pub composite: Vec<Vec<u8>>,
}

impl PsdDocument {
    /// 🗃️ The data of the first resource with `id`.
    pub fn resource(&self, id: u16) -> Option<&[u8]> {
        self.resources.iter().find(|resource| resource.id == id).map(|resource| resource.data.as_slice())
    }

    /// 🧮️ Bytes of one sample.
    pub fn sample_bytes(&self) -> usize {
        usize::from(self.depth / 8).max(1)
    }
}
