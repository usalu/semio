//! 🗜️ Zstandard decompression into a buffer of a known size, as KTX2 supercompression stores one level. The output can
//! never grow past that size; dictionaries are refused and a content checksum is verified.
//!
//! @see https://www.rfc-editor.org/rfc/rfc8878

/// 🚧️ The data is not Zstandard, needs a dictionary, or does not decode to exactly the expected length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZstdError(pub &'static str);

impl std::fmt::Display for ZstdError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "zstd: {}", self.0)
    }
}

impl std::error::Error for ZstdError {}

type Out<T> = Result<T, ZstdError>;

const LARGEST_BLOCK: usize = 128 * 1024;
const LITERAL_BASE: [u32; 36] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 18, 20, 22, 24, 28, 32, 40, 48, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 65536];
const LITERAL_BITS: [u32; 36] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 3, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const MATCH_BASE: [u32; 53] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 37, 39, 41, 43, 47, 51, 59, 67, 83, 99, 131, 259, 515, 1027, 2051, 4099, 8195, 16387, 32771, 65539];
const MATCH_BITS: [u32; 53] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 3, 3, 4, 4, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const LITERAL_DEFAULT: [i16; 36] = [4, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 2, 1, 1, 1, 1, 1, -1, -1, -1, -1];
const MATCH_DEFAULT: [i16; 53] = [1, 4, 3, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1, -1];
const OFFSET_DEFAULT: [i16; 29] = [1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1];

fn take<'a>(bytes: &mut &'a [u8], length: usize) -> Out<&'a [u8]> {
    let (head, tail) = bytes.split_at_checked(length).ok_or(ZstdError("truncated"))?;
    *bytes = tail;
    Ok(head)
}

fn little(bytes: &[u8]) -> u64 {
    bytes.iter().rev().fold(0, |value, byte| (value << 8) | u64::from(*byte))
}

/// 🔢️ `count` bits starting at bit `at` of `bytes`, zero outside them.
fn window(bytes: &[u8], at: isize, count: u32) -> u64 {
    let mut value = 0u64;
    let skipped = (-at).clamp(0, count as isize) as u32;
    let start = at.max(0) as usize;
    let mut held = 0u64;
    for index in 0..8 {
        held |= u64::from(bytes.get(start / 8 + index).copied().unwrap_or(0)) << (index * 8);
    }
    value |= (held >> (start % 8)) & ((1u64 << (count - skipped)) - 1);
    value << skipped
}

/// ⏪️ A stream read from its last bit down to its first, after the marker bit that ends it.
struct Backward<'a> {
    bytes: &'a [u8],
    left: isize,
}

impl<'a> Backward<'a> {
    fn new(bytes: &'a [u8]) -> Out<Self> {
        let last = bytes.last().copied().filter(|last| *last != 0).ok_or(ZstdError("bit stream without end marker"))?;
        Ok(Self { bytes, left: (bytes.len() * 8) as isize - last.leading_zeros() as isize - 1 })
    }

    fn peek(&self, count: u32) -> u32 {
        window(self.bytes, self.left - count as isize, count) as u32
    }

    fn take(&mut self, count: u32) -> u32 {
        let value = self.peek(count);
        self.left -= count as isize;
        value
    }
}

#[derive(Clone, Copy, Default)]
struct State {
    symbol: u8,
    bits: u8,
    base: u16,
}

/// 🌳️ A finite state entropy decoding table.
#[derive(Clone)]
struct Fse {
    log: u32,
    states: Vec<State>,
}

impl Fse {
    fn single(symbol: u8) -> Self {
        Self { log: 0, states: vec![State { symbol, bits: 0, base: 0 }] }
    }

    fn build(probabilities: &[i16], log: u32) -> Self {
        let size = 1usize << log;
        let mut states = vec![State::default(); size];
        let mut next = [0u16; 256];
        let mut high = size;
        for (symbol, probability) in probabilities.iter().enumerate() {
            if *probability == -1 {
                high -= 1;
                states[high].symbol = symbol as u8;
                next[symbol] = 1;
            }
        }
        let step = (size >> 1) + (size >> 3) + 3;
        let mut at = 0;
        for (symbol, probability) in probabilities.iter().enumerate() {
            if *probability <= 0 {
                continue;
            }
            next[symbol] = *probability as u16;
            for _ in 0..*probability {
                states[at].symbol = symbol as u8;
                at = (at + step) & (size - 1);
                while at >= high {
                    at = (at + step) & (size - 1);
                }
            }
        }
        for state in &mut states {
            let count = next[usize::from(state.symbol)];
            next[usize::from(state.symbol)] += 1;
            state.bits = (log - (15 - count.leading_zeros())) as u8;
            state.base = ((u32::from(count) << state.bits) - size as u32) as u16;
        }
        Self { log, states }
    }

