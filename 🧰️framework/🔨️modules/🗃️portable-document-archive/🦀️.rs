//! 🗃️ Portable document file carrier; schema in `🧬️schema/🔣️.json`.
use std::collections::HashSet;

pub const MAXIMUM_BYTES: usize = 256 * 1024 * 1024;
pub const MAXIMUM_FILE_BYTES: usize = 128 * 1024 * 1024;
pub const MAXIMUM_ARCHIVE_BYTES: usize = 80 * 1024 * 1024;
pub const MAXIMUM_FILES: usize = 1024;

#[derive(Debug, PartialEq, Eq)]
pub struct File<'a> { pub reference: &'a str, pub bytes: &'a [u8] }
#[derive(Debug, PartialEq, Eq)]
pub struct Archive<'a> { pub archive: &'a [u8], pub files: Vec<File<'a>> }

fn reference<'a>(value: &'a str, size: usize, roots: &mut HashSet<&'a str>) -> Result<(), ()> {
    let body = value.strip_prefix("semio-blob:").ok_or(())?;
    let (root, length) = body.split_once(':').ok_or(())?;
    if root.len() != 64 || !root.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) || !length.ends_with('b') { return Err(()); }
    let digits = &length[..length.len()-1];
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|c| c.is_ascii_digit()) || digits.parse::<usize>().ok() != Some(size) || size == 0 || size > MAXIMUM_FILE_BYTES || !roots.insert(root) { return Err(()); }
    Ok(())
}
fn field<'a>(bytes: &'a [u8], at: &mut usize, length: usize) -> Result<&'a [u8], ()> {
    let end = at.checked_add(length).ok_or(())?;
    let value = bytes.get(*at..end).ok_or(())?; *at = end; Ok(value)
}
fn number(bytes: &[u8], at: &mut usize) -> Result<usize, ()> { Ok(u32::from_le_bytes(field(bytes, at, 4)?.try_into().map_err(|_| ())?) as usize) }

/// 📖️ Reads one exact carrier, retaining borrowed views of every payload.
pub fn decode(bytes: &[u8]) -> Result<Archive<'_>, ()> {
    if bytes.len() > MAXIMUM_BYTES || !bytes.starts_with(b"SEMIOARC\x01") { return Err(()); }
    let mut at = 9; let length = number(bytes, &mut at)?;
    if length == 0 || length > MAXIMUM_ARCHIVE_BYTES { return Err(()); }
    let archive = field(bytes, &mut at, length)?; let count = number(bytes, &mut at)?;
    if count > MAXIMUM_FILES { return Err(()); }
    let mut files = Vec::with_capacity(count); let mut roots = HashSet::new();
    for _ in 0..count {
        let length = number(bytes, &mut at)?; if length > 128 { return Err(()); }
        let name = std::str::from_utf8(field(bytes, &mut at, length)?).map_err(|_| ())?;
        let length = number(bytes, &mut at)?; reference(name, length, &mut roots)?;
        files.push(File { reference: name, bytes: field(bytes, &mut at, length)? });
    }
    if at != bytes.len() { return Err(()); }
    Ok(Archive { archive, files })
}

/// ✍️ Encodes the schema in canonical field order.
pub fn encode(value: &Archive<'_>) -> Result<Vec<u8>, ()> {
    if value.archive.is_empty() || value.archive.len() > MAXIMUM_ARCHIVE_BYTES || value.files.len() > MAXIMUM_FILES { return Err(()); }
    let mut length = 17 + value.archive.len(); let mut roots = HashSet::new();
    for file in &value.files { reference(file.reference, file.bytes.len(), &mut roots)?; length = length.checked_add(8 + file.reference.len() + file.bytes.len()).ok_or(())?; }
    if length > MAXIMUM_BYTES { return Err(()); }
    let mut out = Vec::with_capacity(length); out.extend_from_slice(b"SEMIOARC\x01");
    let put = |out: &mut Vec<u8>, bytes: &[u8]| { out.extend_from_slice(&(bytes.len() as u32).to_le_bytes()); out.extend_from_slice(bytes); };
    put(&mut out, value.archive); out.extend_from_slice(&(value.files.len() as u32).to_le_bytes());
    for file in &value.files { put(&mut out, file.reference.as_bytes()); put(&mut out, file.bytes); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_fixture() {
        let fixture = include_str!("🧪️tests/📦️fixture.json");
        let hex = fixture.split("\"hex\": \"" ).nth(1).unwrap().split('"').next().unwrap();
        let bytes: Vec<u8> = hex.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let archive = decode(&bytes).unwrap();
        assert_eq!(archive.archive, &[1,0,0,0]); assert_eq!(archive.files[0].bytes, &[0,127,255]);
        assert_eq!(encode(&archive).unwrap(), bytes);
        let bom_hex = fixture.split("\"bomHex\": \"").nth(1).unwrap().split('"').next().unwrap();
        let bom: Vec<u8> = bom_hex.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()).collect();
        assert!(decode(&bom).is_err());
        assert!(decode(&bytes[..bytes.len()-1]).is_err());
        let mut trailing = bytes.clone(); trailing.push(0); assert!(decode(&trailing).is_err());
    }
}
