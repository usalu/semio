//! 🧮️ Byte, bit and asymmetric numeral system readers: the binary decoder and the two symbol schemes.

use super::{Budget, DracoRefusal};

const TRUNCATED: DracoRefusal = DracoRefusal::Malformed("the stream ends early");

/// 📖️ A checked little-endian cursor.
pub(super) struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    pub(super) fn remaining(&self) -> usize {
        self.bytes.len() - self.at
    }

    pub(super) fn rest(&self) -> &'a [u8] {
        self.bytes.get(self.at..).unwrap_or_default()
    }

    pub(super) fn take(&mut self, count: usize) -> Result<&'a [u8], DracoRefusal> {
        let end = self.at.checked_add(count).filter(|end| *end <= self.bytes.len()).ok_or(TRUNCATED)?;
        let slice = self.bytes.get(self.at..end).ok_or(TRUNCATED)?;
        self.at = end;
        Ok(slice)
    }

    /// 🔟️ The next `width` bytes (at most 8) as an unsigned number.
    pub(super) fn little(&mut self, width: usize) -> Result<u64, DracoRefusal> {
        Ok(self.take(width.min(8))?.iter().rev().fold(0u64, |value, byte| (value << 8) | u64::from(*byte)))
    }

    pub(super) fn byte(&mut self) -> Result<u8, DracoRefusal> {
        Ok(self.little(1)? as u8)
    }

    pub(super) fn word(&mut self) -> Result<u16, DracoRefusal> {
        Ok(self.little(2)? as u16)
    }

    pub(super) fn signed(&mut self) -> Result<i32, DracoRefusal> {
        Ok(self.little(4)? as u32 as i32)
    }

    pub(super) fn float(&mut self) -> Result<f32, DracoRefusal> {
        Ok(f32::from_bits(self.little(4)? as u32))
    }

    pub(super) fn varint(&mut self) -> Result<u64, DracoRefusal> {
        let mut value = 0u64;
        for shift in (0..64).step_by(7) {
            let byte = self.byte()?;
            value |= u64::from(byte & 127) << shift;
            if byte < 128 {
                return Ok(value);
            }
        }
        Err(DracoRefusal::Malformed("a number is too long"))
    }

    /// 🧾️ A varint that counts something there can be at most `limit` of.
    pub(super) fn count(&mut self, limit: usize) -> Result<usize, DracoRefusal> {
        usize::try_from(self.varint()?).ok().filter(|value| *value <= limit).ok_or(DracoRefusal::Malformed("a count is out of range"))
    }
}

/// 🧩️ Bits, least significant first.
pub(super) struct Bits<'a> {
    bytes: &'a [u8],
    bit: usize,
}

impl<'a> Bits<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, bit: 0 }
    }

    pub(super) fn read(&mut self, count: u32) -> Result<u32, DracoRefusal> {
        let mut value = 0u32;
        for at in 0..count.min(32) {
            let byte = self.bytes.get(self.bit >> 3).ok_or(TRUNCATED)?;
            value |= u32::from((byte >> (self.bit & 7)) & 1) << at;
            self.bit += 1;
        }
        Ok(value)
    }

    pub(super) fn used(&self) -> usize {
        self.bit.div_ceil(8)
    }
}

/// 🌀️ The state of one ANS stream, which is read from its end.
struct Ans<'a> {
    data: &'a [u8],
    offset: usize,
    state: u64,
}

impl<'a> Ans<'a> {
    fn new(data: &'a [u8], base: u64, wide: bool) -> Result<Self, DracoRefusal> {
        let bad = DracoRefusal::Malformed("an entropy stream starts wrongly");
        let last = *data.last().ok_or(bad)?;
        let size = usize::from(last >> 6) + 1;
        if size == 4 && !wide {
            return Err(bad);
        }
        let offset = data.len().checked_sub(size).ok_or(bad)?;
        let packed = data.get(offset..).ok_or(bad)?.iter().rev().fold(0u64, |value, byte| (value << 8) | u64::from(*byte));
        let state = (packed & ((1u64 << (8 * size - 2)) - 1)) + base;
        if state >= base * 256 {
            return Err(bad);
        }
        Ok(Self { data, offset, state })
    }

    fn refill(&mut self, base: u64) {
        while self.state < base && self.offset > 0 {
            self.offset -= 1;
            self.state = self.state * 256 + u64::from(self.data.get(self.offset).copied().unwrap_or(0));
        }
    }
}

/// 🪙️ The adaptive-probability binary decoder (rABS) with one probability for the whole stream.
pub(super) struct BitDecoder<'a> {
    ans: Ans<'a>,
    zero: u8,
}

impl<'a> BitDecoder<'a> {
    pub(super) fn start(reader: &mut Reader<'a>) -> Result<Self, DracoRefusal> {
        let zero = reader.byte()?;
        let size = reader.count(reader.remaining())?;
        Ok(Self { ans: Ans::new(reader.take(size)?, 4096, false)?, zero })
    }