    /// 📖️ Reads a table description and returns the table with the number of bytes it took.
    fn read(bytes: &[u8], largest_log: u32, symbols: usize) -> Out<(Self, usize)> {
        let mut at = 0isize;
        let mut read = |count: u32| {
            let value = window(bytes, at, count) as u32;
            at += count as isize;
            value
        };
        let log = read(4) + 5;
        if log > largest_log {
            return Err(ZstdError("table accuracy"));
        }
        let mut remaining = (1i32 << log) + 1;
        let mut probabilities = Vec::with_capacity(symbols);
        while remaining > 1 && probabilities.len() < symbols {
            let width = 32 - (remaining as u32).leading_zeros();
            let mut value = read(width - 1) as i32;
            let threshold = (1i32 << width) - 1 - remaining;
            if value >= threshold {
                value += (read(1) as i32) << (width - 1);
                if value >= 1 << (width - 1) {
                    value -= threshold;
                }
            }
            let probability = value - 1;
            remaining -= probability.abs();
            probabilities.push(probability as i16);
            if probability == 0 {
                loop {
                    let repeat = read(2);
                    probabilities.extend(std::iter::repeat_n(0, repeat as usize));
                    if repeat != 3 || probabilities.len() > symbols {
                        break;
                    }
                }
            }
        }
        if remaining != 1 || probabilities.len() > symbols {
            return Err(ZstdError("table description"));
        }
        let used = (at as usize).div_ceil(8);
        if used > bytes.len() {
            return Err(ZstdError("truncated table description"));
        }
        Ok((Self::build(&probabilities, log), used))
    }

    fn start(&self, bits: &mut Backward<'_>) -> usize {
        bits.take(self.log) as usize
    }

    fn symbol(&self, state: usize) -> u8 {
        self.states[state].symbol
    }

    fn advance(&self, state: &mut usize, bits: &mut Backward<'_>) {
        let entry = self.states[*state];
        *state = usize::from(entry.base) + bits.take(u32::from(entry.bits)) as usize;
    }
}

/// 🌲️ A Huffman table of literals: symbol and code length by the next `width` bits.
struct Huffman {
    width: u32,
    lookup: Vec<(u8, u8)>,
}

impl Huffman {
    fn read(bytes: &mut &[u8]) -> Out<Self> {
        let header = usize::from(take(bytes, 1)?[0]);
        let mut weights = Vec::with_capacity(256);
        if header >= 128 {
            let count = header - 127;
            let packed = take(bytes, count.div_ceil(2))?;
            weights.extend((0..count).map(|index| if index % 2 == 0 { packed[index / 2] >> 4 } else { packed[index / 2] & 15 }));
        } else {
            let coded = take(bytes, header)?;
            let (table, used) = Fse::read(coded, 6, 256)?;
            let mut bits = Backward::new(&coded[used..])?;
            let mut states = [table.start(&mut bits), table.start(&mut bits)];
            let mut turn = 0;
            loop {
                if weights.len() >= 254 {
                    return Err(ZstdError("too many weights"));
                }
                weights.push(table.symbol(states[turn]));
                table.advance(&mut states[turn], &mut bits);
                turn ^= 1;
                if bits.left < 0 {
                    weights.push(table.symbol(states[turn]));
                    break;
                }
            }
        }
        if weights.iter().any(|weight| *weight > 11) {
            return Err(ZstdError("weight"));
        }
        let total: u32 = weights.iter().filter(|weight| **weight > 0).map(|weight| 1u32 << (weight - 1)).sum();
        if total == 0 {
            return Err(ZstdError("empty code"));
        }
        let width = 32 - total.leading_zeros();
        let left = (1u32 << width) - total;
        if width > 11 || !left.is_power_of_two() {
            return Err(ZstdError("incomplete code"));
        }
        weights.push(left.trailing_zeros() as u8 + 1);
        let mut lookup = Vec::with_capacity(1 << width);
        for weight in 1..=width as u8 {
            for (symbol, _) in weights.iter().enumerate().filter(|(_, own)| **own == weight) {
                lookup.extend(std::iter::repeat_n((symbol as u8, width as u8 + 1 - weight), 1 << (weight - 1)));
            }
        }
        if lookup.len() != 1 << width {
            return Err(ZstdError("incomplete code"));
        }
        Ok(Self { width, lookup })
    }

