//! 🔌️ Reads a pack straight from borrowed paged octets, so no whole-pack copy is made.

use semio_framework_pack_error::PackRefusal;
use semio_framework_pack_source::PackSource;
use semio_framework_value::ByteReadSource;

/// 🪟️ Borrows one [`ByteReadSource`] as a random-access [`PackSource`]; the caller keeps custody of the octets.
pub struct ByteSourceReader<'a, S: ByteReadSource + ?Sized>(pub &'a S);

impl<S: ByteReadSource + ?Sized> PackSource for ByteSourceReader<'_, S> {
    type Error = PackRefusal;

    async fn len(&self) -> u64 {
        self.0.byte_len() as u64
    }

    async fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<usize, PackRefusal> {
        let total = self.0.byte_len() as u64;
        if offset > total {
            return Err(PackRefusal::Truncated(offset));
        }
        Ok(self.0.read_bytes(offset as usize, buf))
    }
}
