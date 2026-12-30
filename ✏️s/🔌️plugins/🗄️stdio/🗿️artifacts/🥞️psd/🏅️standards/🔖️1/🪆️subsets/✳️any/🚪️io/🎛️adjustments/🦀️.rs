//! 🎛️ The fixed-layout adjustment blocks. Descriptor based adjustments (curves aside) are reported, not interpreted.

use crate::*;

/// 🎚️ One levels record: input black and white, output black and white, gamma times 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdLevels {
    pub input_black: u16,
    pub input_white: u16,
    pub output_black: u16,
    pub output_white: u16,
    pub gamma: u16,
}

impl PsdLevels {
    /// 🫥️ The record that changes nothing.
    pub const IDENTITY: Self = Self { input_black: 0, input_white: 255, output_black: 0, output_white: 255, gamma: 100 };
}

/// 🎛️ A decoded adjustment layer.
#[derive(Clone, Debug, PartialEq)]
pub enum PsdAdjustment {
    Threshold { level: u16 },
    Posterize { levels: u16 },
    /// 📊️ Composite, red, green and blue records.
    Levels([PsdLevels; 4]),
    ColorBalance { shadows: [i16; 3], midtones: [i16; 3], highlights: [i16; 3], preserve_luminosity: bool },
    HueSaturation { colorize: bool, hue: i16, saturation: i16, lightness: i16 },
    Exposure { exposure: f32, offset: f32, gamma: f32 },
    BrightnessContrast { brightness: i16, contrast: i16 },
}

/// 🔑️ Keys of adjustment layers this codec keeps but does not interpret.
pub const PSD_OPAQUE_ADJUSTMENT_KEYS: [&[u8; 4]; 9] = [b"curv", b"vibA", b"phfl", b"mixr", b"grdm", b"selc", b"blwh", b"clrL", b"nvrt"];

fn word(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*data.get(at)?, *data.get(at + 1)?]))
}

fn signed(data: &[u8], at: usize) -> Option<i16> {
    Some(word(data, at)? as i16)
}

fn float(data: &[u8], at: usize) -> Option<f32> {
    Some(f32::from_be_bytes([*data.get(at)?, *data.get(at + 1)?, *data.get(at + 2)?, *data.get(at + 3)?]))
}

fn words(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|value| value.to_be_bytes()).collect()
}

impl PsdAdjustment {
    /// 🔎️ The adjustment of a layer, or none when it has no fixed-layout block.
    pub fn read(layer: &PsdLayer) -> Option<Self> {
        layer.blocks.iter().find_map(|block| {
            let data = block.data.as_slice();
            Some(match &block.key {
                b"thrs" => Self::Threshold { level: word(data, 0)? },
                b"post" => Self::Posterize { levels: word(data, 0)? },
                b"brit" => Self::BrightnessContrast { brightness: signed(data, 0)?, contrast: signed(data, 2)? },
                b"levl" => {
                    let mut records = [PsdLevels::IDENTITY; 4];
                    for (index, record) in records.iter_mut().enumerate() {
                        let at = 2 + index * 10;
                        *record = PsdLevels { input_black: word(data, at)?, input_white: word(data, at + 2)?, output_black: word(data, at + 4)?, output_white: word(data, at + 6)?, gamma: word(data, at + 8)? };
                    }
                    Self::Levels(records)
                }
                b"blnc" => {
                    let range = |start: usize| Some([signed(data, start)?, signed(data, start + 2)?, signed(data, start + 4)?]);
                    Self::ColorBalance { shadows: range(0)?, midtones: range(6)?, highlights: range(12)?, preserve_luminosity: *data.get(18)? != 0 }
                }
                b"hue2" => Self::HueSaturation { colorize: *data.get(2)? != 0, hue: signed(data, 10)?, saturation: signed(data, 12)?, lightness: signed(data, 14)? },
                b"expA" => Self::Exposure { exposure: float(data, 2)?, offset: float(data, 6)?, gamma: float(data, 10)? },
                _ => return None,
            })
        })
    }

    /// 🧱️ The block that stores this adjustment.
    pub fn block(&self) -> PsdBlock {
        match self {
            Self::Threshold { level } => PsdBlock::new(b"thrs", words(&[*level, 0])),
            Self::Posterize { levels } => PsdBlock::new(b"post", words(&[*levels, 0])),
            Self::BrightnessContrast { brightness, contrast } => PsdBlock::new(b"brit", words(&[*brightness as u16, *contrast as u16, 127, 0])),
            Self::Levels(records) => {
                let mut data = words(&[2]);
                for index in 0..29 {
                    let record = records.get(index).copied().unwrap_or(PsdLevels::IDENTITY);
                    data.extend(words(&[record.input_black, record.input_white, record.output_black, record.output_white, record.gamma]));
                }
                PsdBlock::new(b"levl", data)
            }
            Self::ColorBalance { shadows, midtones, highlights, preserve_luminosity } => {
                let mut data: Vec<u8> = shadows.iter().chain(midtones).chain(highlights).flat_map(|value| value.to_be_bytes()).collect();
                data.extend([u8::from(*preserve_luminosity), 0]);
                PsdBlock::new(b"blnc", data)
            }
            Self::HueSaturation { colorize, hue, saturation, lightness } => {
                let mut data = vec![0, 2, u8::from(*colorize), 0, 0, 0, 0, 25, 0, 0];
                data.extend([hue, saturation, lightness].iter().flat_map(|value| value.to_be_bytes()));
                for start in [315_i16, 15, 75, 135, 195, 255] {
                    data.extend([start, start + 30, start + 60, start + 90, 0, 0, 0].iter().flat_map(|value| (value % 360).to_be_bytes()));
                }
                PsdBlock::new(b"hue2", data)
            }
            Self::Exposure { exposure, offset, gamma } => {
                let mut data = words(&[1]);
                data.extend([exposure, offset, gamma].iter().flat_map(|value| value.to_be_bytes()));
                data.extend([0, 0]);
                PsdBlock::new(b"expA", data)
            }
        }
    }
}
