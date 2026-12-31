//! 🗜️ The four channel compressions: raw, PackBits, and zlib with and without horizontal prediction.

#[path = "../⚠️errors/🦀️.rs"]
mod errors;
pub use errors::*;
#[path = "🧵️inflater/🦀️.rs"]
mod inflater;
pub use inflater::{PsdRetainedInflater,PsdRetainedInflaterRetirement};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_deflate::{checksum::adler32_update, deflate_controlled, DeflateEncodeControl, DeflateEncodeProgress, InflateOutcome, Inflater};

/// 🗜️ How channel samples are stored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PsdCompression {
    Raw,
    #[default]
    Rle,
    Zip,
    ZipPrediction,
}

impl PsdCompression {
    /// 📇️ Every method, in code order.
    pub const ALL: [Self; 4] = [Self::Raw, Self::Rle, Self::Zip, Self::ZipPrediction];

    /// 🔢️ The file code.
    pub const fn code(self) -> u16 {
        self as u16
    }

    /// 🔎️ The method of a code.
    pub fn from_code(code: u16) -> Result<Self, PsdError> {
        Self::ALL.get(usize::from(code)).copied().ok_or(PsdError::UnsupportedCompression(code))
    }
}

/// 📤️ Appends one PackBits run list that unpacks to exactly `row`.
pub fn pack_bits(row: &[u8], out: &mut Vec<u8>) {
    let mut at = 0;
    while at < row.len() {
        let mut run = 1;
        while at + run < row.len() && run < 128 && row[at + run] == row[at] {
            run += 1;
        }
        if run > 1 {
            out.push((257 - run) as u8);
            out.push(row[at]);
            at += run;
            continue;
        }
        let start = at;
        at += 1;
        while at < row.len() && at - start < 128 && !(at + 2 < row.len() && row[at] == row[at + 1] && row[at] == row[at + 2]) {
            at += 1;
        }
        out.push((at - start - 1) as u8);
        out.extend_from_slice(&row[start..at]);
    }
}