    fn decode(&self, stream: &[u8], count: usize, out: &mut Vec<u8>) -> Out<()> {
        let mut bits = Backward::new(stream)?;
        for _ in 0..count {
            let (symbol, length) = self.lookup[bits.peek(self.width) as usize];
            bits.left -= isize::from(length);
            out.push(symbol);
        }
        if bits.left != 0 {
            return Err(ZstdError("literal stream length"));
        }
        Ok(())
    }
}

/// 🧠️ What one block leaves for the next of the same frame.
struct Frame {
    huffman: Option<Huffman>,
    tables: [Option<Fse>; 3],
    offsets: [usize; 3],
}

fn literals(bytes: &mut &[u8], frame: &mut Frame) -> Out<Vec<u8>> {
    let first = *bytes.first().ok_or(ZstdError("truncated"))?;
    let (kind, format) = (first & 3, (first >> 2) & 3);
    if kind < 2 {
        let (header, shift) = match format {
            1 => (2, 4),
            3 => (3, 4),
            _ => (1, 3),
        };
        let length = (little(take(bytes, header)?) >> shift) as usize;
        if length > LARGEST_BLOCK {
            return Err(ZstdError("literal length"));
        }
        return Ok(if kind == 0 { take(bytes, length)?.to_vec() } else { vec![take(bytes, 1)?[0]; length] });
    }
    let (header, width) = match format {
        0 | 1 => (3, 10),
        2 => (4, 14),
        _ => (5, 18),
    };
    let packed = little(take(bytes, header)?);
    let length = ((packed >> 4) & ((1 << width) - 1)) as usize;
    let compressed = ((packed >> (4 + width)) & ((1 << width) - 1)) as usize;
    if length > LARGEST_BLOCK {
        return Err(ZstdError("literal length"));
    }
    let mut body = take(bytes, compressed)?;
    if kind == 2 {
        frame.huffman = Some(Huffman::read(&mut body)?);
    }
    let huffman = frame.huffman.as_ref().ok_or(ZstdError("no table to repeat"))?;
    let mut out = Vec::with_capacity(length);
    if format == 0 {
        huffman.decode(body, length, &mut out)?;
    } else {
        let jumps = take(&mut body, 6)?;
        let segment = length.div_ceil(4);
        let last = length.checked_sub(segment * 3).ok_or(ZstdError("literal length"))?;
        for index in 0..3 {
            let size = little(&jumps[index * 2..index * 2 + 2]) as usize;
            huffman.decode(take(&mut body, size)?, segment, &mut out)?;
        }
        huffman.decode(body, last, &mut out)?;
    }
    Ok(out)
}

fn table(mode: u8, bytes: &mut &[u8], previous: &mut Option<Fse>, default: (&[i16], u32), largest_log: u32, symbols: usize) -> Out<()> {
    match mode {
        0 => *previous = Some(Fse::build(default.0, default.1)),
        1 => {
            let symbol = take(bytes, 1)?[0];
            if usize::from(symbol) >= symbols {
                return Err(ZstdError("symbol"));
            }
            *previous = Some(Fse::single(symbol));
        }
        2 => {
            let (read, used) = Fse::read(bytes, largest_log, symbols)?;
            take(bytes, used)?;
            *previous = Some(read);
        }
        _ => {
            previous.as_ref().ok_or(ZstdError("no table to repeat"))?;
        }
    }
    Ok(())
}

