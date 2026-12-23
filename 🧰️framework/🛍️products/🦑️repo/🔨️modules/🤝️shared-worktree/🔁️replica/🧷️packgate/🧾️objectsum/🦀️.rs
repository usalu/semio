//! 🧾️ Own checksums of content-named files: a loose object must inflate to its name, a pack must end with the checksum its index names; plus the sampled probe that tells a freshened large file from a changed one without reading it whole. Implemented here (SHA-1, inflate) so no library is a runtime dependency; the vectors in `🧪️tests/🧫️fixtures/🧾️loose-objects.json` come from git itself.
//! @see https://git-scm.com/docs/gitformat-pack
//! @see https://www.rfc-editor.org/rfc/rfc1951

use semio_framework_hash::{hex_lower, Sha256};
use std::{collections::HashMap, fs, io::{self, Read, Seek, SeekFrom}, path::Path};

/// 📏️ Files up to this size are rehashed on a new modification time; larger ones are probed.
pub const FULL_LIMIT: u64 = 4 << 20;
const BLOCK: u64 = 65536;
const SAMPLES: u64 = 64;
const LOOSE_LIMIT: u64 = 4 << 20;
const INFLATED_LIMIT: usize = 64 << 20;

/// 🔢️ A streaming SHA-1 (git object names and pack checksums): feed slices, finish once.
#[derive(Clone)]
pub struct Sha1 { state: [u32; 5], pending: Vec<u8>, length: u64 }

impl Default for Sha1 { fn default() -> Self { Sha1 { state: [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0], pending: Vec::new(), length: 0 } } }

impl Sha1 {
    fn block(state: &mut [u32; 5], chunk: &[u8]) {
        let mut words = [0u32; 80];
        for index in 0..16 { words[index] = u32::from_be_bytes([chunk[4 * index], chunk[4 * index + 1], chunk[4 * index + 2], chunk[4 * index + 3]]); }
        for index in 16..80 { words[index] = (words[index - 3] ^ words[index - 8] ^ words[index - 14] ^ words[index - 16]).rotate_left(1); }
        let [mut a, mut b, mut c, mut d, mut e] = *state;
        for (index, word) in words.iter().enumerate() {
            let (mix, constant) = match index { 0..=19 => ((b & c) | (!b & d), 0x5A827999u32), 20..=39 => (b ^ c ^ d, 0x6ED9EBA1), 40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC), _ => (b ^ c ^ d, 0xCA62C1D6) };
            let next = a.rotate_left(5).wrapping_add(mix).wrapping_add(e).wrapping_add(constant).wrapping_add(*word);
            e = d; d = c; c = b.rotate_left(30); b = a; a = next;
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d, e]) { *slot = slot.wrapping_add(value); }
    }

    /// ➕️ Feeds one slice.
    pub fn update(&mut self, data: &[u8]) {
        self.length += data.len() as u64;
        let mut data = data;
        if !self.pending.is_empty() {
            let take = (64 - self.pending.len()).min(data.len());
            self.pending.extend_from_slice(&data[..take]);
            data = &data[take..];
            if self.pending.len() < 64 { return; }
            let block = std::mem::take(&mut self.pending);
            Self::block(&mut self.state, &block);
        }
        let mut chunks = data.chunks_exact(64);
        for chunk in &mut chunks { Self::block(&mut self.state, chunk); }
        self.pending.extend_from_slice(chunks.remainder());
    }

    /// 🏁️ The digest of everything fed.
    pub fn finish(mut self) -> [u8; 20] {
        let bits = self.length * 8;
        let mut tail = std::mem::take(&mut self.pending);
        tail.push(0x80);
        while tail.len() % 64 != 56 { tail.push(0); }
        tail.extend_from_slice(&bits.to_be_bytes());
        for chunk in tail.chunks(64) { Self::block(&mut self.state, chunk); }
        let mut out = [0u8; 20];
        for (index, word) in self.state.iter().enumerate() { out[4 * index..4 * index + 4].copy_from_slice(&word.to_be_bytes()); }
        out
    }
}

/// 🔢️ The SHA-1 of bytes.
pub fn sha1(data: &[u8]) -> [u8; 20] { let mut hasher = Sha1::default(); hasher.update(data); hasher.finish() }

/// 🧬️ The resumable check of a pack: the running SHA-1 and SHA-256 over the same bytes, read so far from a file of this length, modification time and `probe`. Git freshens a pack (sets only its modification time) whenever it would write an object the pack holds, so a new time alone keeps the progress: `touched` records it, the probe tells a replaced file, and the SHA-256 names exactly the bytes that were checked, so content that changed behind the check never reaches the store under that name.
/// @see https://git-scm.com/docs/git-gc
pub struct PackCheck { pub length: u64, pub mtime_ms: f64, pub offset: u64, probe: String, touched: bool, sealed: Option<bool>, sha1: Sha1, sha256: Sha256 }