#[derive(Clone, Copy, Default, semio_framework_value::RetireOwned)]
enum PackBitsMode { #[default] Control, Literal(usize), RepeatValue(usize), Repeat(usize, u8) }

/// 🧭️ A cursor within one independently bounded PackBits row.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PackBitsCursor { at: usize, start: usize, mode: PackBitsMode }

impl PackBitsCursor {
    pub fn at_output(start: usize) -> Self { Self { start, ..Self::default() } }
}

/// 🪜️ Consumes at most the admitted control, literal and output bytes of one row.
pub fn unpack_bits_chunk(packed: &[u8], expected: usize, out: &mut Vec<u8>, cursor: &mut PackBitsCursor, budget: usize) -> Result<(usize, bool), PsdError> {
    let mut observed = 0;
    unpack_bits_chunk_observed(packed, expected, out, cursor, budget, &mut observed)
}

/// 🧮️ Preserves the actual work consumed even when a row is malformed.
pub fn unpack_bits_chunk_observed(packed: &[u8], expected: usize, out: &mut Vec<u8>, cursor: &mut PackBitsCursor, budget: usize, observed: &mut usize) -> Result<(usize, bool), PsdError> {
    *observed = 0;
    let fault = PsdError::Malformed("a PackBits row");
    let end = cursor.start.checked_add(expected).ok_or_else(|| fault.clone())?;
    if out.len() < cursor.start || out.len() > end || cursor.at > packed.len() { return Err(fault); }
    let mut work = 0;
    while work < budget {
        match cursor.mode {
            PackBitsMode::Control => {
                if cursor.at == packed.len() { break; }
                let control = packed[cursor.at] as i8;
                cursor.at += 1;
                work += 1; *observed = work;
                if control >= 0 {
                    let count = control as usize + 1;
                    if count > packed.len() - cursor.at || count > end - out.len() { return Err(fault); }
                    cursor.mode = PackBitsMode::Literal(count);
                } else if control != i8::MIN {
                    let count = 1 + usize::from(control.unsigned_abs());
                    if cursor.at == packed.len() || count > end - out.len() { return Err(fault); }
                    cursor.mode = PackBitsMode::RepeatValue(count);
                }
            }
            PackBitsMode::Literal(left) => {
                let count = left.min(budget - work);
                out.extend_from_slice(&packed[cursor.at..cursor.at + count]);
                cursor.at += count;
                work += count; *observed = work;
                cursor.mode = if count == left { PackBitsMode::Control } else { PackBitsMode::Literal(left - count) };
            }
            PackBitsMode::RepeatValue(left) => {
                let value = packed[cursor.at];
                cursor.at += 1;
                work += 1; *observed = work;
                cursor.mode = PackBitsMode::Repeat(left, value);
            }
            PackBitsMode::Repeat(left, value) => {
                let count = left.min(budget - work);
                out.resize(out.len() + count, value);
                work += count; *observed = work;
                cursor.mode = if count == left { PackBitsMode::Control } else { PackBitsMode::Repeat(left - count, value) };
            }
        }
    }
    let done = cursor.at == packed.len() && matches!(cursor.mode, PackBitsMode::Control);
    if done && out.len() != end { return Err(fault); }
    Ok((work, done))
}

/// ➖️ Replaces each sample of a row by its difference to the left neighbour.
pub fn predict(row: &mut [u8], sample: usize) {
    if sample == 2 {
        for at in (1..row.len() / 2).rev() {
            let left = u16::from_be_bytes([row[at * 2 - 2], row[at * 2 - 1]]);
            let value = u16::from_be_bytes([row[at * 2], row[at * 2 + 1]]).wrapping_sub(left);
            row[at * 2..at * 2 + 2].copy_from_slice(&value.to_be_bytes());
        }
    } else {
        for at in (1..row.len()).rev() {
            row[at] = row[at].wrapping_sub(row[at - 1]);
        }
    }
}

/// 🪜️ Reverses at most the admitted sample bytes, retaining carry across split 16-bit samples.
pub fn unpredict_chunk(bytes:&mut [u8],row_bytes:usize,sample:usize,cursor:&mut usize,carry:&mut u8,budget:usize)->usize {
    if row_bytes==0 || !matches!(sample,1|2) || row_bytes%sample!=0 || bytes.len()%row_bytes!=0 || *cursor>=bytes.len() { return 0; }
    let end=cursor.saturating_add(budget).min(bytes.len());
    let start=*cursor;
    while *cursor<end {
        let at=*cursor;
        let position=at%row_bytes;
        if sample==1 {
            if position!=0 { bytes[at]=bytes[at].wrapping_add(bytes[at-1]); }
        } else if position==0 {
            *carry=0;
        } else if position>=2 && position%2==0 {
            let low=at+1;
            let sum=u16::from(bytes[low])+u16::from(bytes[low-2]);
            bytes[low]=sum as u8;
            *carry=(sum>>8) as u8;
        } else if position>=2 {
            let high=at-1;
            bytes[high]=bytes[high].wrapping_add(bytes[high-2]).wrapping_add(*carry);
            *carry=0;
        }
        *cursor+=1;
    }
    end-start
}

/// 🚰️ A zlib stream inflated in caller-sized turns into exactly `expected` bytes.
pub struct ZlibTurns<'a> {
    stored: &'a [u8],
    at: usize,
    pending: Option<u8>,
    inflater: Inflater,
    checksum: u32,
}

impl<'a> ZlibTurns<'a> {
    pub fn new(stored: &'a [u8]) -> Result<Self, PsdError> {
        let fault = PsdError::Malformed("a zlib stream");
        let [method, flags, ..] = *stored else { return Err(fault) };
        if stored.len() < 6 || method & 0x0f != 8 || (u16::from(method) << 8 | u16::from(flags)) % 31 != 0 || flags & 0x20 != 0 {
            return Err(fault);
        }
        Ok(Self { stored, at: 2, pending: None, inflater: Inflater::new(), checksum: 1 })
    }

