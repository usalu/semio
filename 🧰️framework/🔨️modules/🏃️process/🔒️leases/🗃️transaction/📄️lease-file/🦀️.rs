//! 📄️ The pure-Rust subset of the SQLite file format that lease databases use: a bounded table-leaf reader and the writer of the initial two-page lease image.

use crate::byte_range_lock::RangeLock;
use crate::LeaseTransactionError::{self as Refusal, Invalid, Unavailable};
use std::sync::LazyLock;

struct Format { magic: Vec<u8>, header: usize, page: usize, schema_format: u32, encoding: u32, version: u32, inline: usize, table: String, root: u8 }

static FORMAT: LazyLock<Format> = LazyLock::new(|| {
    let schema: serde_json::Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("SQLite lease file schema");
    let field = |name: &str| schema["properties"][name]["const"].as_u64().expect("SQLite lease file constant");
    let mut magic = schema["properties"]["magic"]["const"].as_str().expect("SQLite magic").as_bytes().to_vec();
    magic.push(0);
    Format { magic, header: field("headerBytes") as usize, page: field("pageSize") as usize, schema_format: field("schemaFormat") as u32, encoding: field("textEncoding") as u32,
        version: field("sqliteVersionNumber") as u32, inline: field("maximumInlinePayload") as usize, table: schema["properties"]["leaseTable"]["const"].as_str().expect("lease table").into(), root: field("rootPage") as u8 }
});

/// 🧾️ A decoded SQLite column value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Value { Null, Int(i64), Text(Vec<u8>), Blob(Vec<u8>) }

impl Value {
    pub(crate) fn text(&self) -> Option<&str> {
        match self { Self::Text(bytes) => std::str::from_utf8(bytes).ok(), _ => None }
    }
}

/// 🏷️ The facts of the 100-byte database header that lease admission checks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Header { pub page_size: usize, pub pages: u64, pub application: u32, pub rollback: bool, usable: usize }

/// 📚️ One `sqlite_schema` row.
pub(crate) struct Object { pub kind: String, pub name: String, pub root: u32, pub sql: String }

fn slice(bytes: &[u8], from: usize, length: usize) -> Result<&[u8], Refusal> {
    bytes.get(from..from.checked_add(length).ok_or(Invalid)?).ok_or(Invalid)
}

fn be(bytes: &[u8], from: usize, width: usize) -> Result<u64, Refusal> {
    Ok(slice(bytes, from, width)?.iter().fold(0, |sum, byte| sum << 8 | u64::from(*byte)))
}

fn varint(bytes: &[u8], from: usize) -> Result<(u64, usize), Refusal> {
    let mut value = 0u64;
    for index in 0..9 {
        let byte = *bytes.get(from + index).ok_or(Invalid)?;
        if index == 8 { return Ok((value << 8 | u64::from(byte), 9)); }
        value = value << 7 | u64::from(byte & 0x7f);
        if byte & 0x80 == 0 { return Ok((value, index + 1)); }
    }
    Err(Invalid)
}

/// 🔎️ Reads and validates the database header of a locked lease file.
pub(crate) fn header(lock: &RangeLock) -> Result<Header, Refusal> {
    let length = lock.len().map_err(|_| Unavailable)?;
    if length == 0 { return Err(Unavailable); }
    if length < FORMAT.header as u64 { return Err(Invalid); }
    let mut bytes = vec![0u8; FORMAT.header];
    lock.read_exact_at(&mut bytes, 0).map_err(|_| Unavailable)?;
    let raw = be(&bytes, 16, 2)? as usize;
    let page_size = if raw == 1 { 65536 } else { raw };
    let usable = page_size.checked_sub(usize::from(bytes[20])).ok_or(Invalid)?;
    if bytes[..FORMAT.magic.len()] != FORMAT.magic[..] || !(512..=65536).contains(&page_size) || !page_size.is_power_of_two() || usable < 480 ||
        be(&bytes, 56, 4)? != u64::from(FORMAT.encoding) || length % page_size as u64 != 0 {
        return Err(Invalid);
    }
    Ok(Header { page_size, pages: length / page_size as u64, application: be(&bytes, 68, 4)? as u32, rollback: bytes[18..20] == [1, 1], usable })
}