    pub(super) fn next(&mut self) -> bool {
        let probability = 256 - u64::from(self.zero);
        if self.ans.state < 4096 && self.ans.offset > 0 {
            self.ans.offset -= 1;
            self.ans.state = self.ans.state * 256 + u64::from(self.ans.data.get(self.ans.offset).copied().unwrap_or(0));
        }
        let state = self.ans.state;
        let (quotient, rest) = (state >> 8, state & 255);
        let scaled = quotient * probability;
        let one = rest < probability;
        self.ans.state = if one { scaled + rest } else { state.saturating_sub(scaled + probability) };
        one
    }
}

/// 🎰️ A rANS symbol decoder over a stored probability table.
struct SymbolDecoder<'a> {
    ans: Ans<'a>,
    precision: u64,
    probability: Vec<u32>,
    cumulative: Vec<u32>,
    lookup: Vec<u32>,
}

impl<'a> SymbolDecoder<'a> {
    /// 🧮️ The bytes its tables hold, to release when it is dropped.
    fn bytes(&self) -> usize {
        8 * self.probability.len() + 4 * self.lookup.len()
    }

    fn start(reader: &mut Reader<'a>, bit_length: u32, budget: &mut Budget) -> Result<Self, DracoRefusal> {
        let bad = DracoRefusal::Malformed("a probability table is inconsistent");
        let precision = 1u32 << ((3 * bit_length.min(32)) / 2).clamp(12, 20);
        let count = reader.count(reader.remaining().saturating_mul(64))?;
        budget.charge(count, 8)?;
        let mut probability = vec![0u32; count];
        let mut symbol = 0;
        while symbol < count {
            let data = reader.byte()?;
            let token = data & 3;
            if token == 3 {
                symbol += usize::from(data >> 2);
                if symbol >= count {
                    return Err(bad);
                }
            } else {
                let mut value = u32::from(data >> 2);
                for extra in 0..u32::from(token) {
                    value |= u32::from(reader.byte()?) << (8 * (extra + 1) - 2);
                }
                *probability.get_mut(symbol).ok_or(bad)? = value;
            }
            symbol += 1;
        }
        budget.charge(precision as usize, 4)?;
        let mut lookup = Vec::with_capacity(precision as usize);
        let mut cumulative = Vec::with_capacity(count);
        for (symbol, value) in probability.iter().enumerate() {
            cumulative.push(lookup.len() as u32);
            let end = lookup.len() + *value as usize;
            if end > precision as usize {
                return Err(bad);
            }
            lookup.resize(end, symbol as u32);
        }
        if count == 0 || lookup.len() != precision as usize {
            return Err(bad);
        }
        let size = reader.count(reader.remaining())?;
        let ans = Ans::new(reader.take(size)?, u64::from(precision) * 4, true)?;
        Ok(Self { ans, precision: u64::from(precision), probability, cumulative, lookup })
    }

    fn next(&mut self) -> Result<u32, DracoRefusal> {
        self.ans.refill(self.precision * 4);
        let (quotient, rest) = (self.ans.state / self.precision, self.ans.state % self.precision);
        let symbol = *self.lookup.get(rest as usize).ok_or(TRUNCATED)?;
        let probability = *self.probability.get(symbol as usize).ok_or(TRUNCATED)?;
        let cumulative = *self.cumulative.get(symbol as usize).ok_or(TRUNCATED)?;
        self.ans.state = quotient * u64::from(probability) + rest.saturating_sub(u64::from(cumulative));
        Ok(symbol)
    }
}

/// 🔣️ `count` symbols of the tagged or the raw scheme; tagged values share one bit length per `components`. The `4 * count`
/// bytes of the result stay charged.
pub(super) fn symbols(reader: &mut Reader<'_>, count: usize, components: usize, budget: &mut Budget) -> Result<Vec<u32>, DracoRefusal> {
    budget.charge(count, 4)?;
    let mut out = Vec::with_capacity(count);
    if count == 0 {
        return Ok(out);
    }
    match reader.byte()? {
        0 => {
            let mut tags = SymbolDecoder::start(reader, 5, budget)?;
            let mut bits = Bits::new(reader.rest());
            while out.len() < count {
                let length = tags.next()?;
                if length > 32 {
                    return Err(DracoRefusal::Malformed("a value is wider than 32 bits"));
                }
                for _ in 0..components.max(1).min(count - out.len()) {
                    out.push(bits.read(length)?);
                }
            }
            reader.take(bits.used())?;
            budget.release(tags.bytes());
        }
        1 => {
            let bit_length = u32::from(reader.byte()?);
            if !(1..=18).contains(&bit_length) {
                return Err(DracoRefusal::Malformed("a symbol bit length is out of range"));
            }
            let mut decoder = SymbolDecoder::start(reader, bit_length, budget)?;
            for _ in 0..count {
                out.push(decoder.next()?);
            }
            budget.release(decoder.bytes());
        }
        _ => return Err(DracoRefusal::Unsupported("symbol scheme")),
    }
    Ok(out)
}
