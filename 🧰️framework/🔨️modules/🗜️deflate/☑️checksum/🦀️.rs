//! 🔢️ Streaming CRC-32 and Adler-32 checksums for byte containers.

const CRC32_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut index = 0;
    while index < table.len() {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = (value >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(value & 1));
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
};

/// 🧮️ Extends a finalized IEEE CRC-32. Start a new stream with zero.
pub fn crc32_update(checksum: u32, bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!checksum, |crc, byte| {
        CRC32_TABLE[((crc ^ u32::from(*byte)) & 0xff) as usize] ^ (crc >> 8)
    })
}

/// 📐️ Extends a zlib Adler-32. Start a new stream with one.
pub fn adler32_update(checksum: u32, bytes: &[u8]) -> u32 {
    const MODULUS: u32 = 65_521;
    const REDUCE_EVERY: usize = 5_552;
    if bytes.is_empty() {
        return checksum;
    }
    let mut a = (checksum & 0xffff) % MODULUS;
    let mut b = (checksum >> 16) % MODULUS;
    for chunk in bytes.chunks(REDUCE_EVERY) {
        for byte in chunk {
            a += u32::from(*byte);
            b += a;
        }
        a %= MODULUS;
        b %= MODULUS;
    }
    (b << 16) | a
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