impl PackCheck {
    /// 🆕️ A check that starts at byte 0.
    pub fn new(length: u64, mtime_ms: f64, probe: String) -> Self { PackCheck { length, mtime_ms, offset: 0, probe, touched: false, sealed: None, sha1: Sha1::default(), sha256: Sha256::new() } }

    /// 🔏️ The SHA-256 of the whole pack when it was found sound in the state of this length and modification time.
    pub fn sealed_sha256(&self, length: u64, mtime_ms: f64) -> Option<String> { (self.sealed == Some(true) && self.length == length && self.mtime_ms == mtime_ms).then(|| hex_lower(&self.sha256.clone().finalize())) }
}

/// 🧬️ One turn of the check of the pack `path`, kept in `checks` between turns and after its verdict: it goes on where it stopped when the file is the same (a new modification time with the same length and probe is a freshened file), a sound verdict stays valid for a freshened file, and a check that was freshened on its way and fails starts again instead of condemning the pack. `None` while bytes are left; an error forgets the check. `probed` counts the bytes the probes read.
pub fn pack_turn(checks: &mut HashMap<String, PackCheck>, path: &str, target: &Path, length: u64, mtime_ms: f64, budget: &mut u64, stop: &dyn Fn() -> bool, probed: &mut u64) -> io::Result<Option<bool>> {
    let mut check = match checks.remove(path) {
        Some(check) if check.length == length && check.mtime_ms == mtime_ms => check,
        kept => {
            let (now, read) = probe(target, length)?;
            *probed += read;
            match kept { Some(check) if check.length == length && check.probe == now && check.sealed != Some(false) => PackCheck { mtime_ms, touched: true, ..check }, _ => PackCheck::new(length, mtime_ms, now) }
        }
    };
    let mut verdict = match check.sealed { Some(sealed) => Some(sealed), None => pack_step(&mut check, target, budget, stop)? };
    if verdict == Some(false) && check.touched { check = PackCheck::new(length, mtime_ms, check.probe); verdict = None; }
    check.sealed = verdict;
    checks.insert(path.to_owned(), check);
    Ok(verdict)
}

/// 🧬️ Advances the check of a pack (at least a trailer long) by at most `budget` bytes in slices of 1 MiB, resuming at its offset: `Some(true)` when the pack ends with the SHA-1 of everything before it, `Some(false)` when it does not, `None` while bytes are left (the budget is spent or `stop` answered true). A plain SHA-1 runs at several hundred MB/s.
pub fn pack_step(check: &mut PackCheck, path: &Path, budget: &mut u64, stop: &dyn Fn() -> bool) -> io::Result<Option<bool>> {
    let mut file = fs::File::open(path)?;
    if file.metadata()?.len() != check.length { return Err(io::ErrorKind::InvalidData.into()); }
    file.seek(SeekFrom::Start(check.offset))?;
    let (end, mut block) = (check.length - 20, vec![0u8; 1 << 20]);
    while check.offset < end {
        if *budget == 0 || stop() { return Ok(None); }
        let take = (end - check.offset).min(block.len() as u64).min(*budget) as usize;
        file.read_exact(&mut block[..take])?;
        check.sha1.update(&block[..take]);
        check.sha256.update(&block[..take]);
        check.offset += take as u64;
        *budget -= take as u64;
    }
    let mut trailer = [0u8; 20];
    file.read_exact(&mut trailer)?;
    let sound = check.sha1.clone().finish() == trailer;
    check.sha256.update(&trailer);
    Ok(Some(sound))
}

/// 🧬️ Whether a whole pack ends with the SHA-1 of everything before it (one call of `pack_step` without a budget); `None` when `stop` asked to stop.
pub fn pack_content_matches(path: &Path, bytes: u64, stop: &dyn Fn() -> bool) -> io::Result<Option<bool>> { let mut budget = u64::MAX; pack_step(&mut PackCheck::new(bytes, 0.0, String::new()), path, &mut budget, stop) }

/// 🔤️ Lower-case hex of bytes.
pub fn hex(bytes: &[u8]) -> String { bytes.iter().map(|byte| format!("{byte:02x}")).collect() }

struct Reader<'a> { data: &'a [u8], at: usize, hold: u32, have: u32 }

