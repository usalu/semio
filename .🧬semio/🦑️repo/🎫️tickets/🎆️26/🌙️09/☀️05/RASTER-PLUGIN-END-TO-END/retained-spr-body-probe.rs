//! 🔬️ Runs the production retained verifier against a scalar driver with independent fixture framing.
extern crate self as semio_framework_replication_codec;
extern crate self as semio_framework_replication_wire_core;
extern crate self as semio_framework_hash;

pub const FRAME_FLAG_COMPRESSED: u8 = 1;
pub const FRAME_FLAG_CRITICAL: u8 = 2;
pub const REQUIRED_HASH_CHAIN: u32 = 1;
pub const REC_COMMIT: u8 = 12;
pub const MAGIC: [u8; 8] = [0x89, b'S', b'P', b'R', 0x0d, 0x0a, 0x1a, 0x0a];
pub const COMMIT_FRAME_LEN: u64 = 75;

#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🔏️hash/🦀️.rs"]
mod actual_hash;
pub use actual_hash::{hash, Hasher};

pub struct Crc32cCursor(u32);
impl Crc32cCursor {
    pub fn new() -> Self { Self(0xffff_ffff) }
    pub fn update_page(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u32::from(*byte);
            for _ in 0..8 {
                self.0 = (self.0 >> 1) ^ (0x82f6_3b78 & (0u32.wrapping_sub(self.0 & 1)));
            }
        }
    }
    pub fn finish(&self) -> u32 { !self.0 }
}
pub fn crc32c(bytes: &[u8]) -> u32 {
    let mut crc = Crc32cCursor::new();
    crc.update_page(bytes);
    crc.finish()
}

#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/📐️format/🔎️verification/🦀️.rs"]
mod retained;

