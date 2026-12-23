//! 🔢️ Streaming CRC-32 and Adler-32 checksums for byte containers.

const CRC32_TABLES: [[u32; 256]; 8] = {
    let mut tables = [[0; 256]; 8];
    let mut index = 0;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = (value >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(value & 1));
            bit += 1;
        }
        tables[0][index] = value;
        index += 1;
    }
    let mut slice = 1;
    while slice < 8 {
        let mut index = 0;
        while index < 256 {
            let previous = tables[slice - 1][index];
            tables[slice][index] = (previous >> 8) ^ tables[0][(previous & 0xff) as usize];
            index += 1;
        }
        slice += 1;
    }
    tables
};

/// 🧮️ Extends a finalized IEEE CRC-32, eight bytes per step. Start a new stream with zero.
pub fn crc32_update(checksum: u32, bytes: &[u8]) -> u32 {
    let mut words = bytes.chunks_exact(8);
    let mut crc = !checksum;
    for word in &mut words {
        let low = crc ^ u32::from_le_bytes([word[0], word[1], word[2], word[3]]);
        crc = CRC32_TABLES[7][(low & 0xff) as usize]
            ^ CRC32_TABLES[6][((low >> 8) & 0xff) as usize]
            ^ CRC32_TABLES[5][((low >> 16) & 0xff) as usize]
            ^ CRC32_TABLES[4][(low >> 24) as usize]
            ^ CRC32_TABLES[3][word[4] as usize]
            ^ CRC32_TABLES[2][word[5] as usize]
            ^ CRC32_TABLES[1][word[6] as usize]
            ^ CRC32_TABLES[0][word[7] as usize];
    }
    !words.remainder().iter().fold(crc, |crc, byte| CRC32_TABLES[0][((crc ^ u32::from(*byte)) & 0xff) as usize] ^ (crc >> 8))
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
