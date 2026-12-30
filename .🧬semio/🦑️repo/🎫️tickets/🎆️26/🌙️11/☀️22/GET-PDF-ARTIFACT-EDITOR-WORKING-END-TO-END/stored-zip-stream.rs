const FRAME_BYTES: usize = 4096;
const UTF8_DESCRIPTOR: u16 = (1 << 11) | (1 << 3);
const END_BYTES: usize = 22;
const LOCAL_BYTES: usize = 30;
const CENTRAL_BYTES: usize = 46;
const DESCRIPTOR_BYTES: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamError { WrongPhase, Limit, Cancelled, Allocation }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZipPhase {
    BetweenEntries,
    Local,
    Content,
    Descriptor,
    Directory,
    End,
    Complete,
}

struct Entry { name: String, offset: u32, length: u32, crc: u32 }

pub struct StoredZipStream {
    entries: Vec<Entry>,
    current: Option<Entry>,
    expected: usize,
    directory: u32,
    index: usize,
    at: usize,
    output: u32,
    limit: u32,
    crc: u32,
    phase: ZipPhase,
    failure: Option<StreamError>,
}

impl StoredZipStream {
    pub fn new(expected: usize, limit: u32) -> Result<Self, StreamError> {
        if expected >= usize::from(u16::MAX) || limit < END_BYTES as u32 || limit > 134_217_728 {
            return Err(StreamError::Limit);
        }
        let mut entries = Vec::new();
        entries.try_reserve_exact(expected).map_err(|_| StreamError::Allocation)?;
        Ok(Self {
            entries, current: None, expected, directory: 0, index: 0, at: 0, output: 0,
            limit, crc: u32::MAX, phase: ZipPhase::BetweenEntries, failure: None,
        })
    }

    pub fn phase(&self) -> Result<ZipPhase, StreamError> { self.failure.map_or(Ok(self.phase), Err) }
    pub fn position(&self) -> u32 { self.output }

    pub fn begin(&mut self, name: String) -> Result<(), (StreamError, String)> {
        let phase = match self.phase() { Ok(phase) => phase, Err(error) => return Err((error, name)) };
        if phase != ZipPhase::BetweenEntries || self.entries.len() >= self.expected {
            return Err((StreamError::WrongPhase, name));
        }
        if name.is_empty() || name.len() > usize::from(u16::MAX) {
            return Err((StreamError::Limit, name));
        }
        self.current = Some(Entry { name, offset: self.output, length: 0, crc: 0 });
        self.crc = u32::MAX;
        self.at = 0;
        self.phase = ZipPhase::Local;
        Ok(())
    }

    pub fn payload(&mut self, source: &[u8], output: &mut [u8]) -> Result<usize, StreamError> {
        if self.phase()? != ZipPhase::Content { return Err(StreamError::WrongPhase); }
        let count = source.len().min(output.len()).min(FRAME_BYTES);
        self.reserve(count)?;
        let bytes = &source[..count];
        output[..count].copy_from_slice(bytes);
        self.crc = crc_update(self.crc, bytes);
        self.current.as_mut().expect("active stored entry").length += count as u32;
        self.output += count as u32;
        Ok(count)
    }

    pub fn end_entry(&mut self) -> Result<(), StreamError> {
        if self.phase()? != ZipPhase::Content { return Err(StreamError::WrongPhase); }
        self.current.as_mut().expect("active stored entry").crc = !self.crc;
        self.at = 0;
        self.phase = ZipPhase::Descriptor;
        Ok(())
    }

    pub fn begin_directory(&mut self) -> Result<(), StreamError> {
        if self.phase()? != ZipPhase::BetweenEntries || self.entries.len() != self.expected {
            return Err(StreamError::WrongPhase);
        }
        self.directory = self.output;
        self.phase = if self.entries.is_empty() { ZipPhase::End } else { ZipPhase::Directory };
        Ok(())
    }