fn varint(mut n: usize, out: &mut Vec<u8>) {
    while n >= 128 { out.push((n as u8) | 128); n >>= 7; }
    out.push(n as u8);
}
fn frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    frame_flags(kind, 2, payload)
}
fn frame_flags(kind: u8, flags: u8, payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    varint(payload.len() + 2, &mut bytes);
    let at = bytes.len();
    bytes.extend([kind, flags]);
    bytes.extend(payload);
    bytes.extend(crc32c(&bytes[at..]).to_le_bytes());
    bytes.extend(((bytes.len() + 4) as u32).to_le_bytes());
    bytes
}
fn encoded(length: usize) -> (Vec<u8>, usize) {
    let mut header = vec![0x89, 83, 80, 82, 13, 10, 26, 10, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0];
    header.extend(crc32c(&header).to_le_bytes());
    header.extend([0; 8]);
    let body: Vec<_> = (0..length).map(|i| (i * 73 + 29) as u8).collect();
    let record = frame(64, &body);
    let mut pending = Hasher::new();
    pending.update(hash(&header).as_bytes());
    pending.update(hash(&record).as_bytes());
    let mut payload = [0; 64];
    payload[..8].copy_from_slice(&1u64.to_le_bytes());
    payload[16..24].copy_from_slice(&(record.len() as u64).to_le_bytes());
    payload[24..28].copy_from_slice(&1u32.to_le_bytes());
    payload[32..].copy_from_slice(pending.finalize().as_bytes());
    let commit = header.len() + record.len();
    header.extend(record);
    header.extend(frame(REC_COMMIT, &payload));
    (header, commit)
}
fn compare(bytes: &[u8], chunk: usize, grant: usize) {
    let limits = retained::RetainedSprLimits::default();
    let mut bulk = retained::RetainedSprVerification::new(bytes.len() as u64, limits).unwrap();
    let mut scalar = retained::RetainedSprVerification::new(bytes.len() as u64, limits).unwrap();
    while bulk.consumed() < bytes.len() as u64 {
        let start = bulk.consumed() as usize;
        let end = (start + chunk).min(bytes.len());
        let mut first_fuel = grant;
        let first = bulk.push(&bytes[start..end], &mut first_fuel);
        let mut second_fuel = grant;
        let mut result = Ok(0);
        let mut count = 0;
        for byte in &bytes[start..end] {
            if second_fuel == 0 { break; }
            match scalar.push(std::slice::from_ref(byte), &mut second_fuel) {
                Ok(read) => count += read,
                Err(error) => { result = Err(error); break; }
            }
        }
        if result.is_ok() { result = Ok(count); }
        assert_eq!(first, result);
        assert_eq!(first_fuel, second_fuel);
        assert_eq!(bulk.consumed(), scalar.consumed());
        if first.is_err() { break; }
    }
    assert_eq!(bulk.finish(), scalar.finish());
}
fn benchmark(bytes: &[u8], chunk: usize) -> u128 {
    let started = std::time::Instant::now();
    for _ in 0..4 {
        let mut verifier = retained::RetainedSprVerification::new(bytes.len() as u64, retained::RetainedSprLimits::default()).unwrap();
        while verifier.consumed() < bytes.len() as u64 {
            let start = verifier.consumed() as usize;
            let end = (start + chunk).min(bytes.len());
            let mut fuel = chunk;
            verifier.push(std::hint::black_box(&bytes[start..end]), &mut fuel).unwrap();
        }
        std::hint::black_box(verifier.finish().unwrap());
    }
    started.elapsed().as_micros()
}
fn main() {
    let sizes = [0, 1, 63, 64, 65, 4095, 4096, 4097, 65536];
    let crc = [0xef4dc121, 0x2f3298f1, 0x53086f8d, 0xb8347ce5, 0x6a094d2b, 0x5730d74f, 0x590b34aa, 0x34fb4e47, 0x4131cb4b];
    let chunks = [(1, 1), (3, 7), (64, 257), (4096, 4096), (65536, 65536)];
    let mut cases = 0;
    for (length, expected) in sizes.into_iter().zip(crc) {
        let (original, commit) = encoded(length);
        assert_eq!(u32::from_le_bytes(original[commit-8..commit-4].try_into().unwrap()), expected);
        let mut variants = vec![original.clone()];
        for offset in [Some(commit-1), Some(commit+12), (length>0).then_some(commit-9), (length>0).then_some(commit-length-8)].into_iter().flatten() {
            let mut mutated = original.clone();
            mutated[offset] ^= 1;
            variants.push(mutated);
        }
        for bytes in variants {
            for (chunk, grant) in chunks {
                compare(&bytes, chunk, grant);
                cases += 1;
            }
        }
        for cut in [32, commit, original.len() - 1] {
            compare(&original[..cut], 4096, 4096);
            cases += 1;
        }
        let mut pending = retained::RetainedSprVerification::new(original.len() as u64, retained::RetainedSprLimits::default()).unwrap();
        let mut fuel = 2;
        assert_eq!(pending.push(&original[..2], &mut fuel), Ok(2));
        pending.cancel();
        let mut fuel = 5;
        assert_eq!(pending.push(&original[2..7], &mut fuel), Err(retained::RetainedSprDiagnostic::Cancelled));
        assert_eq!(fuel, 5);
    }
    let (header, _) = encoded(0);
    let compressed = [
        (64, 7, vec![9, 0x2b, 0x4a, 0x2d, 0x49, 0xcc, 0xcc, 0x4b, 0x4d, 0x51, 4, 0]),
        (64, 7, vec![]),
        (64, 7, vec![0x89, 0]),
        (64, 7, vec![0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 2]),
        (64, 7, vec![0x80]),
        (12, 7, vec![9, 1, 2, 3]),
        (64, 135, vec![9, 1, 2, 3]),
        (64, 3, vec![9, 1, 2, 3]),
        (64, 6, vec![1, 2, 3]),
    ];
    for (kind, flags, payload) in compressed {
        let mut bytes = header[..32].to_vec();
        bytes.extend(frame_flags(kind, flags, &payload));
        for (chunk, grant) in chunks {
            compare(&bytes, chunk, grant);
            cases += 1;
        }
    }
    println!("Passed {cases} actual-verifier scalar/bulk, corruption, torn and fuel cases; 9 independent CRC-32C fixtures; 9 cancellation cases.");
    if std::env::args().any(|arg| arg == "--bench") {
        let (bytes, _) = encoded(524288);
        for chunk in [1, 4096, 65536] {
            println!("Verifier: 4 x 524288-byte records, chunk {chunk}, {} us", benchmark(&bytes, chunk));
        }
    }
}
