//! 🖼️ Compact, source-independent Draw raster reference and authenticated borrowing seam.
pub const BLOB_PAYLOAD_BYTES: u64 = 65_480;
pub const MAX_BLOB_BYTES: u64 = 268_435_456;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlobReference { pub version: u8, pub root: [u8; 32], pub size: u64, pub pages: u32 }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RasterReference { pub width: u32, pub height: u32, pub blob: BlobReference }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RasterError { InvalidReference, OutOfBounds, MissingPage, InvalidPage }
pub trait AuthenticatedRasterPages {
    fn page_len(&self, blob: &BlobReference, index: u32) -> Option<usize>;
    fn pixel(&self, blob: &BlobReference, index: u32, offset: usize) -> Option<[u8;4]>;
}
impl BlobReference {
    pub fn root_hex(&self) -> [u8; 64] {
        let alphabet = b"0123456789abcdef";
        let mut result = [0; 64];
        for (index, byte) in self.root.iter().copied().enumerate() {
            result[index * 2] = alphabet[(byte >> 4) as usize];
            result[index * 2 + 1] = alphabet[(byte & 15) as usize];
        }
        result
    }
    pub fn parse_root_hex(value: &[u8]) -> Result<[u8; 32], RasterError> {
        if value.len() != 64 { return Err(RasterError::InvalidReference); }
        fn digit(byte: u8) -> Option<u8> { match byte { b'0'..=b'9' => Some(byte - b'0'), b'a'..=b'f' => Some(byte - b'a' + 10), _ => None } }
        let mut result = [0; 32];
        for index in 0..32 { result[index] = digit(value[index * 2]).and_then(|high| digit(value[index * 2 + 1]).map(|low| high * 16 + low)).ok_or(RasterError::InvalidReference)?; }
        Ok(result)
    }
}
impl RasterReference {
    pub fn validate(&self) -> Result<(), RasterError> {
        let bytes = u64::from(self.width).checked_mul(u64::from(self.height)).and_then(|n| n.checked_mul(4)).ok_or(RasterError::InvalidReference)?;
        let pages = bytes.checked_add(BLOB_PAYLOAD_BYTES - 1).ok_or(RasterError::InvalidReference)? / BLOB_PAYLOAD_BYTES;
        if self.width == 0 || self.height == 0 || bytes > MAX_BLOB_BYTES || self.blob.version != 1 || self.blob.size != bytes || u64::from(self.blob.pages) != pages { return Err(RasterError::InvalidReference); }
        Ok(())
    }
    pub fn pixel<P: AuthenticatedRasterPages>(&self, pages: &P, x: u32, y: u32) -> Result<[u8; 4], RasterError> {
        self.validate()?;
        if x >= self.width || y >= self.height { return Err(RasterError::OutOfBounds); }
        let offset = (u64::from(y) * u64::from(self.width) + u64::from(x)) * 4;
        let index = (offset / BLOB_PAYLOAD_BYTES) as u32;
        let within = (offset % BLOB_PAYLOAD_BYTES) as usize;
        let page_len = pages.page_len(&self.blob, index).ok_or(RasterError::MissingPage)?;
        let expected = (self.blob.size - u64::from(index) * BLOB_PAYLOAD_BYTES).min(BLOB_PAYLOAD_BYTES) as usize;
        if page_len != expected { return Err(RasterError::InvalidPage); }
        pages.pixel(&self.blob, index, within).ok_or(RasterError::InvalidPage)
    }
}
