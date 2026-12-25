//! 💾️ Little endian byte encoding of checkpoints.

use semio_s_plugin_nest_foundation::{InstanceId, NestRefusal, StockId};

/// ✍️ Appends values to a byte buffer.
#[derive(Default)]
pub struct Writer(pub Vec<u8>);

impl Writer {
    /// 🔢️ An unsigned integer.
    pub fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    /// 🔣️ A float, bit exact.
    pub fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }

    /// 🏷️ An instance id.
    pub fn instance(&mut self, id: InstanceId) {
        self.u64(u64::from(id.part) << 32 | u64::from(id.copy));
    }

    /// 📦️ A stock id.
    pub fn stock(&mut self, id: StockId) {
        self.u64(u64::from(id.stock) << 32 | u64::from(id.copy));
    }
}

/// 📖️ Reads values back.
pub struct Reader<'a>(pub &'a [u8]);

impl Reader<'_> {
    /// 🔢️ An unsigned integer.
    pub fn u64(&mut self) -> Result<u64, NestRefusal> {
        let (head, rest) = self.0.split_first_chunk::<8>().ok_or(NestRefusal::Checkpoint { reason: "truncated" })?;
        self.0 = rest;
        Ok(u64::from_le_bytes(*head))
    }

    /// 🔟️ A count no larger than the bytes left can hold.
    pub fn count(&mut self) -> Result<usize, NestRefusal> {
        let n = self.u64()?;
        if n > self.0.len() as u64 / 8 {
            return Err(NestRefusal::Checkpoint { reason: "count out of range" });
        }
        Ok(n as usize)
    }

    /// 🔣️ A float.
    pub fn f64(&mut self) -> Result<f64, NestRefusal> {
        self.u64().map(f64::from_bits)
    }

    /// 🏷️ An instance id.
    pub fn instance(&mut self) -> Result<InstanceId, NestRefusal> {
        self.u64().map(|v| InstanceId::new((v >> 32) as u32, v as u32))
    }

    /// 📦️ A stock id.
    pub fn stock(&mut self) -> Result<StockId, NestRefusal> {
        self.u64().map(|v| StockId::new((v >> 32) as u32, v as u32))
    }
}

/// #️⃣️ FNV-1a fingerprint of a byte string.
pub fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}