fn compressed(mut bytes: &[u8], frame: &mut Frame, out: &mut Vec<u8>, frame_start: usize, limit: usize) -> Out<()> {
    let literals = literals(&mut bytes, frame)?;
    let first = usize::from(take(&mut bytes, 1)?[0]);
    let count = match first {
        0..128 => first,
        128..255 => ((first - 128) << 8) + usize::from(take(&mut bytes, 1)?[0]),
        _ => little(take(&mut bytes, 2)?) as usize + 0x7f00,
    };
    let room = |out: &Vec<u8>, length: usize| if length <= limit - out.len() { Ok(()) } else { Err(ZstdError("more output than expected")) };
    if count == 0 {
        if !bytes.is_empty() {
            return Err(ZstdError("trailing block bytes"));
        }
        room(out, literals.len())?;
        out.extend_from_slice(&literals);
        return Ok(());
    }
    let modes = take(&mut bytes, 1)?[0];
    if modes & 3 != 0 {
        return Err(ZstdError("sequence modes"));
    }
    let [literal_table, offset_table, match_table] = &mut frame.tables;
    table(modes >> 6, &mut bytes, literal_table, (&LITERAL_DEFAULT, 6), 9, LITERAL_BASE.len())?;
    table((modes >> 4) & 3, &mut bytes, offset_table, (&OFFSET_DEFAULT, 5), 8, 32)?;
    table((modes >> 2) & 3, &mut bytes, match_table, (&MATCH_DEFAULT, 6), 9, MATCH_BASE.len())?;
    let (Some(literal_table), Some(offset_table), Some(match_table)) = (literal_table, offset_table, match_table) else { return Err(ZstdError("missing table")) };
    let mut bits = Backward::new(bytes)?;
    let mut literal_state = literal_table.start(&mut bits);
    let mut offset_state = offset_table.start(&mut bits);
    let mut match_state = match_table.start(&mut bits);
    let mut used = 0;
    for index in 0..count {
        let offset_code = u32::from(offset_table.symbol(offset_state));
        let match_code = usize::from(match_table.symbol(match_state));
        let literal_code = usize::from(literal_table.symbol(literal_state));
        let value = (1usize << offset_code) + bits.take(offset_code) as usize;
        let length = (MATCH_BASE[match_code] + bits.take(MATCH_BITS[match_code])) as usize;
        let run = (LITERAL_BASE[literal_code] + bits.take(LITERAL_BITS[literal_code])) as usize;
        if index + 1 < count {
            literal_table.advance(&mut literal_state, &mut bits);
            match_table.advance(&mut match_state, &mut bits);
            offset_table.advance(&mut offset_state, &mut bits);
        }
        if bits.left < 0 {
            return Err(ZstdError("sequences end early"));
        }
        let [first, second, third] = frame.offsets;
        let offset = if value > 3 {
            frame.offsets = [value - 3, first, second];
            value - 3
        } else {
            let choice = value - 1 + usize::from(run == 0);
            let offset = match choice {
                0 => first,
                1 => second,
                2 => third,
                _ => first - 1,
            };
            if choice == 1 {
                frame.offsets = [offset, first, third];
            } else if choice > 1 {
                frame.offsets = [offset, first, second];
            }
            offset
        };
        let taken = literals.get(used..used + run).ok_or(ZstdError("literals run out"))?;
        room(out, run + length)?;
        out.extend_from_slice(taken);
        used += run;
        if offset == 0 || offset > out.len() - frame_start {
            return Err(ZstdError("match offset"));
        }
        let from = out.len() - offset;
        for at in from..from + length {
            out.push(out[at]);
        }
    }
    if bits.left != 0 {
        return Err(ZstdError("sequence stream length"));
    }
    room(out, literals.len() - used)?;
    out.extend_from_slice(&literals[used..]);
    Ok(())
}