    pub fn frame(&mut self, output: &mut [u8]) -> Result<usize, StreamError> {
        let phase = self.phase()?;
        let local;
        let descriptor;
        let central;
        let end;
        let (header, name): (&[u8], &[u8]) = match phase {
            ZipPhase::Local => {
                let entry = self.current.as_ref().expect("local entry");
                local = local_header(entry);
                (&local, entry.name.as_bytes())
            }
            ZipPhase::Descriptor => {
                descriptor = data_descriptor(self.current.as_ref().expect("closing entry"));
                (&descriptor, &[])
            }
            ZipPhase::Directory => {
                let entry = &self.entries[self.index];
                central = central_header(entry);
                (&central, entry.name.as_bytes())
            }
            ZipPhase::End => {
                end = end_header(self.directory, self.output - self.directory - self.at as u32, self.expected);
                (&end, &[])
            }
            _ => return Err(StreamError::WrongPhase),
        };
        let frame_bytes = header.len() + name.len();
        let count = (frame_bytes - self.at).min(output.len()).min(FRAME_BYTES);
        if count as u32 > self.limit - self.output {
            self.failure = Some(StreamError::Limit);
            return Err(StreamError::Limit);
        }
        let header_bytes = header.len().saturating_sub(self.at).min(count);
        if header_bytes > 0 {
            output[..header_bytes].copy_from_slice(&header[self.at..self.at + header_bytes]);
        }
        let name_at = (self.at + header_bytes).saturating_sub(header.len());
        output[header_bytes..count].copy_from_slice(&name[name_at..name_at + count - header_bytes]);
        self.at += count;
        self.output += count as u32;
        if self.at == frame_bytes { self.finish_frame(phase); }
        Ok(count)
    }

    pub fn cancel(&mut self) {
        if self.phase != ZipPhase::Complete { self.failure.get_or_insert(StreamError::Cancelled); }
    }

    fn reserve(&mut self, count: usize) -> Result<(), StreamError> {
        if count as u32 > self.limit - self.output {
            self.failure = Some(StreamError::Limit);
            return Err(StreamError::Limit);
        }
        Ok(())
    }

    fn finish_frame(&mut self, phase: ZipPhase) {
        self.at = 0;
        self.phase = match phase {
            ZipPhase::Local => ZipPhase::Content,
            ZipPhase::Descriptor => {
                self.entries.push(self.current.take().expect("closed entry"));
                ZipPhase::BetweenEntries
            }
            ZipPhase::Directory => {
                self.index += 1;
                if self.index == self.entries.len() { ZipPhase::End } else { ZipPhase::Directory }
            }
            ZipPhase::End => ZipPhase::Complete,
            _ => unreachable!("only a framing phase can finish a frame"),
        };
    }
}

fn local_header(entry: &Entry) -> [u8; LOCAL_BYTES] {
    let mut bytes = [0; LOCAL_BYTES];
    put32(&mut bytes, 0, 0x0403_4b50);
    put16(&mut bytes, 4, 20);
    put16(&mut bytes, 6, UTF8_DESCRIPTOR);
    put16(&mut bytes, 12, 33);
    put16(&mut bytes, 26, entry.name.len() as u16);
    bytes
}

fn data_descriptor(entry: &Entry) -> [u8; DESCRIPTOR_BYTES] {
    let mut bytes = [0; DESCRIPTOR_BYTES];
    put32(&mut bytes, 0, 0x0807_4b50);
    put32(&mut bytes, 4, entry.crc);
    put32(&mut bytes, 8, entry.length);
    put32(&mut bytes, 12, entry.length);
    bytes
}

fn central_header(entry: &Entry) -> [u8; CENTRAL_BYTES] {
    let mut bytes = [0; CENTRAL_BYTES];
    put32(&mut bytes, 0, 0x0201_4b50);
    put16(&mut bytes, 4, 20);
    put16(&mut bytes, 6, 20);
    put16(&mut bytes, 8, UTF8_DESCRIPTOR);
    put16(&mut bytes, 14, 33);
    put32(&mut bytes, 16, entry.crc);
    put32(&mut bytes, 20, entry.length);
    put32(&mut bytes, 24, entry.length);
    put16(&mut bytes, 28, entry.name.len() as u16);
    put32(&mut bytes, 42, entry.offset);
    bytes
}

fn end_header(directory: u32, length: u32, count: usize) -> [u8; END_BYTES] {
    let mut bytes = [0; END_BYTES];
    put32(&mut bytes, 0, 0x0605_4b50);
    put16(&mut bytes, 8, count as u16);
    put16(&mut bytes, 10, count as u16);
    put32(&mut bytes, 12, length);
    put32(&mut bytes, 16, directory);
    bytes
}

fn put16(output: &mut [u8], at: usize, value: u16) { output[at..at + 2].copy_from_slice(&value.to_le_bytes()); }
fn put32(output: &mut [u8], at: usize, value: u32) { output[at..at + 4].copy_from_slice(&value.to_le_bytes()); }
