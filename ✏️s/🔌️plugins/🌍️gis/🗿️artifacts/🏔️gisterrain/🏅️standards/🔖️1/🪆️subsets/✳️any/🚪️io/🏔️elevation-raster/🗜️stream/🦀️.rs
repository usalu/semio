//! 🗜️ The bytes of one strip, tile or image stream as they are asked for: stored, PackBits, TIFF LZW or zlib Deflate over a
//! list of file ranges, holding at most one window of history.

use super::{Error, Payload};
use semio_framework_deflate::{InflateRunBudget, Inflater, RetainedInflateCloseStep};

const BUFFER: usize = 4096;
const WINDOW: usize = 32 * 1024;

/// 🏷️ How a stream is packed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packing { Stored, PackBits, Lzw, Zlib }

/// 📥️ The packed bytes of consecutive file ranges.
#[derive(Default)]
struct Ranges {
    ranges: Vec<[usize; 2]>,
    range: usize,
    offset: usize,
    buffer: Vec<u8>,
    at: usize,
}

impl Ranges {
    fn fill(&mut self, data: &Payload<'_>) -> Result<bool, Error> {
        if self.at < self.buffer.len() {
            return Ok(true);
        }
        while let Some(&[start, length]) = self.ranges.get(self.range) {
            if self.offset < length {
                self.buffer.resize(BUFFER.min(length - self.offset), 0);
                data.exact(start + self.offset, &mut self.buffer)?;
                self.offset += self.buffer.len();
                self.at = 0;
                return Ok(true);
            }
            self.range += 1;
            self.offset = 0;
        }
        Ok(false)
    }

    fn ended(&self) -> bool {
        self.ranges.get(self.range).is_none_or(|&[_, length]| self.offset >= length && self.range + 1 == self.ranges.len())
    }

    fn byte(&mut self, data: &Payload<'_>) -> Result<u8, Error> {
        if !self.fill(data)? {
            return Err(Error::Truncated);
        }
        self.at += 1;
        Ok(self.buffer[self.at - 1])
    }
}

/// 🪟️ An inflater whose history is one window, released when it goes.
struct Window(Inflater);

impl Window {
    fn new() -> Result<Self, Error> {
        let mut inflater = Inflater::try_new_retained(WINDOW, 2 * WINDOW).map_err(|_| Error::Unsupported)?;
        inflater.reserve_retained_history(2 * WINDOW).map_err(|_| Error::Dimensions)?;
        Ok(Self(inflater))
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        while !matches!(self.0.close_retained_step(usize::MAX, usize::MAX), RetainedInflateCloseStep::Complete) {}
    }
}

struct Lzw {
    prefix: Vec<u16>,
    suffix: Vec<u8>,
    bits: u32,
    count: u32,
    width: u32,
    next: usize,
    previous: Option<usize>,
    pending: Vec<u8>,
}

impl Lzw {
    fn new() -> Self {
        Self { prefix: vec![0; 4096], suffix: (0..4096).map(|code| code as u8).collect(), bits: 0, count: 0, width: 9, next: 258, previous: None, pending: Vec::new() }
    }

    /// 🧩️ Expands the next code into `pending`, last byte first. Codes are most significant bit first and widen one early.
    fn expand(&mut self, input: &mut Ranges, data: &Payload<'_>) -> Result<(), Error> {
        while self.count < self.width {
            self.bits = self.bits << 8 | u32::from(input.byte(data)?);
            self.count += 8;
        }
        self.count -= self.width;
        let code = (self.bits >> self.count) as usize & ((1 << self.width) - 1);
        if code == 256 {
            (self.width, self.next, self.previous) = (9, 258, None);
            return Ok(());
        }
        if code == 257 {
            return Err(Error::Truncated);
        }
        let known = code < self.next;
        if !known && (code != self.next || self.previous.is_none()) {
            return Err(Error::Samples);
        }
        let mut walk = if known { code } else { self.previous.ok_or(Error::Samples)? };
        let first_slot = self.pending.len();
        if !known {
            self.pending.push(0);
        }
        while walk >= 258 {
            self.pending.push(self.suffix[walk]);
            walk = usize::from(self.prefix[walk]);
        }
        self.pending.push(walk as u8);
        if !known {
            self.pending[first_slot] = walk as u8;
        }
        if let Some(previous) = self.previous {
            if self.next < 4096 {
                self.prefix[self.next] = previous as u16;
                self.suffix[self.next] = walk as u8;
                self.next += 1;
                if self.next + 1 == 1 << self.width && self.width < 12 {
                    self.width += 1;
                }
            }
        }
        self.previous = Some(code);
        Ok(())
    }
}

