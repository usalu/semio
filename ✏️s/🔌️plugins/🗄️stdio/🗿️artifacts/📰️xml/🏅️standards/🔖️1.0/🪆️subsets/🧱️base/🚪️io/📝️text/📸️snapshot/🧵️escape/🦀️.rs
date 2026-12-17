//! 🔤 Bounded canonical XML escaping over stable UTF-8 input.

/// 🏷️ XML character data or a double-quoted attribute value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EscapeMode {
    Text,
    Attribute,
}

/// 🧵️ Resumable escaping state. Each call must use the same input bytes.
pub struct EscapeCursor {
    mode: EscapeMode,
    offset: usize,
    entity_offset: usize,
}

impl EscapeCursor {
    /// 🌱️ Start at the beginning of a stable input.
    pub fn new(mode: EscapeMode) -> Self {
        Self { mode, offset: 0, entity_offset: 0 }
    }

    /// ✅️ Whether the input has been completely emitted.
    pub fn is_done(&self, input: &str) -> bool {
        self.offset == input.len()
    }

    /// 📤️ Emit at most `output.len()` bytes, retaining partial entities between calls.
    pub fn write(&mut self, input: &str, output: &mut [u8]) -> usize {
        let bytes = input.as_bytes();
        let mut written = 0;
        while written < output.len() && self.offset < bytes.len() {
            let entity: Option<&[u8]> = match (self.mode, bytes[self.offset]) {
                (_, b'&') => Some(b"&amp;"),
                (_, b'<') => Some(b"&lt;"),
                (EscapeMode::Text, b'>') => Some(b"&gt;"),
                (_, b'\r') => Some(b"&#13;"),
                (EscapeMode::Attribute, b'"') => Some(b"&quot;"),
                (EscapeMode::Attribute, b'\t') => Some(b"&#9;"),
                (EscapeMode::Attribute, b'\n') => Some(b"&#10;"),
                _ => None,
            };
            if let Some(entity) = entity {
                let count = (entity.len() - self.entity_offset).min(output.len() - written);
                output[written..written + count].copy_from_slice(&entity[self.entity_offset..self.entity_offset + count]);
                written += count;
                self.entity_offset += count;
                if self.entity_offset == entity.len() {
                    self.offset += 1;
                    self.entity_offset = 0;
                }
            } else {
                output[written] = bytes[self.offset];
                written += 1;
                self.offset += 1;
            }
        }
        written
    }
}