/// 🧮️ XXH64 with seed 0, whose low half is the content checksum of a frame.
fn xxh64(bytes: &[u8]) -> u64 {
    const PRIMES: [u64; 5] = [0x9e37_79b1_85eb_ca87, 0xc2b2_ae3d_27d4_eb4f, 0x1656_67b1_9e37_79f9, 0x85eb_ca77_c2b2_ae63, 0x27d4_eb2f_1656_67c5];
    let round = |held: u64, lane: u64| held.wrapping_add(lane.wrapping_mul(PRIMES[1])).rotate_left(31).wrapping_mul(PRIMES[0]);
    let mut stripes = bytes.chunks_exact(32);
    let mut hash = if bytes.len() >= 32 {
        let mut lanes = [PRIMES[0].wrapping_add(PRIMES[1]), PRIMES[1], 0, 0u64.wrapping_sub(PRIMES[0])];
        for stripe in &mut stripes {
            for (lane, part) in lanes.iter_mut().zip(stripe.chunks_exact(8)) {
                *lane = round(*lane, little(part));
            }
        }
        let start = lanes[0].rotate_left(1).wrapping_add(lanes[1].rotate_left(7)).wrapping_add(lanes[2].rotate_left(12)).wrapping_add(lanes[3].rotate_left(18));
        lanes.iter().fold(start, |hash, lane| (hash ^ round(0, *lane)).wrapping_mul(PRIMES[0]).wrapping_add(PRIMES[3]))
    } else {
        PRIMES[4]
    };
    hash = hash.wrapping_add(bytes.len() as u64);
    let mut rest = &bytes[bytes.len() / 32 * 32..];
    while rest.len() >= 8 {
        hash = (hash ^ round(0, little(&rest[..8]))).rotate_left(27).wrapping_mul(PRIMES[0]).wrapping_add(PRIMES[3]);
        rest = &rest[8..];
    }
    if rest.len() >= 4 {
        hash = (hash ^ little(&rest[..4]).wrapping_mul(PRIMES[0])).rotate_left(23).wrapping_mul(PRIMES[1]).wrapping_add(PRIMES[2]);
        rest = &rest[4..];
    }
    for byte in rest {
        hash = (hash ^ u64::from(*byte).wrapping_mul(PRIMES[4])).rotate_left(11).wrapping_mul(PRIMES[0]);
    }
    hash = (hash ^ (hash >> 33)).wrapping_mul(PRIMES[1]);
    hash = (hash ^ (hash >> 29)).wrapping_mul(PRIMES[2]);
    hash ^ (hash >> 32)
}

/// 🗜️ Decompresses all frames of `bytes`, which have to hold exactly `length` bytes.
pub fn decompress(mut bytes: &[u8], length: usize) -> Out<Vec<u8>> {
    let mut out = Vec::new();
    out.try_reserve_exact(length).map_err(|_| ZstdError("out of memory"))?;
    while !bytes.is_empty() {
        let magic = little(take(&mut bytes, 4)?) as u32;
        if magic & 0xffff_fff0 == 0x184d_2a50 {
            let size = little(take(&mut bytes, 4)?) as usize;
            take(&mut bytes, size)?;
            continue;
        }
        if magic != 0xfd2f_b528 {
            return Err(ZstdError("not a Zstandard frame"));
        }
        let descriptor = take(&mut bytes, 1)?[0];
        let single = descriptor & 0x20 != 0;
        if descriptor & 0x08 != 0 {
            return Err(ZstdError("reserved frame bit"));
        }
        if !single {
            take(&mut bytes, 1)?;
        }
        if little(take(&mut bytes, [0, 1, 2, 4][usize::from(descriptor & 3)])?) != 0 {
            return Err(ZstdError("needs a dictionary"));
        }
        let size_bytes = match descriptor >> 6 {
            0 => usize::from(single),
            1 => 2,
            2 => 4,
            _ => 8,
        };
        let declared = (size_bytes > 0).then_some(little(take(&mut bytes, size_bytes)?) + if size_bytes == 2 { 256 } else { 0 });
        let start = out.len();
        let mut frame = Frame { huffman: None, tables: [None, None, None], offsets: [1, 4, 8] };
        loop {
            let header = little(take(&mut bytes, 3)?) as usize;
            let (last, kind, size) = (header & 1 == 1, (header >> 1) & 3, header >> 3);
            if size > LARGEST_BLOCK {
                return Err(ZstdError("block size"));
            }
            match kind {
                0 | 1 => {
                    if size > length - out.len() {
                        return Err(ZstdError("more output than expected"));
                    }
                    if kind == 0 {
                        out.extend_from_slice(take(&mut bytes, size)?);
                    } else {
                        let byte = take(&mut bytes, 1)?[0];
                        out.resize(out.len() + size, byte);
                    }
                }
                2 => compressed(take(&mut bytes, size)?, &mut frame, &mut out, start, length)?,
                _ => return Err(ZstdError("reserved block type")),
            }
            if last {
                break;
            }
        }
        if declared.is_some_and(|declared| declared != (out.len() - start) as u64) {
            return Err(ZstdError("frame content size"));
        }
        if descriptor & 0x04 != 0 && little(take(&mut bytes, 4)?) != xxh64(&out[start..]) & 0xffff_ffff {
            return Err(ZstdError("checksum"));
        }
    }
    if out.len() != length {
        return Err(ZstdError("less output than expected"));
    }
    Ok(out)
}