fn page(lock: &RangeLock, header: &Header, number: u64) -> Result<Vec<u8>, Refusal> {
    if number == 0 || number > header.pages { return Err(Invalid); }
    let mut bytes = vec![0u8; header.page_size];
    lock.read_exact_at(&mut bytes, (number - 1) * header.page_size as u64).map_err(|_| Unavailable)?;
    Ok(bytes)
}

fn serial(kind: u64, body: &[u8], at: &mut usize) -> Result<Value, Refusal> {
    let width = match kind { 0 | 8 | 9 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 6, 6 | 7 => 8, 10 | 11 => return Err(Invalid), other => ((other - 12) / 2) as usize };
    let raw = slice(body, *at, width)?;
    *at += width;
    Ok(match kind {
        0 => Value::Null,
        8 => Value::Int(0),
        9 => Value::Int(1),
        1..=6 => Value::Int(raw.iter().fold(if raw[0] & 0x80 != 0 { -1i64 } else { 0 }, |sum, byte| sum << 8 | i64::from(*byte))),
        7 => return Err(Invalid),
        other if other % 2 == 0 => Value::Blob(raw.to_vec()),
        _ => Value::Text(raw.to_vec()),
    })
}

fn record(payload: &[u8]) -> Result<Vec<Value>, Refusal> {
    let (size, used) = varint(payload, 0)?;
    let size = size as usize;
    let mut at = used;
    let mut kinds = Vec::new();
    while at < size {
        let (kind, width) = varint(payload.get(..size).ok_or(Invalid)?, at)?;
        kinds.push(kind);
        at += width;
    }
    let mut body = size;
    kinds.into_iter().map(|kind| serial(kind, payload, &mut body)).collect()
}

fn payload(lock: &RangeLock, header: &Header, page: &[u8], cell: usize) -> Result<(i64, Vec<u8>), Refusal> {
    let (total, first) = varint(page, cell)?;
    let (rowid, second) = varint(page, cell + first)?;
    let start = cell + first + second;
    let total = usize::try_from(total).map_err(|_| Invalid)?;
    let usable = header.usable;
    let spill = usable - 35;
    let local = if total <= spill { total } else {
        let minimum = (usable - 12) * 32 / 255 - 23;
        let candidate = minimum + (total - minimum) % (usable - 4);
        if candidate <= spill { candidate } else { minimum }
    };
    let mut bytes = slice(page, start, local)?.to_vec();
    if local < total {
        let mut next = be(page, start + local, 4)?;
        let mut guard = header.pages;
        while bytes.len() < total {
            if guard == 0 { return Err(Invalid); }
            guard -= 1;
            let overflow = self::page(lock, header, next)?;
            let take = (total - bytes.len()).min(usable - 4);
            bytes.extend_from_slice(slice(&overflow, 4, take)?);
            next = be(&overflow, 0, 4)?;
        }
    }
    Ok((rowid as i64, bytes))
}

/// 📋️ Reads every row of one table whose root page is a single leaf; any other page type is refused.
pub(crate) fn rows(lock: &RangeLock, header: &Header, root: u64) -> Result<Vec<(i64, Vec<Value>)>, Refusal> {
    let bytes = page(lock, header, root)?;
    let base = if root == 1 { FORMAT.header } else { 0 };
    if bytes[base] != 0x0d { return Err(Invalid); }
    let count = be(&bytes, base + 3, 2)? as usize;
    (0..count).map(|index| {
        let cell = be(&bytes, base + 8 + 2 * index, 2)? as usize;
        let (rowid, body) = payload(lock, header, &bytes, cell)?;
        Ok((rowid, record(&body)?))
    }).collect()
}

/// 🗂️ Lists the objects of `sqlite_schema`.
pub(crate) fn schema(lock: &RangeLock, header: &Header) -> Result<Vec<Object>, Refusal> {
    rows(lock, header, 1)?.into_iter().map(|(_, row)| match row.as_slice() {
        [Value::Text(kind), Value::Text(name), _, Value::Int(root), sql] => Ok(Object {
            kind: String::from_utf8(kind.clone()).map_err(|_| Invalid)?,
            name: String::from_utf8(name.clone()).map_err(|_| Invalid)?,
            root: u32::try_from(*root).map_err(|_| Invalid)?,
            sql: sql.text().unwrap_or_default().into(),
        }),
        _ => Err(Invalid),
    }).collect()
}