impl Reader<'_> {
    fn bits(&mut self, need: u32) -> Option<u32> {
        while self.have < need { let byte = *self.data.get(self.at)?; self.at += 1; self.hold |= (byte as u32) << self.have; self.have += 8; }
        let value = self.hold & ((1u32 << need) - 1);
        self.hold >>= need;
        self.have -= need;
        Some(value)
    }

    fn decode(&mut self, table: &Huffman) -> Option<u16> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for length in 1..16 {
            code |= self.bits(1)? as i32;
            let count = table.count[length] as i32;
            if code - count < first { return table.symbol.get((index + (code - first)) as usize).copied(); }
            index += count; first += count; first <<= 1; code <<= 1;
        }
        None
    }
}

struct Huffman { count: [u16; 16], symbol: Vec<u16> }

impl Huffman {
    fn new(lengths: &[u8]) -> Huffman {
        let mut count = [0u16; 16];
        for length in lengths { count[*length as usize] += 1; }
        let mut offsets = [0u16; 17];
        for length in 1..16 { offsets[length + 1] = offsets[length] + count[length]; }
        let mut symbol = vec![0u16; lengths.len()];
        for (index, length) in lengths.iter().enumerate() { if *length != 0 { symbol[offsets[*length as usize] as usize] = index as u16; offsets[*length as usize] += 1; } }
        Huffman { count, symbol }
    }
}

const LENGTH_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LENGTH_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DISTANCE_BASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const DISTANCE_EXTRA: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

fn codes(reader: &mut Reader<'_>, out: &mut Vec<u8>, literal: &Huffman, distance: &Huffman) -> Option<()> {
    loop {
        let symbol = reader.decode(literal)? as usize;
        if symbol < 256 { out.push(symbol as u8); }
        else if symbol == 256 { return Some(()); }
        else {
            let symbol = symbol - 257;
            if symbol >= 29 { return None; }
            let length = LENGTH_BASE[symbol] as usize + reader.bits(LENGTH_EXTRA[symbol] as u32)? as usize;
            let slot = reader.decode(distance)? as usize;
            if slot >= 30 { return None; }
            let back = DISTANCE_BASE[slot] as usize + reader.bits(DISTANCE_EXTRA[slot] as u32)? as usize;
            if back > out.len() { return None; }
            for _ in 0..length { let byte = out[out.len() - back]; out.push(byte); }
        }
        if out.len() > INFLATED_LIMIT { return None; }
    }
}

/// 🗜️ Inflates a zlib stream (RFC 1950 and 1951); `None` for anything malformed, truncated or over the size bound.
pub fn inflate(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 6 || data[0] & 0x0f != 8 || ((data[0] as u32) << 8 | data[1] as u32) % 31 != 0 { return None; }
    let mut reader = Reader { data, at: 2, hold: 0, have: 0 };
    let mut out = Vec::new();
    loop {
        let last = reader.bits(1)?;
        match reader.bits(2)? {
            0 => {
                reader.hold = 0; reader.have = 0;
                let head = data.get(reader.at..reader.at + 4)?;
                let (length, inverse) = (u16::from_le_bytes([head[0], head[1]]), u16::from_le_bytes([head[2], head[3]]));
                if length != !inverse { return None; }
                out.extend_from_slice(data.get(reader.at + 4..reader.at + 4 + length as usize)?);
                reader.at += 4 + length as usize;
            }
            1 => {
                let mut lengths = [8u8; 288];
                for slot in lengths.iter_mut().take(256).skip(144) { *slot = 9; }
                for slot in lengths.iter_mut().take(280).skip(256) { *slot = 7; }
                codes(&mut reader, &mut out, &Huffman::new(&lengths), &Huffman::new(&[5u8; 30]))?;
            }
            2 => {
                let (literals, distances, lengths) = (reader.bits(5)? as usize + 257, reader.bits(5)? as usize + 1, reader.bits(4)? as usize + 4);
                if literals > 286 || distances > 30 { return None; }
                let mut header = [0u8; 19];
                for slot in ORDER.iter().take(lengths) { header[*slot] = reader.bits(3)? as u8; }
                let table = Huffman::new(&header);
                let mut all = vec![0u8; literals + distances];
                let mut index = 0;
                while index < all.len() {
                    let symbol = reader.decode(&table)?;
                    if symbol < 16 { all[index] = symbol as u8; index += 1; continue; }
                    let (value, repeat) = match symbol { 16 => { if index == 0 { return None; } (all[index - 1], 3 + reader.bits(2)? as usize) } 17 => (0, 3 + reader.bits(3)? as usize), _ => (0, 11 + reader.bits(7)? as usize) };
                    if index + repeat > all.len() { return None; }
                    for _ in 0..repeat { all[index] = value; index += 1; }
                }
                codes(&mut reader, &mut out, &Huffman::new(&all[..literals]), &Huffman::new(&all[literals..]))?;
            }
            _ => return None,
        }
        if last == 1 { return Some(out); }
    }
}

