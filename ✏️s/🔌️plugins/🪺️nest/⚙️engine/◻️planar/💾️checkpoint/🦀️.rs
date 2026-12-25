//! 💾️ A small little-endian byte codec for solver checkpoints.

use semio_s_plugin_nest_foundation::NestRefusal;

/// ✍️ Appends values.
#[derive(Default)]
pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn byte(&mut self, v: u8) {
        self.0.push(v);
    }
    pub fn int(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub fn size(&mut self, v: usize) {
        self.int(v as u64);
    }
    pub fn real(&mut self, v: f64) {
        self.int(v.to_bits());
    }
}

/// 📖️ Reads them back.
pub struct Reader<'a>(pub &'a [u8]);

const SHORT: NestRefusal = NestRefusal::Checkpoint { reason: "truncated" };

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], NestRefusal> {
        let (head, tail) = self.0.split_first_chunk::<N>().ok_or(SHORT)?;
        self.0 = tail;
        Ok(*head)
    }
    pub fn byte(&mut self) -> Result<u8, NestRefusal> {
        Ok(self.take::<1>()?[0])
    }
    pub fn int(&mut self) -> Result<u64, NestRefusal> {
        Ok(u64::from_le_bytes(self.take()?))
    }
    /// 🔢️ A count or index below `limit`.
    pub fn size(&mut self, limit: usize) -> Result<usize, NestRefusal> {
        usize::try_from(self.int()?).ok().filter(|&v| v < limit).ok_or(NestRefusal::Checkpoint { reason: "out-of-range" })
    }
    pub fn real(&mut self) -> Result<f64, NestRefusal> {
        Ok(f64::from_bits(self.int()?))
    }
}
