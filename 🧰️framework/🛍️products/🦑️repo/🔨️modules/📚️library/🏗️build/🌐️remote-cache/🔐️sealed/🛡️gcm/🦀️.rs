//! 🛡️ AES-256-GCM (NIST SP 800-38D) with a 12-byte IV and a 16-byte tag; the S-box is computed, the GHASH is bitwise.
//!
//! @see https://csrc.nist.gov/pubs/sp/800/38/d/final

const fn sbox() -> [u8; 256] {
    let mut table = [0u8; 256];
    let (mut p, mut q) = (1u8, 1u8);
    loop {
        p = p ^ (p << 1) ^ if p & 0x80 != 0 { 0x1b } else { 0 };
        q ^= q << 1;
        q ^= q << 2;
        q ^= q << 4;
        if q & 0x80 != 0 { q ^= 0x09; }
        table[p as usize] = q ^ q.rotate_left(1) ^ q.rotate_left(2) ^ q.rotate_left(3) ^ q.rotate_left(4) ^ 0x63;
        if p == 1 { break; }
    }
    table[0] = 0x63;
    table
}

const SBOX: [u8; 256] = sbox();

fn double(byte: u8) -> u8 { (byte << 1) ^ if byte & 0x80 != 0 { 0x1b } else { 0 } }

fn expand(key: &[u8; 32]) -> [[u8; 16]; 15] {
    let mut words = [[0u8; 4]; 60];
    for index in 0..8 { words[index].copy_from_slice(&key[4 * index..4 * index + 4]); }
    let mut rcon = 1u8;
    for index in 8..60 {
        let mut word = words[index - 1];
        if index % 8 == 0 {
            word = [SBOX[word[1] as usize] ^ rcon, SBOX[word[2] as usize], SBOX[word[3] as usize], SBOX[word[0] as usize]];
            rcon = double(rcon);
        } else if index % 8 == 4 {
            word = word.map(|byte| SBOX[byte as usize]);
        }
        for lane in 0..4 { word[lane] ^= words[index - 8][lane]; }
        words[index] = word;
    }
    std::array::from_fn(|round| std::array::from_fn(|byte| words[4 * round + byte / 4][byte % 4]))
}

fn encrypt_block(keys: &[[u8; 16]; 15], block: &[u8; 16]) -> [u8; 16] {
    let mut state = *block;
    for index in 0..16 { state[index] ^= keys[0][index]; }
    for (round, key) in keys.iter().enumerate().skip(1) {
        let mut shifted = [0u8; 16];
        for column in 0..4 { for row in 0..4 { shifted[4 * column + row] = SBOX[state[4 * ((column + row) % 4) + row] as usize]; } }
        if round < 14 {
            for column in 0..4 {
                let cell: [u8; 4] = std::array::from_fn(|row| shifted[4 * column + row]);
                for row in 0..4 {
                    shifted[4 * column + row] = double(cell[row]) ^ double(cell[(row + 1) % 4]) ^ cell[(row + 1) % 4] ^ cell[(row + 2) % 4] ^ cell[(row + 3) % 4];
                }
            }
        }
        for index in 0..16 { shifted[index] ^= key[index]; }
        state = shifted;
    }
    state
}

fn product(left: u128, right: u128) -> u128 {
    let (mut sum, mut shifted) = (0u128, right);
    for bit in 0..128 {
        if (left >> (127 - bit)) & 1 == 1 { sum ^= shifted; }
        shifted = if shifted & 1 == 1 { (shifted >> 1) ^ (0xe1 << 120) } else { shifted >> 1 };
    }
    sum
}

fn ghash(subkey: u128, aad: &[u8], data: &[u8]) -> u128 {
    let mut state = 0u128;
    for part in [aad, data] {
        for chunk in part.chunks(16) {
            let mut block = [0u8; 16];
            block[..chunk.len()].copy_from_slice(chunk);
            state = product(state ^ u128::from_be_bytes(block), subkey);
        }
    }
    product(state ^ (((aad.len() as u128 * 8) << 64) | (data.len() as u128 * 8)), subkey)
}

fn counter_block(iv: &[u8; 12], counter: u32) -> [u8; 16] {
    let mut block = [0u8; 16];
    block[..12].copy_from_slice(iv);
    block[12..].copy_from_slice(&counter.to_be_bytes());
    block
}

fn stream(keys: &[[u8; 16]; 15], iv: &[u8; 12], data: &mut [u8]) {
    for (index, chunk) in data.chunks_mut(16).enumerate() {
        let pad = encrypt_block(keys, &counter_block(iv, index as u32 + 2));
        for (byte, mask) in chunk.iter_mut().zip(pad) { *byte ^= mask; }
    }
}

fn tag(keys: &[[u8; 16]; 15], iv: &[u8; 12], aad: &[u8], cipher: &[u8]) -> [u8; 16] {
    let subkey = u128::from_be_bytes(encrypt_block(keys, &[0u8; 16]));
    let mask = u128::from_be_bytes(encrypt_block(keys, &counter_block(iv, 1)));
    (ghash(subkey, aad, cipher) ^ mask).to_be_bytes()
}

/// 🛡️ `ciphertext || tag(16)` of `plain` under `key` and `iv`, bound to `aad`.
pub fn seal(key: &[u8; 32], iv: &[u8; 12], aad: &[u8], plain: &[u8]) -> Vec<u8> {
    let keys = expand(key);
    let mut out = plain.to_vec();
    stream(&keys, iv, &mut out);
    let sum = tag(&keys, iv, aad, &out);
    out.extend_from_slice(&sum);
    out
}

/// 🛡️ The plaintext of `ciphertext || tag(16)`, or `None` when the tag does not match (compared without an early exit).
pub fn open(key: &[u8; 32], iv: &[u8; 12], aad: &[u8], sealed: &[u8]) -> Option<Vec<u8>> {
    let split = sealed.len().checked_sub(16)?;
    let keys = expand(key);
    let expected = tag(&keys, iv, aad, &sealed[..split]);
    let difference = expected.iter().zip(&sealed[split..]).fold(0u8, |sum, (left, right)| sum | (left ^ right));
    if difference != 0 { return None; }
    let mut plain = sealed[..split].to_vec();
    stream(&keys, iv, &mut plain);
    Some(plain)
}
