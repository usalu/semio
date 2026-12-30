const PNG_SLOT_BYTES: usize = 4096;

struct PngSlot {
    bytes: [u8; PNG_SLOT_BYTES],
    length: usize,
    sent: usize,
    produced: usize,
    maximum: usize,
}

impl PngSlot {
    fn new(width: u32, height: u32, maximum: usize) -> Result<Self, FrameError> {
        if width == 0 || height == 0 || maximum < 33 {
            return Err(FrameError::Extent);
        }
        let mut slot = Self { bytes: [0; PNG_SLOT_BYTES], length: 0, sent: 0, produced: 0, maximum };
        let mut header = [0; 13];
        header[..4].copy_from_slice(&width.to_be_bytes());
        header[4..8].copy_from_slice(&height.to_be_bytes());
        header[8..].copy_from_slice(&[8, 6, 0, 0, 0]);
        slot.bytes[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
        slot.put_frame(8, b"IHDR", &header)?;
        Ok(slot)
    }

    fn put_frame(&mut self, start: usize, kind: &[u8; 4], bytes: &[u8]) -> Result<(), FrameError> {
        if !self.pending().is_empty() { return Err(FrameError::Incomplete); }
        let length = start + bytes.len() + 12;
        let produced = self.produced.checked_add(length).ok_or(FrameError::Extent)?;
        if length > self.bytes.len() || produced > self.maximum { return Err(FrameError::OutputCapacity); }
        let crc = !crc_update(crc_update(u32::MAX, kind), bytes);
        self.bytes[start..start + 4].copy_from_slice(&(bytes.len() as u32).to_be_bytes());
        self.bytes[start + 4..start + 8].copy_from_slice(kind);
        self.bytes[start + 8..length - 4].copy_from_slice(bytes);
        self.bytes[length - 4..length].copy_from_slice(&crc.to_be_bytes());
        self.sent = 0;
        self.length = length;
        self.produced = produced;
        Ok(())
    }

    fn pending(&self) -> &[u8] { &self.bytes[self.sent..self.length] }

    fn consume(&mut self, bytes: usize) -> Result<(), FrameError> {
        if bytes > self.pending().len() { return Err(FrameError::Extent); }
        self.sent += bytes;
        Ok(())
    }
}
