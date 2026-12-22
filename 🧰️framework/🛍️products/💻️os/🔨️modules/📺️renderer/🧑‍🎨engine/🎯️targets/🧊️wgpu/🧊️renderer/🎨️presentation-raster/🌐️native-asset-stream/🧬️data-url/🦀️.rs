//! 🧬️ Bounded, resumable decoding of persisted base64 data URLs.

pub struct DataUrlCursor {
    source_len: usize,
    body_start: usize,
    position: usize,
    page_bytes: usize,
    carry: [u8; 2],
    carry_len: usize,
}

impl DataUrlCursor {
    /// 📥️ Validates the bounded header and reserves no more than the response byte ceiling.
    pub fn new(url: &str, max_bytes: usize, page_bytes: usize) -> Result<Self, &'static str> {
        if !url.starts_with("data:") || page_bytes < 3 { return Err("invalid data URL"); }
        let comma = url.as_bytes().iter().take(257).position(|byte| *byte == b',').ok_or("data URL header exceeded its limit")?;
        let header = &url[5..comma];
        if !header.ends_with(";base64") { return Err("data URL is not base64"); }
        let body = &url.as_bytes()[comma + 1..];
        if !body.len().is_multiple_of(4) { return Err("invalid data URL base64 length"); }
        let padding = usize::from(body.last() == Some(&b'=')) + usize::from(body.len() > 1 && body[body.len() - 2] == b'=');
        let bytes = (body.len() / 4).checked_mul(3).and_then(|count| count.checked_sub(padding)).ok_or("data URL length overflowed")?;
        if bytes > max_bytes { return Err("data URL exceeded response byte credits"); }
        Ok(Self { source_len: url.len(), body_start: comma + 1, position: 0, page_bytes, carry: [0; 2], carry_len: 0 })
    }

    /// 📄️ Decodes at most one response page and preserves the source URL for later turns.
    pub fn next(&mut self, url: &str) -> Result<Option<Vec<u8>>, &'static str> {
        if url.len() != self.source_len { return Err("data URL source changed"); }
        let body = &url.as_bytes()[self.body_start..];
        if self.position == body.len() && self.carry_len == 0 { return Ok(None); }
        let mut output = Vec::with_capacity(self.page_bytes);
        output.extend_from_slice(&self.carry[..self.carry_len]);
        self.carry_len = 0;
        while output.len() < self.page_bytes && self.position < body.len() {
            let end = self.position + 4;
            let quad: [u8; 4] = body[self.position..end].try_into().expect("base64 quartet");
            let (decoded, count) = base64_codec::decode_standard_quad(quad, self.position, end == body.len()).map_err(|_| "invalid base64 data")?;
            self.position = end;
            let copied = count.min(self.page_bytes - output.len());
            output.extend_from_slice(&decoded[..copied]);
            self.carry_len = count - copied;
            self.carry[..self.carry_len].copy_from_slice(&decoded[copied..count]);
        }
        Ok(Some(output))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