/// 🧱️ The id and the loose bytes (zlib, stored blocks) of an object, as git would name it; for fixtures.
pub fn loose_object(kind: &str, data: &[u8]) -> (String, Vec<u8>) {
    let mut raw = format!("{kind} {}\0", data.len()).into_bytes();
    raw.extend_from_slice(data);
    let id = hex(&sha1(&raw));
    let mut out = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    if chunks.peek().is_none() { out.extend_from_slice(&[1, 0, 0, 0xff, 0xff]); }
    while let Some(chunk) = chunks.next() {
        out.push(u8::from(chunks.peek().is_none()));
        out.extend_from_slice(&(chunk.len() as u16).to_le_bytes());
        out.extend_from_slice(&(!(chunk.len() as u16)).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    let (mut low, mut high) = (1u32, 0u32);
    for byte in &raw { low = (low + *byte as u32) % 65521; high = (high + low) % 65521; }
    out.extend_from_slice(&(high << 16 | low).to_be_bytes());
    (id, out)
}

/// 🔎️ Whether the loose bytes inflate to an object of the given id.
pub fn loose_matches(id: &str, bytes: &[u8]) -> bool {
    let Some(raw) = inflate(bytes) else { return false };
    let Some(end) = raw.iter().position(|byte| *byte == 0) else { return false };
    let size = std::str::from_utf8(&raw[..end]).ok().and_then(|head| head.rsplit(' ').next()).and_then(|size| size.parse::<usize>().ok());
    size == Some(raw.len() - end - 1) && hex(&sha1(&raw)) == id
}

fn tail(path: &Path, from_end: u64, length: usize) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    file.seek(SeekFrom::End(-(from_end as i64)))?;
    let mut out = vec![0u8; length];
    file.read_exact(&mut out)?;
    Ok(out)
}

/// 🩺️ Why a content-named file must not be published: `loose-object-corrupt` (it does not inflate to its name) or `pack-trailer-mismatch` (the pack does not end with the checksum its index holds); the SHA-1 over the whole pack is `pack_step`'s business. `None` when it is sound or cannot be judged (a pack under 32 bytes, a loose object over 4 MiB, see `unchecked`).
pub fn damaged(worktree: &Path, path: &str, target: &Path, bytes: u64) -> Option<&'static str> {
    if let Some(rest) = path.strip_prefix(".git/objects/") {
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() == 2 && parts[0].len() == 2 && parts[1].len() >= 38 && parts[0].bytes().chain(parts[1].bytes()).all(|byte| byte.is_ascii_hexdigit()) {
            if bytes > LOOSE_LIMIT { return None; }
            let id = format!("{}{}", parts[0], parts[1]);
            return match fs::read(target) { Ok(content) if !loose_matches(&id, &content) => Some("loose-object-corrupt"), _ => None };
        }
        if let Some(stem) = rest.strip_prefix("pack/").and_then(|name| name.strip_suffix(".pack")) {
            let index = worktree.join(".git").join("objects").join("pack").join(format!("{stem}.idx"));
            let size = fs::metadata(&index).map_or(0, |meta| meta.len());
            if bytes < 32 { return None; }
            if size >= 1072 && tail(&index, 40, 20).ok()? != tail(target, 20, 20).ok()? { return Some("pack-trailer-mismatch"); }
            return None;
        }
    }
    None
}

/// 🚫️ Whether a loose object is too large for the inflate check and goes out unchecked.
pub fn unchecked(path: &str, bytes: u64) -> bool { bytes > LOOSE_LIMIT && path.strip_prefix(".git/objects/").is_some_and(|rest| { let parts: Vec<&str> = rest.split('/').collect(); parts.len() == 2 && parts[0].len() == 2 }) }

/// 🔬️ A digest of the last block and of 64 evenly spread blocks of 64 KiB of a file, with the bytes it read (at most 4 MiB): equal digests of a file of the same length mean the sampled blocks and the trailer did not change. It only has to tell a freshened file from a replaced one: a damaged middle never becomes a head because `pack_content_matches` reads the whole pack before it is published.
pub fn probe(path: &Path, bytes: u64) -> io::Result<(String, u64)> {
    let mut file = fs::File::open(path)?;
    let mut gathered = bytes.to_be_bytes().to_vec();
    let mut read = 0u64;
    for index in 0..SAMPLES {
        let offset = if bytes <= BLOCK { 0 } else { (bytes - BLOCK) * index / (SAMPLES - 1) };
        let length = BLOCK.min(bytes - offset) as usize;
        file.seek(SeekFrom::Start(offset))?;
        let mut block = vec![0u8; length];
        file.read_exact(&mut block)?;
        gathered.extend_from_slice(&block);
        read += length as u64;
    }
    Ok((hex(&sha1(&gathered)), read))
}