    /// ▶️ Charges each inflater advance and returns the work spent and terminal state.
    pub fn turn(&mut self, out: &mut Vec<u8>, expected: usize, budget: usize) -> Result<(usize, bool), PsdError> {
        let fault = PsdError::Malformed("a zlib stream");
        let start = out.len();
        let mut work = 0;
        let mut done = false;
        while work < budget {
            if self.pending.is_none() && self.at < self.stored.len() {
                self.pending = Some(self.stored[self.at]);
                self.at += 1;
            }
            work += 1;
            match self.inflater.advance(&mut self.pending, self.at >= self.stored.len()).map_err(|_| fault.clone())? {
                InflateOutcome::NeedInput => {}
                InflateOutcome::Wrote(byte) => {
                    if out.len() >= expected {
                        return Err(fault);
                    }
                    out.try_reserve(1).map_err(|_| PsdError::Limit { what: "memory", requested: expected as u64, limit: out.len() as u64 })?;
                    out.push(byte);
                }
                InflateOutcome::Done => {
                    done = true;
                    break;
                }
            }
        }
        self.checksum = adler32_update(self.checksum, &out[start..]);
        if done && (out.len() != expected || self.checksum.to_be_bytes() != self.stored[self.stored.len() - 4..]) {
            return Err(fault);
        }
        Ok((work, done))
    }
}

struct Watch<'c> {
    keep_going: &'c mut dyn FnMut() -> bool,
    cancelled: bool,
}

impl DeflateEncodeControl for Watch<'_> {
    fn admit(&mut self, _: usize) -> Result<(), ValueError> {
        Ok(())
    }
    fn checkpoint(&mut self, _: DeflateEncodeProgress) -> Result<(), ValueError> {
        if (self.keep_going)() {
            Ok(())
        } else {
            self.cancelled = true;
            Err(ValueError::literal(ValueRefusalKind::Canceled, "cancelled"))
        }
    }
}

/// 🤐️ A zlib stream of `raw`, asking `keep_going` while it works.
pub fn zlib(raw: &[u8], keep_going: &mut dyn FnMut() -> bool) -> Result<Vec<u8>, PsdError> {
    let mut watch = Watch { keep_going, cancelled: false };
    match deflate_controlled(raw, &mut watch) {
        Ok(deflated) => {
            let mut out = vec![0x78, 0x9c];
            out.extend_from_slice(&deflated);
            out.extend_from_slice(&adler32_update(1, raw).to_be_bytes());
            Ok(out)
        }
        Err(_) if watch.cancelled => Err(PsdError::Cancelled),
        Err(_) => Err(PsdError::Limit { what: "compressed channel", requested: raw.len() as u64, limit: u64::from(u32::MAX) }),
    }
}

#[cfg(test)]
mod packbits_observed_tests {
    use super::*;
    #[test]
    fn malformed_control_reports_the_work_already_spent() {
        let mut output = Vec::new(); let mut cursor = PackBitsCursor::default(); let mut work = usize::MAX;
        assert!(unpack_bits_chunk_observed(&[127], 6, &mut output, &mut cursor, 8, &mut work).is_err());
        assert_eq!(work, 1); assert!(output.is_empty());
    }
}

#[cfg(test)]
mod zlib_turn_tests {
    use super::*;

    #[test]
    fn zlib_turns_bound_empty_prefix_and_verify_checksum() {
        for line in include_str!("../🧪️tests/🧫️fixtures/zlib-turns.txt").lines() {
            let f: Vec<_> = line.split('|').collect();
            let parse = |s: &str| s.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()).collect::<Vec<_>>();
            let bytes = parse(f[1]); let expected = parse(f[2]);
            let mut cursor = ZlibTurns::new(&bytes).unwrap(); let mut output = Vec::new(); let mut turns = 0;
            loop {
                let result = cursor.turn(&mut output, expected.len(), 1); turns += 1;
                match result {
                    Ok((work, done)) => { assert_eq!(work, 1, "{}", f[0]); if done { assert_eq!(f[3], "ok"); assert_eq!(output, expected); break } },
                    Err(_) => { assert_eq!(f[3], "checksum"); break },
                }
                assert!(turns < 10000);
            }
            if f[0] == "long" { assert!(turns > 128); }
        }
    }
}