/// 📋️ Reads the rows of the named table, `Unavailable` when it does not exist.
pub(crate) fn table(lock: &RangeLock, header: &Header, name: &str) -> Result<Vec<(i64, Vec<Value>)>, Refusal> {
    let object = schema(lock, header)?.into_iter().find(|object| object.kind == "table" && object.name == name).ok_or(Unavailable)?;
    rows(lock, header, u64::from(object.root))
}

/// 🪪️ Reads the version and resource of the identity row (`id = 1`).
pub(crate) fn identity(lock: &RangeLock, header: &Header) -> Result<(i64, String), Refusal> {
    let (_, row) = table(lock, header, &FORMAT.table)?.into_iter().find(|(rowid, _)| *rowid == 1).ok_or(Unavailable)?;
    match row.as_slice() {
        [_, Value::Int(version), resource] => Ok((*version, resource.text().ok_or(Invalid)?.into())),
        _ => Err(Invalid),
    }
}

fn encode(mut number: u64) -> Vec<u8> {
    let mut bytes = vec![(number & 0x7f) as u8];
    number >>= 7;
    while number > 0 {
        bytes.push((number & 0x7f) as u8 | 0x80);
        number >>= 7;
    }
    bytes.reverse();
    bytes
}

enum Cell<'a> { Null, One, Byte(u8), Text(&'a str) }

fn encoded_record(cells: &[Cell<'_>]) -> Vec<u8> {
    let kinds: Vec<Vec<u8>> = cells.iter().map(|cell| encode(match cell { Cell::Null => 0, Cell::One => 9, Cell::Byte(_) => 1, Cell::Text(text) => 13 + 2 * text.len() as u64 })).collect();
    let mut bytes = encode(1 + kinds.iter().map(Vec::len).sum::<usize>() as u64);
    kinds.iter().for_each(|kind| bytes.extend_from_slice(kind));
    cells.iter().for_each(|cell| match cell { Cell::Byte(byte) => bytes.push(*byte), Cell::Text(text) => bytes.extend_from_slice(text.as_bytes()), _ => () });
    bytes
}

fn leaf(base: usize, body: &[u8]) -> Result<Vec<u8>, Refusal> {
    let mut bytes = vec![0u8; FORMAT.page];
    let mut cell = encode(body.len() as u64);
    cell.extend(encode(1));
    cell.extend_from_slice(body);
    let start = FORMAT.page.checked_sub(cell.len()).filter(|start| *start > base + 10).ok_or(Invalid)?;
    bytes[base] = 0x0d;
    bytes[base + 3..base + 5].copy_from_slice(&1u16.to_be_bytes());
    bytes[base + 5..base + 7].copy_from_slice(&(start as u16).to_be_bytes());
    bytes[base + 8..base + 10].copy_from_slice(&(start as u16).to_be_bytes());
    bytes[start..].copy_from_slice(&cell);
    Ok(bytes)
}

/// 🏗️ Builds the complete initial file of a lease database: header, schema page and the identity row `(1, 1, resource)`.
pub(crate) fn image(resource: &str, application: u32, table_sql: &str) -> Result<Vec<u8>, Refusal> {
    let mut page_one = leaf(FORMAT.header, &encoded_record(&[Cell::Text("table"), Cell::Text(&FORMAT.table), Cell::Text(&FORMAT.table), Cell::Byte(FORMAT.root), Cell::Text(table_sql)]))?;
    let row = encoded_record(&[Cell::Null, Cell::One, Cell::Text(resource)]);
    if row.len() > FORMAT.inline { return Err(Invalid); }
    let page_two = leaf(0, &row)?;
    let header = &mut page_one[..FORMAT.header];
    header[..FORMAT.magic.len()].copy_from_slice(&FORMAT.magic);
    header[16..18].copy_from_slice(&(FORMAT.page as u16).to_be_bytes());
    header[18..24].copy_from_slice(&[1, 1, 0, 64, 32, 32]);
    header[24..28].copy_from_slice(&1u32.to_be_bytes());
    header[28..32].copy_from_slice(&2u32.to_be_bytes());
    header[40..44].copy_from_slice(&1u32.to_be_bytes());
    header[44..48].copy_from_slice(&FORMAT.schema_format.to_be_bytes());
    header[56..60].copy_from_slice(&FORMAT.encoding.to_be_bytes());
    header[68..72].copy_from_slice(&application.to_be_bytes());
    header[92..96].copy_from_slice(&1u32.to_be_bytes());
    header[96..100].copy_from_slice(&FORMAT.version.to_be_bytes());
    page_one.extend(page_two);
    Ok(page_one)
}
