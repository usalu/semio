//! 📦️ Reads a bounded single root file directly from an admitted ZIP descriptor.

use super::{PackageSource, PACKAGE_TAIL_BYTES, u16_at, u32_at};
use semio_framework_deflate::{InflateRunBudget, zip_archive::{ZipEntryDecoder, crc32}};
use std::ops::Range;

const PAGE_BYTES: usize = 65_536;
const FILE_HEADER: u32 = 0x0403_4b50;
const DIRECTORY_HEADER: u32 = 0x0201_4b50;
const END_HEADER: u32 = 0x0605_4b50;
const STREAM_HEADER: u32 = 0x0807_4b50;
const UTF8: u16 = 1 << 11;
const DESCRIPTOR: u16 = 1 << 3;
const CP437_HIGH: &str = concat!(
    "ÇüéâäàåçêëèïîìÄÅ", "ÉæÆôöòûùÿÖÜ¢£¥₧ƒ", "áíóúñÑªº¿⌐¬½¼¡«»", "░▒▓│┤╡╢╖╕╣║╗╝╜╛┐",
    "└┴┬├─┼╞╟╚╔╩╦╠═╬╧", "╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀", "αßΓπΣσµτΦΘΩδ∞φε∩", "≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{00a0}",
);

/// 🚫️ Refusal to read the single file named by a ZIP transport.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SingleFileZipRefusal { Cancelled, Envelope, Member, Limit, Payload }

/// 🪪️ A verified root filename and its complete uncompressed bytes.
#[derive(Debug)]
pub struct SingleFileZip { pub name: String, pub bytes: Vec<u8> }

struct Member { name: String, data: Range<usize>, method: u16, size: usize, crc: u32 }

fn read(source: &dyn PackageSource, start: u64, count: usize) -> Result<Vec<u8>, SingleFileZipRefusal> {
    if source.cancelled() { return Err(SingleFileZipRefusal::Cancelled); }
    let end = start.checked_add(count as u64).filter(|end| *end <= source.size()).ok_or(SingleFileZipRefusal::Envelope)?;
    let bytes = source.read(start, end).filter(|bytes| bytes.len() == count);
    if source.cancelled() { return Err(SingleFileZipRefusal::Cancelled); }
    bytes.ok_or(SingleFileZipRefusal::Envelope)
}

fn root_name(name: &str, suffix: &str) -> bool {
    !name.starts_with('\u{feff}') && name.encode_utf16().count() <= 255 && !suffix.is_empty()
        && name.get(name.len().saturating_sub(suffix.len())..).is_some_and(|tail| tail.eq_ignore_ascii_case(suffix))
        && !name.chars().any(|c| matches!(c, '\\' | '/' | '<' | '>' | ':' | '"' | '|' | '?' | '*' | '\0'..='\u{1f}'))
}

fn decode_name(bytes: &[u8], utf8: bool, suffix: &str) -> Result<String, SingleFileZipRefusal> {
    let name = if utf8 {
        std::str::from_utf8(bytes).map_err(|_| SingleFileZipRefusal::Member)?.to_owned()
    } else {
        bytes.iter().map(|byte| match byte {
            0..=127 => char::from(*byte),
            _ => CP437_HIGH.chars().nth(usize::from(*byte) - 128).expect("CP437 character"),
        }).collect()
    };
    root_name(&name, suffix).then_some(name).ok_or(SingleFileZipRefusal::Member)
}

fn unicode_name(mut extra: &[u8], raw_name: &[u8], utf8: bool, suffix: &str) -> Result<Option<String>, SingleFileZipRefusal> {
    let mut seen = false;
    let mut name = None;
    while !extra.is_empty() {
        if extra.len() < 4 { return Err(SingleFileZipRefusal::Envelope); }
        let kind = u16_at(extra, 0);
        let extent = 4 + usize::from(u16_at(extra, 2));
        if kind == 1 || extent > extra.len() { return Err(SingleFileZipRefusal::Envelope); }
        if kind == 0x7075 && !utf8 {
            if seen || extent < 9 { return Err(SingleFileZipRefusal::Member); }
            seen = true;
            if extent > 9 && extra[4] == 1 && u32_at(extra, 5) == crc32(raw_name) {
                name = Some(decode_name(&extra[9..extent], true, suffix)?);
            }
        }
        extra = &extra[extent..];
    }
    Ok(name)
}