enum State {
    Stored,
    PackBits { literal: usize, repeat: usize, value: u8 },
    Lzw(Box<Lzw>),
    Zlib { window: Box<Window>, pending: Option<u8>, header: bool, done: bool },
}

/// 🚰️ One packed stream, read forward.
pub struct Stream {
    input: Ranges,
    state: State,
}

impl Stream {
    pub fn new(packing: Packing, ranges: Vec<[usize; 2]>) -> Result<Self, Error> {
        let state = match packing {
            Packing::Stored => State::Stored,
            Packing::PackBits => State::PackBits { literal: 0, repeat: 0, value: 0 },
            Packing::Lzw => State::Lzw(Box::new(Lzw::new())),
            Packing::Zlib => State::Zlib { window: Box::new(Window::new()?), pending: None, header: true, done: false },
        };
        Ok(Self { input: Ranges { ranges, ..Default::default() }, state })
    }

    /// 📖️ Fills all of `out` with the next unpacked bytes, or reports a stream that ends or breaks early.
    pub fn fill(&mut self, data: &Payload<'_>, out: &mut [u8]) -> Result<(), Error> {
        let mut written = 0;
        let Self { input, state } = self;
        match state {
            State::Stored => {
                while written < out.len() {
                    if !input.fill(data)? {
                        return Err(Error::Truncated);
                    }
                    let count = (out.len() - written).min(input.buffer.len() - input.at);
                    out[written..written + count].copy_from_slice(&input.buffer[input.at..input.at + count]);
                    input.at += count;
                    written += count;
                }
            }
            State::PackBits { literal, repeat, value } => {
                while written < out.len() {
                    if *literal > 0 {
                        out[written] = input.byte(data)?;
                        written += 1;
                        *literal -= 1;
                    } else if *repeat > 0 {
                        out[written] = *value;
                        written += 1;
                        *repeat -= 1;
                    } else {
                        match input.byte(data)? as i8 {
                            count @ 0.. => *literal = count as usize + 1,
                            -128 => {}
                            count => (*repeat, *value) = (usize::from(count.unsigned_abs()) + 1, input.byte(data)?),
                        }
                    }
                }
            }
            State::Lzw(lzw) => {
                while written < out.len() {
                    match lzw.pending.pop() {
                        Some(byte) => {
                            out[written] = byte;
                            written += 1;
                        }
                        None => lzw.expand(input, data)?,
                    }
                }
            }
            State::Zlib { window, pending, header, done } => {
                if std::mem::take(header) {
                    let [method, flags] = [input.byte(data)?, input.byte(data)?];
                    if method & 0x0f != 8 || !(u16::from(method) * 256 + u16::from(flags)).is_multiple_of(31) || flags & 0x20 != 0 {
                        return Err(Error::Samples);
                    }
                }
                while written < out.len() {
                    if *done {
                        return Err(Error::Truncated);
                    }
                    let more = input.fill(data)?;
                    let ends = !more || input.ended();
                    let fragment = if more { &input.buffer[input.at..] } else { &[] };
                    let budget = InflateRunBudget { actions: usize::MAX, copy_bytes: usize::MAX, copy_overhead: 0, work: u64::MAX, read_work: 0 };
                    let (run, result) = window.0.advance_run(pending, fragment, ends, &mut out[written..], budget, &mut || true);
                    result.map_err(|_| Error::Samples)?;
                    input.at += run.read;
                    written += run.written;
                    *done = run.done;
                    if run.actions == 0 && !more {
                        return Err(Error::Truncated);
                    }
                }
            }
        }
        Ok(())
    }
}
