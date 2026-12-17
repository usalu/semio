//! 🧾️ Decodes bounded Windows standard and named-stream allocation records.

use std::io;

pub(super) fn bytes(words: &[u64]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(words.as_ptr().cast(), std::mem::size_of_val(words)) }
}

fn invalid() -> io::Error { io::ErrorKind::InvalidData.into() }

fn u32_at(row: &[u8], at: usize) -> io::Result<u32> {
    Ok(u32::from_le_bytes(row.get(at..at + 4).ok_or_else(invalid)?.try_into().unwrap()))
}

fn amount(row: &[u8], at: usize) -> io::Result<u64> {
    let signed = i64::from_le_bytes(row.get(at..at + 8).ok_or_else(invalid)?.try_into().unwrap());
    signed.try_into().map_err(|_| invalid())
}

pub(super) struct Standard {
    pub allocation: u64,
    pub size: u64,
    pub links: u64,
    pub directory: bool,
}

pub(super) fn standard(row: &[u8]) -> io::Result<Standard> {
    let links = u32_at(row, 16)?;
    let [pending, directory] = row.get(20..22).ok_or_else(invalid)? else { return Err(invalid()); };
    if *pending != 0 || *directory > 1 || links == 0 { return Err(invalid()); }
    Ok(Standard { allocation: amount(row, 0)?, size: amount(row, 8)?, links: links.into(), directory: *directory == 1 })
}

pub(super) fn stream_bytes(mut row: &[u8]) -> io::Result<u64> {
    let mut total = 0u64;
    loop {
        let next = u32_at(row, 0)? as usize;
        let name = u32_at(row, 4)? as usize;
        let end = 24usize.checked_add(name).ok_or_else(invalid)?;
        amount(row, 8)?;
        if name % 2 != 0 || end > row.len() { return Err(invalid()); }
        total = total.checked_add(amount(row, 16)?).ok_or_else(invalid)?;
        if next == 0 { return Ok(total); }
        if next % 8 != 0 || next < end || next >= row.len() { return Err(invalid()); }
        row = &row[next..];
    }
}

#[cfg(test)]
#[path = "🧪️tests/windows_records.rs"]
mod tests;
