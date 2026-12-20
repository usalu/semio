//! 🪣 Nonallocating destinations for already-admitted XML output.

pub(crate) trait ByteSink {
    fn remaining(&self) -> usize;
    fn push(&mut self, byte: u8) -> bool;
}

pub(crate) struct VecPage<'a> {
    page: &'a mut Vec<u8>,
    end: usize,
}

impl<'a> VecPage<'a> {
    pub(crate) fn new(page: &'a mut Vec<u8>, maximum_output_bytes: usize) -> Result<Self, ()> {
        if page.len() > maximum_output_bytes { return Err(()); }
        let end = page.capacity().min(maximum_output_bytes);
        Ok(Self { page, end })
    }
}

impl ByteSink for VecPage<'_> {
    fn remaining(&self) -> usize { self.end - self.page.len() }
    fn push(&mut self, byte: u8) -> bool {
        if self.remaining() == 0 { return false; }
        self.page.push(byte);
        true
    }
}

#[cfg(test)]
pub(crate) struct SliceWindow<'a> {
    bytes: &'a mut [u8],
    written: usize,
}

#[cfg(test)]
impl<'a> SliceWindow<'a> {
    pub(crate) fn new(bytes: &'a mut [u8]) -> Self { Self { bytes, written: 0 } }
}

#[cfg(test)]
impl ByteSink for SliceWindow<'_> {
    fn remaining(&self) -> usize { self.bytes.len() - self.written }
    fn push(&mut self, byte: u8) -> bool {
        if self.remaining() == 0 { return false; }
        self.bytes[self.written] = byte;
        self.written += 1;
        true
    }
}
