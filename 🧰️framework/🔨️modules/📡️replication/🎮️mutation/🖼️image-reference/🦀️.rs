//! 🖼️ The stored images an operation names, as an envelope carries them: one canonical line of text, so the hub and the
//! sync actors learn which blobs an edit needs without reading its payload.

/// 🧱️ Longest reference line of one envelope.
pub const ENVELOPE_REFERENCES_MAXIMUM_BYTES: usize = 8_192;

/// 🖼️ One stored image an operation names: the extent and the root address of its tile tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImageReference {
    pub root: [u8; 32],
    pub width: u32,
    pub height: u32,
}

impl ImageReference {
    /// ✍️ The canonical line of `references`: `<64 hex>:<width>x<height>` joined by `,`, sorted and without repeats; `None`
    /// for none.
    pub fn line(references: &[Self]) -> Option<String> {
        let mut sorted = references.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        let mut line = String::new();
        for reference in &sorted {
            if !line.is_empty() {
                line.push(',');
            }
            for byte in reference.root {
                line.push_str(&format!("{byte:02x}"));
            }
            line.push_str(&format!(":{}x{}", reference.width, reference.height));
        }
        (!line.is_empty()).then_some(line)
    }

    /// 👁️ The references of a canonical line; `None` when the line is not canonical or too long.
    pub fn parse(line: &str) -> Option<Vec<Self>> {
        if line.len() > ENVELOPE_REFERENCES_MAXIMUM_BYTES {
            return None;
        }
        let references = line.split(',').map(Self::parse_one).collect::<Option<Vec<_>>>()?;
        (Self::line(&references).as_deref() == Some(line)).then_some(references)
    }

    fn parse_one(text: &str) -> Option<Self> {
        let (hex, extent) = text.split_once(':')?;
        let (width, height) = extent.split_once('x')?;
        if hex.len() != 64 || !hex.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
            return None;
        }
        let mut root = [0; 32];
        for (index, byte) in root.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).ok()?;
        }
        let side = |digits: &str| digits.parse::<u32>().ok().filter(|side| *side > 0 && side.to_string() == digits);
        Some(Self { root, width: side(width)?, height: side(height)? })
    }
}
