//! 🧵️ Bounded point-quality encoding.

use super::*;

/// 🧵️ Resumable canonical point-quality JSON encoding over caller-owned indexed rows.
#[derive(semio_framework_value::RetireOwned)]
pub struct PointQualityEncoding {
    count: usize,
    framing: [Vec<u8>; 3],
    phase: u8,
    at: usize,
    quartet: [u8; 4],
    quartet_at: usize,
}

impl PointQualityEncoding {
    /// 🌱️ Creates an encoder for a nonempty sparse prefix within the inspection envelope.
    pub fn new(count: usize) -> Option<Self> {
        if count == 0 || count > POINTS_MAX { return None; }
        let errors = "semioErrorsMarker";
        let views = "semioViewsMarker";
        let frame = semio_framework_pack_json::to_json_string(&PointQualityAsset { count: count as u32, reprojection_error_px: errors.into(), view_count: views.into() });
        let first = frame.find(errors)?;
        let second = frame.find(views)?;
        if second < first + errors.len() { return None; }
        Some(Self { count, framing: [frame.as_bytes()[..first].to_vec(), frame.as_bytes()[first + errors.len()..second].to_vec(), frame.as_bytes()[second + views.len()..].to_vec()], phase: 0, at: 0, quartet: [0; 4], quartet_at: 4 })
    }

    /// ✅️ Whether the final framing byte has been returned.
    pub fn is_complete(&self) -> bool { self.phase == 5 }

    /// ⏭️ Returns at most the grant and one page of bytes, reading only rows needed for that page.
    /// The indexed rows must remain unchanged until encoding finishes.
    pub fn advance(&mut self, grant: usize, mut row: impl FnMut(usize) -> (f32, u16)) -> Vec<u8> {
        const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let limit = grant.min(4096);
        let mut output = Vec::with_capacity(limit);
        while output.len() < limit && self.phase < 5 {
            if self.phase % 2 == 0 {
                let text = &self.framing[usize::from(self.phase / 2)];
                let take = (limit - output.len()).min(text.len() - self.at);
                output.extend_from_slice(&text[self.at..self.at + take]);
                self.at += take;
                if self.at == text.len() { self.phase += 1; self.at = 0; }
                continue;
            }
            if self.quartet_at == 4 {
                let width = if self.phase == 1 { 4 } else { 2 };
                let total = self.count * width;
                if self.at == total { self.phase += 1; self.at = 0; continue; }
                let length = (total - self.at).min(3);
                let mut raw = [0u8; 3];
                for (offset, byte) in raw.iter_mut().take(length).enumerate() {
                    let index = self.at + offset;
                    let value = row(index / width);
                    *byte = if width == 4 { value.0.to_le_bytes()[index % width] } else { value.1.to_le_bytes()[index % width] };
                }
                self.at += length;
                self.quartet = [ALPHABET[(raw[0] >> 2) as usize], ALPHABET[(((raw[0] & 3) << 4) | (raw[1] >> 4)) as usize], if length > 1 { ALPHABET[(((raw[1] & 15) << 2) | (raw[2] >> 6)) as usize] } else { b'=' }, if length > 2 { ALPHABET[(raw[2] & 63) as usize] } else { b'=' }];
                self.quartet_at = 0;
            }
            let take = (limit - output.len()).min(4 - self.quartet_at);
            output.extend_from_slice(&self.quartet[self.quartet_at..self.quartet_at + take]);
            self.quartet_at += take;
        }
        output
    }
}