fn single_directory(source: &dyn PackageSource) -> Result<(u64, Vec<u8>), SingleFileZipRefusal> {
    let start = source.size().saturating_sub(PACKAGE_TAIL_BYTES);
    let tail = read(source, start, (source.size() - start) as usize)?;
    if tail.len() < 22 { return Err(SingleFileZipRefusal::Envelope); }
    let mut ends = (0..=tail.len() - 22).filter(|at| {
        u32_at(&tail, *at) == END_HEADER && at + 22 + usize::from(u16_at(&tail, at + 20)) == tail.len()
    });
    let end = ends.next().ok_or(SingleFileZipRefusal::Envelope)?;
    if ends.next().is_some() || u16_at(&tail, end + 4) != 0 || u16_at(&tail, end + 6) != 0
        || u16_at(&tail, end + 8) != 1 || u16_at(&tail, end + 10) != 1 {
        return Err(SingleFileZipRefusal::Envelope);
    }
    let directory = u64::from(u32_at(&tail, end + 16));
    let bytes = u32_at(&tail, end + 12) as usize;
    if directory < 30 || !(46..=46 + 3 * usize::from(u16::MAX)).contains(&bytes)
        || directory + bytes as u64 != start + end as u64 {
        return Err(SingleFileZipRefusal::Envelope);
    }
    Ok((directory, read(source, directory, bytes)?))
}

fn member(source: &dyn PackageSource, suffix: &str, limit: usize) -> Result<Member, SingleFileZipRefusal> {
    let (directory, central) = single_directory(source)?;
    if u32_at(&central, 0) != DIRECTORY_HEADER || u16_at(&central, 34) != 0 || u32_at(&central, 42) != 0 {
        return Err(SingleFileZipRefusal::Envelope);
    }
    let attributes = u32_at(&central, 38);
    if attributes & 0x10 != 0 || (u16_at(&central, 4) >> 8 == 3 && !matches!((attributes >> 16) & 0xf000, 0 | 0x8000)) {
        return Err(SingleFileZipRefusal::Member);
    }
    let version = u16_at(&central, 6);
    let flags = u16_at(&central, 8);
    let method = u16_at(&central, 10);
    let crc = u32_at(&central, 16);
    let compressed = u32_at(&central, 20);
    let raw = u32_at(&central, 24);
    let name = usize::from(u16_at(&central, 28));
    let extra = usize::from(u16_at(&central, 30));
    let comment = usize::from(u16_at(&central, 32));
    if version > 20 || flags & !(UTF8 | 0x000e) != 0 || !matches!(method, 0 | 8)
        || (method == 0 && (compressed != raw || flags & 6 != 0))
        || name == 0 || 46 + name + extra + comment != central.len() {
        return Err(SingleFileZipRefusal::Envelope);
    }
    let size = raw as usize;
    if raw == 0 || compressed == 0 { return Err(SingleFileZipRefusal::Member); }
    if size > limit || compressed as usize > limit.saturating_mul(2) {
        return Err(SingleFileZipRefusal::Limit);
    }
    let raw_name = &central[46..46 + name];
    let utf8 = flags & UTF8 != 0;
    let fallback = decode_name(raw_name, utf8, suffix)?;
    let central_name = unicode_name(&central[46 + name..46 + name + extra], raw_name, utf8, suffix)?;

    let local = read(source, 0, 30)?;
    let local_extra = usize::from(u16_at(&local, 28));
    if u32_at(&local, 0) != FILE_HEADER || u16_at(&local, 4) != version || u16_at(&local, 6) != flags
        || u16_at(&local, 8) != method || usize::from(u16_at(&local, 26)) != name {
        return Err(SingleFileZipRefusal::Envelope);
    }
    let start = 30 + name + local_extra;
    let end = start.checked_add(compressed as usize).filter(|end| *end as u64 <= directory).ok_or(SingleFileZipRefusal::Envelope)?;
    let local_fields = read(source, 30, name + local_extra)?;
    if &local_fields[..name] != raw_name { return Err(SingleFileZipRefusal::Member); }
    let local_name = unicode_name(&local_fields[name..], raw_name, utf8, suffix)?;
    if local_name.as_ref().zip(central_name.as_ref()).is_some_and(|(local, central)| local != central) {
        return Err(SingleFileZipRefusal::Member);
    }
    let expected = [crc, compressed, raw];
    let streamed = flags & DESCRIPTOR != 0;
    for (index, expected) in expected.iter().enumerate() {
        let local = u32_at(&local, 14 + index * 4);
        if local != *expected && (!streamed || local != 0) { return Err(SingleFileZipRefusal::Envelope); }
    }
    let remainder = directory - end as u64;
    if streamed {
        if !matches!(remainder, 12 | 16) { return Err(SingleFileZipRefusal::Envelope); }
        let descriptor = read(source, end as u64, remainder as usize)?;
        let base = if remainder == 16 {
            if u32_at(&descriptor, 0) != STREAM_HEADER { return Err(SingleFileZipRefusal::Envelope); }
            4
        } else { 0 };
        if expected.iter().enumerate().any(|(index, expected)| u32_at(&descriptor, base + index * 4) != *expected) {
            return Err(SingleFileZipRefusal::Envelope);
        }
    } else if remainder != 0 { return Err(SingleFileZipRefusal::Envelope); }
    Ok(Member { name: central_name.or(local_name).unwrap_or(fallback), data: start..end, method, size, crc })
}

