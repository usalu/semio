#[path = "../../../../../../../🧰️framework/🔨️modules/🗜️deflate/☑️checksum/🦀️.rs"]
mod checksum;
const VECTORS: &[(usize,u8,u8,u32,u32,u32,u32)] = &[
    (0, 37, 11, 0, 1, 0, 1),
    (1, 37, 11, 0, 1, 1171273221, 786444),
    (9, 37, 11, 0, 1, 400318366, 273679256),
    (4096, 37, 11, 0, 1, 4252742148, 1817180266),
    (5551, 0, 255, 0, 1, 1831154719, 1443076749),
    (5552, 0, 255, 3735928559, 4293984240, 4207505542, 3324943242),
    (5553, 0, 255, 12345, 4293984240, 1969399615, 1657183369),
    (16384, 37, 11, 4275878590, 3774983117, 2605575371, 3965291949),
    (65536, 37, 11, 0, 1, 3593618714, 1977190258),
];
const CHUNK_SIZES: &[usize] = &[1, 7, 64, 4096, 5552, 65536];

fn main() {
    let mut verified = 0;
    for &(len, multiplier, offset, crc_seed, adler_seed, crc, adler) in VECTORS {
        let source: Vec<u8> = (0..len).map(|i| (i as u8).wrapping_mul(multiplier).wrapping_add(offset)).collect();
        for &size in CHUNK_SIZES {
            assert_eq!(source.chunks(size).fold(crc_seed, checksum::crc32_update), crc);
            assert_eq!(source.chunks(size).fold(adler_seed, checksum::adler32_update), adler);
            verified += 1;
        }
    }
    println!("Verified {verified} first-party checksum partitions against shared zlib vectors.");
}
