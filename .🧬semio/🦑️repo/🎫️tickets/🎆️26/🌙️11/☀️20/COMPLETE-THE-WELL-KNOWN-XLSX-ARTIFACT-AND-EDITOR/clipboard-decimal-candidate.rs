//! 🔢️ Exact finite binary64 classification from a bounded decimal prefix.
use std::mem::size_of;

const PREFIX_DIGITS: usize = 770;
const SHORT_DIGITS: usize = 32;
const SHORT_SCRATCH: usize = SHORT_DIGITS + 8;
const LONG_SCRATCH: usize = PREFIX_DIGITS + 8;

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
enum Phase {
    Start,
    Mantissa,
    ExponentStart,
    ExponentSign,
    Exponent,
    Invalid,
}

/// 🔢️ Holds a significant decimal prefix and whether any later digit is nonzero.
#[derive(semio_framework_value::RetireOwned)]
pub struct DecimalF64 {
    digits: [u8; PREFIX_DIGITS],
    used: usize,
    shift: i64,
    exponent: i64,
    phase: Phase,
    separator: u8,
    negative: bool,
    fraction: bool,
    saw_digit: bool,
    negative_exponent: bool,
    tail_nonzero: bool,
}

impl DecimalF64 {
    pub const BIRTH_WORK: u64 = PREFIX_DIGITS as u64 + 16;
    pub const ACCEPT_WORK: u64 = 1;
    pub const ACCEPT_COPY_BYTES: usize = size_of::<usize>() + 2 * size_of::<i64>() + size_of::<Phase>() + 6;

    pub fn new(german: bool) -> Self {
        Self {
            digits: [0; PREFIX_DIGITS], used: 0, shift: 0, exponent: 0,
            phase: Phase::Start, separator: if german { b',' } else { b'.' }, negative: false,
            fraction: false, saw_digit: false, negative_exponent: false, tail_nonzero: false,
        }
    }

    /// 📥️ Consumes one original byte and reports whether the prefix can still be numeric.
    pub fn accept(&mut self, byte: u8) -> bool {
        match self.phase {
            Phase::Start => {
                self.phase = Phase::Mantissa;
                if matches!(byte, b'+' | b'-') {
                    self.negative = byte == b'-';
                    return true;
                }
                self.mantissa(byte)
            }
            Phase::Mantissa => self.mantissa(byte),
            Phase::ExponentStart if matches!(byte, b'+' | b'-') => {
                self.negative_exponent = byte == b'-';
                self.phase = Phase::ExponentSign;
                true
            }
            Phase::ExponentStart | Phase::ExponentSign | Phase::Exponent => self.exponent_digit(byte),
            Phase::Invalid => false,
        }
    }

    fn mantissa(&mut self, byte: u8) -> bool {
        if byte.is_ascii_digit() {
            self.saw_digit = true;
            if self.fraction && self.used == 0 {
                self.shift = self.shift.saturating_sub(1);
            } else if !self.fraction && self.used > 0 {
                self.shift = self.shift.saturating_add(1);
            }
            if self.used != 0 || byte != b'0' {
                if let Some(slot) = self.digits.get_mut(self.used) {
                    *slot = byte;
                    self.used += 1;
                } else {
                    self.tail_nonzero |= byte != b'0';
                }
            }
        } else if byte == self.separator && !self.fraction {
            self.fraction = true;
        } else if matches!(byte, b'e' | b'E') && self.saw_digit {
            self.phase = Phase::ExponentStart;
        } else {
            self.phase = Phase::Invalid;
            return false;
        }
        true
    }

    fn exponent_digit(&mut self, byte: u8) -> bool {
        if !byte.is_ascii_digit() {
            self.phase = Phase::Invalid;
            return false;
        }
        self.exponent = self.exponent.saturating_mul(10).saturating_add(i64::from(byte - b'0'));
        self.phase = Phase::Exponent;
        true
    }

    fn valid(&self) -> bool {
        self.saw_digit && matches!(self.phase, Phase::Mantissa | Phase::Exponent)
    }

    fn scientific_exponent(&self) -> i128 {
        let exponent = i128::from(self.exponent);
        i128::from(self.shift) + if self.negative_exponent { -exponent } else { exponent }
    }

    pub fn finish_copy_demand(&self) -> usize {
        if !self.valid() || self.used == 0 || !(-324..=308).contains(&self.scientific_exponent()) {
            return 0;
        }
        if self.used <= SHORT_DIGITS { SHORT_SCRATCH } else { LONG_SCRATCH }
    }

    pub fn finish_work_demand(&self) -> u64 {
        let scratch = self.finish_copy_demand() as u64;
        if scratch == 0 { 16 } else { scratch + 8 * self.used as u64 + 32 }
    }

    /// 🎯️ Settles the original decimal with native finite parsing and bounded scratch space.
    pub fn finish(&self) -> Option<f64> {
        if !self.valid() { return None; }
        let exponent = self.scientific_exponent();
        if self.used == 0 || exponent < -324 {
            return Some(if self.negative { -0.0 } else { 0.0 });
        }
        if exponent > 308 { return None; }
        if self.used <= SHORT_DIGITS {
            self.parse_with_scratch(&mut [0; SHORT_SCRATCH], exponent as i16)
        } else {
            self.parse_with_scratch(&mut [0; LONG_SCRATCH], exponent as i16)
        }
    }

    /// 📐️ A binary64 rounding midpoint has at most 768 significant decimal digits.
    /// The shorter representative stays on the same side of each midpoint as the
    /// original input by retaining a nonzero digit after the prefix when needed.
    fn parse_with_scratch(&self, out: &mut [u8], exponent: i16) -> Option<f64> {
        let mut length = 0;
        if self.negative {
            out[length] = b'-';
            length += 1;
        }
        out[length] = self.digits[0];
        length += 1;
        if self.used > 1 {
            out[length] = b'.';
            length += 1;
            let suffix = &self.digits[1..self.used];
            out[length..length + suffix.len()].copy_from_slice(suffix);
            length += suffix.len();
        }
        if self.tail_nonzero {
            out[length] = b'1';
            length += 1;
        }
        out[length] = b'e';
        length += 1;
        if exponent < 0 {
            out[length] = b'-';
            length += 1;
        }
        let magnitude = exponent.unsigned_abs();
        let hundreds = magnitude / 100;
        if hundreds != 0 {
            out[length] = b'0' + hundreds as u8;
            length += 1;
        }
        if magnitude >= 10 {
            out[length] = b'0' + (magnitude / 10 % 10) as u8;
            length += 1;
        }
        out[length] = b'0' + (magnitude % 10) as u8;
        length += 1;
        std::str::from_utf8(&out[..length]).ok()?.parse::<f64>().ok().filter(|number| number.is_finite())
    }
}

#[cfg(test)]
#[path = "clipboard-decimal-law.rs"]
mod tests;