/// 📥️ Validates a single regular root member and verifies its data before returning any bytes.
pub fn read_single_file_zip(
    source: &dyn PackageSource, suffix: &str, maximum_bytes: usize, mut progress: impl FnMut(usize, usize),
) -> Result<SingleFileZip, SingleFileZipRefusal> {
    let member = member(source, suffix, maximum_bytes)?;
    let mut decoder = ZipEntryDecoder::from_index(member.data.clone(), member.method, member.size, member.crc, maximum_bytes)
        .map_err(|_| SingleFileZipRefusal::Payload)?;
    if let Some(bytes) = decoder.next_allocation_bytes() {
        decoder.reserve_history(bytes).map_err(|_| SingleFileZipRefusal::Limit)?;
    }
    let mut output = Vec::new();
    output.try_reserve_exact(member.size).map_err(|_| SingleFileZipRefusal::Limit)?;
    let mut page = [0; PAGE_BYTES];
    let mut input = Vec::new();
    let mut input_start = member.data.start;
    let mut input_end = input_start;
    progress(0, member.size);
    loop {
        if source.cancelled() { return Err(SingleFileZipRefusal::Cancelled); }
        let offset = member.data.start + decoder.compressed_read();
        if offset == input_end && input_end < member.data.end {
            input_start = offset;
            input = read(source, offset as u64, (member.data.end - offset).min(PAGE_BYTES))?;
            input_end = input_start + input.len();
        }
        let output_extent = (member.size - output.len()).min(PAGE_BYTES);
        let budget = InflateRunBudget { actions: PAGE_BYTES, copy_bytes: 8 * PAGE_BYTES, copy_overhead: 0, work: (8 * PAGE_BYTES) as u64, read_work: 1 };
        let (step, outcome) = decoder.advance(&input[offset - input_start..], input_end == member.data.end,
            &mut page[..output_extent], budget, &mut || !source.cancelled());
        if source.cancelled() { return Err(SingleFileZipRefusal::Cancelled); }
        outcome.map_err(|_| SingleFileZipRefusal::Payload)?;
        output.extend_from_slice(&page[..step.written]);
        if step.written != 0 { progress(output.len(), member.size); }
        if step.done { break; }
        if step.actions == 0 { return Err(SingleFileZipRefusal::Payload); }
    }
    if source.cancelled() { return Err(SingleFileZipRefusal::Cancelled); }
    Ok(SingleFileZip { name: member.name, bytes: output })
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Bytes(Vec<u8>);
    impl PackageSource for Bytes {
        fn size(&self) -> u64 { self.0.len() as u64 }
        fn read(&self, start: u64, end: u64) -> Option<Vec<u8>> { self.0.get(start as usize..end as usize).map(|bytes| bytes.to_vec()) }
        fn cancelled(&self) -> bool { false }
    }

    #[test]
    fn opened_single_file_matches_portable_zip_vectors() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
        let limit = fixture["maximumBytes"].as_u64().unwrap() as usize;
        for case in fixture["cases"].as_array().unwrap() {
            let hex = case["hex"].as_str().unwrap();
            let bytes = (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect();
            let mut observed = Vec::new();
            let result = read_single_file_zip(&Bytes(bytes), ".ifc", limit, |written, size| observed.push((written, size)));
            if case["id"] == "empty-member" { assert!(matches!(&result, Err(SingleFileZipRefusal::Member))); }
            if case["id"] == "oversized-model" { assert!(matches!(&result, Err(SingleFileZipRefusal::Limit))); }
            let Some(name) = case["name"].as_str() else { assert!(result.is_err(), "{}", case["id"]); continue; };
            let result = result.unwrap();
            assert_eq!(result.name, name);
            assert_eq!(result.bytes, fixture["source"].as_str().unwrap().as_bytes());
            assert_eq!(observed.last().copied(), Some((result.bytes.len(), result.bytes.len())));
        }
    }
    #[test]
    fn cancelled_zip_never_delivers_a_provisional_member() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
        let hex = fixture["cases"][0]["hex"].as_str().unwrap();
        let bytes = (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect();
        struct Controlled { bytes: Bytes, stopped: std::cell::Cell<bool> }
        impl PackageSource for Controlled {
            fn size(&self) -> u64 { self.bytes.size() }
            fn read(&self, start: u64, end: u64) -> Option<Vec<u8>> { self.bytes.read(start, end) }
            fn cancelled(&self) -> bool { self.stopped.get() }
        }
        let source = Controlled { bytes: Bytes(bytes), stopped: std::cell::Cell::new(false) };
        let result = read_single_file_zip(&source, ".ifc", 1_048_576, |written, _| {
            if written != 0 { source.stopped.set(true); }
        });
        assert!(matches!(result, Err(SingleFileZipRefusal::Cancelled)));
    }

}
