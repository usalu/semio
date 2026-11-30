//! 🪪️ Owned SHA-256 plus BLAKE3 content-hash and Merkle utilities for operation envelopes and
//! assets. Zero runtime dependencies — `blake3` survives only as a `[dev-dependencies]`
//! differential oracle, see the `🧪️Blake3Oracle` test region.

//#region 🔐️Sha256
const SHA256_INITIAL: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
const SHA256_ROUNDS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
    0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// 🔐️ Incremental repository-owned SHA-256 state with no runtime dependency.
#[derive(Clone)]
pub struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffer_len: usize,
    total_len: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    /// 🆕️ Creates an empty SHA-256 stream.
    pub const fn new() -> Self {
        Self { state: SHA256_INITIAL, buffer: [0; 64], buffer_len: 0, total_len: 0 }
    }

    /// 📥️ Absorbs the next byte segment without retaining caller memory.
    pub fn update(&mut self, mut bytes: &[u8]) {
        self.total_len = self.total_len.checked_add(bytes.len() as u64).expect("SHA-256 input length overflow");
        if self.buffer_len != 0 {
            let count = (64 - self.buffer_len).min(bytes.len());
            self.buffer[self.buffer_len..self.buffer_len + count].copy_from_slice(&bytes[..count]);
            self.buffer_len += count;
            bytes = &bytes[count..];
            if self.buffer_len == 64 {
                let block = self.buffer;
                self.transform(&block);
                self.buffer_len = 0;
            } else {
                return;
            }
        }
        while bytes.len() >= 64 {
            let block: &[u8; 64] = bytes[..64].try_into().expect("SHA-256 block width");
            self.transform(block);
            bytes = &bytes[64..];
        }
        self.buffer[..bytes.len()].copy_from_slice(bytes);
        self.buffer_len = bytes.len();
    }

    /// ✅️ Finalizes the stream into the canonical 32-byte digest.
    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.total_len.checked_mul(8).expect("SHA-256 bit length overflow");
        self.buffer[self.buffer_len] = 0x80;
        self.buffer_len += 1;
        if self.buffer_len > 56 {
            self.buffer[self.buffer_len..].fill(0);
            let block = self.buffer;
            self.transform(&block);
            self.buffer = [0; 64];
        } else {
            self.buffer[self.buffer_len..56].fill(0);
        }
        self.buffer[56..].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buffer;
        self.transform(&block);
        let mut digest = [0; 32];
        for (chunk, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(self.state) {
            chunk.copy_from_slice(&word.to_be_bytes());
        }
        digest
    }

    /// 🧮️ Hashes one complete byte slice.
    pub fn digest(bytes: &[u8]) -> [u8; 32] {
        let mut hash = Self::new();
        hash.update(bytes);
        hash.finalize()
    }

    fn transform(&mut self, block: &[u8; 64]) {
        sha256_compress(&mut self.state, block);
    }
}

/// 🏎️ One SHA-256 compression on the CPU's own SHA-256 instructions when it has them (aarch64 `sha2`,
/// x86-64 `sha` with `sse4.1`, detected at run time), otherwise [`sha256_compress_portable`] — the
/// same FIPS 180-4 compression either way, so every digest is identical on every machine and target.
#[inline]
fn sha256_compress(state: &mut [u32; 8], block: &[u8; 64]) {
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("sha2") {
        return unsafe { sha256_compress_aarch64(state, block) };
    }
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("sha") && std::arch::is_x86_feature_detected!("sse4.1") {
        return unsafe { sha256_compress_x86(state, block) };
    }
    sha256_compress_portable(state, block);
}

/// 🦾️ The compression on the Armv8 SHA-256 instructions: four rounds per `SHA256H`/`SHA256H2` pair,
/// the message schedule on `SHA256SU0`/`SHA256SU1`.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "sha2")]
unsafe fn sha256_compress_aarch64(state: &mut [u32; 8], block: &[u8; 64]) {
    use std::arch::aarch64::{vaddq_u32, vld1q_u32, vld1q_u8, vreinterpretq_u32_u8, vrev32q_u8, vsha256h2q_u32, vsha256hq_u32, vsha256su0q_u32, vsha256su1q_u32, vst1q_u32};
    unsafe {
        let (mut abcd, mut efgh) = (vld1q_u32(state.as_ptr()), vld1q_u32(state.as_ptr().add(4)));
        let (abcd_start, efgh_start) = (abcd, efgh);
        let load = |offset: usize| vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(block.as_ptr().add(offset))));
        let mut words = [load(0), load(16), load(32), load(48)];
        for group in 0..16 {
            let scheduled = vaddq_u32(words[0], vld1q_u32(SHA256_ROUNDS.as_ptr().add(group * 4)));
            let next = vsha256su1q_u32(vsha256su0q_u32(words[0], words[1]), words[2], words[3]);
            words = [words[1], words[2], words[3], next];
            let abcd_before = abcd;
            abcd = vsha256hq_u32(abcd, efgh, scheduled);
            efgh = vsha256h2q_u32(efgh, abcd_before, scheduled);
        }
        vst1q_u32(state.as_mut_ptr(), vaddq_u32(abcd, abcd_start));
        vst1q_u32(state.as_mut_ptr().add(4), vaddq_u32(efgh, efgh_start));
    }
}

/// 🗜️ The compression on the x86 SHA extensions: two rounds per `SHA256RNDS2`, the message schedule on
/// `SHA256MSG1`/`SHA256MSG2`, the state held as the `ABEF`/`CDGH` lane pairs those instructions use.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sha,sse2,ssse3,sse4.1")]
unsafe fn sha256_compress_x86(state: &mut [u32; 8], block: &[u8; 64]) {
    use std::arch::x86_64::{__m128i, _mm_add_epi32, _mm_alignr_epi8, _mm_blend_epi16, _mm_loadu_si128, _mm_set_epi64x, _mm_sha256msg1_epu32, _mm_sha256msg2_epu32, _mm_sha256rnds2_epu32, _mm_shuffle_epi32, _mm_shuffle_epi8, _mm_storeu_si128};
    unsafe {
        let byte_swap = _mm_set_epi64x(0x0c0d_0e0f_0809_0a0b, 0x0405_0607_0001_0203);
        let dcba = _mm_loadu_si128(state.as_ptr().cast::<__m128i>());
        let hgfe = _mm_loadu_si128(state.as_ptr().add(4).cast::<__m128i>());
        let cdab = _mm_shuffle_epi32(dcba, 0xb1);
        let efgh = _mm_shuffle_epi32(hgfe, 0x1b);
        let mut abef = _mm_alignr_epi8(cdab, efgh, 8);
        let mut cdgh = _mm_blend_epi16(efgh, cdab, 0xf0);
        let (abef_start, cdgh_start) = (abef, cdgh);
        let load = |offset: usize| _mm_shuffle_epi8(_mm_loadu_si128(block.as_ptr().add(offset).cast::<__m128i>()), byte_swap);
        let mut words = [load(0), load(16), load(32), load(48)];
        for group in 0..16 {
            let message = if group < 4 {
                words[group]
            } else {
                let next = _mm_sha256msg2_epu32(_mm_add_epi32(_mm_sha256msg1_epu32(words[0], words[1]), _mm_alignr_epi8(words[3], words[2], 4)), words[3]);
                words = [words[1], words[2], words[3], next];
                next
            };
            let scheduled = _mm_add_epi32(message, _mm_loadu_si128(SHA256_ROUNDS.as_ptr().add(group * 4).cast::<__m128i>()));
            cdgh = _mm_sha256rnds2_epu32(cdgh, abef, scheduled);
            abef = _mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32(scheduled, 0x0e));
        }
        let feba = _mm_shuffle_epi32(_mm_add_epi32(abef, abef_start), 0x1b);
        let dchg = _mm_shuffle_epi32(_mm_add_epi32(cdgh, cdgh_start), 0xb1);
        _mm_storeu_si128(state.as_mut_ptr().cast::<__m128i>(), _mm_blend_epi16(feba, dchg, 0xf0));
        _mm_storeu_si128(state.as_mut_ptr().add(4).cast::<__m128i>(), _mm_alignr_epi8(dchg, feba, 8));
    }
}

/// 📜️ The FIPS 180-4 compression in portable Rust: the reference every accelerated path is held
/// against, and the only one a wasm guest runs.
fn sha256_compress_portable(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut words = [0u32; 64];
    for (word, bytes) in words.iter_mut().take(16).zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    for index in 16..64 {
        let s0 = words[index - 15].rotate_right(7) ^ words[index - 15].rotate_right(18) ^ (words[index - 15] >> 3);
        let s1 = words[index - 2].rotate_right(17) ^ words[index - 2].rotate_right(19) ^ (words[index - 2] >> 10);
        words[index] = words[index - 16].wrapping_add(s0).wrapping_add(words[index - 7]).wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for index in 0..64 {
        let sum1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let choice = (e & f) ^ (!e & g);
        let temporary1 = h.wrapping_add(sum1).wrapping_add(choice).wrapping_add(SHA256_ROUNDS[index]).wrapping_add(words[index]);
        let sum0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let majority = (a & b) ^ (a & c) ^ (b & c);
        let temporary2 = sum0.wrapping_add(majority);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(temporary1);
        d = c;
        c = b;
        b = a;
        a = temporary1.wrapping_add(temporary2);
    }
    for (state, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *state = state.wrapping_add(value);
    }
}

/// #️⃣ Computes canonical lowercase SHA-256 hex for a complete byte slice.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex_lower(&Sha256::digest(bytes))
}

/// 🔡 Encodes bytes as lowercase hexadecimal without a formatting dependency.
pub fn hex_lower(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    output
}
//#endregion 🔐️Sha256

//#region 🔑️HmacSha256
const HMAC_BLOCK_BYTES: usize = 64;

/// 🔑️ One HMAC-SHA256 key (RFC 2104), keyed once: the SHA-256 states after absorbing the inner and
/// outer pads. Every MAC under the key starts from them, so a MAC costs the message's compressions
/// plus one; a 32-byte message (a PBKDF2 iteration) costs exactly two.
#[derive(Clone)]
pub struct HmacSha256 {
    inner: [u32; 8],
    outer: [u32; 8],
}

impl HmacSha256 {
    /// 🗝️ Keys the MAC; a key longer than one block is hashed first.
    pub fn new(key: &[u8]) -> Self {
        let mut block = [0u8; HMAC_BLOCK_BYTES];
        if key.len() > HMAC_BLOCK_BYTES {
            block[..32].copy_from_slice(&Sha256::digest(key));
        } else {
            block[..key.len()].copy_from_slice(key);
        }
        let (mut inner_pad, mut outer_pad) = ([0x36u8; HMAC_BLOCK_BYTES], [0x5cu8; HMAC_BLOCK_BYTES]);
        for index in 0..HMAC_BLOCK_BYTES {
            inner_pad[index] ^= block[index];
            outer_pad[index] ^= block[index];
        }
        let (mut inner, mut outer) = (SHA256_INITIAL, SHA256_INITIAL);
        sha256_compress(&mut inner, &inner_pad);
        sha256_compress(&mut outer, &outer_pad);
        block.fill(0);
        inner_pad.fill(0);
        outer_pad.fill(0);
        Self { inner, outer }
    }

    /// 🧷️ The MAC of one message.
    pub fn mac(&self, message: &[u8]) -> [u8; 32] {
        let mut inner = Sha256 { state: self.inner, buffer: [0; 64], buffer_len: 0, total_len: HMAC_BLOCK_BYTES as u64 };
        inner.update(message);
        self.outer_of(&inner.finalize())
    }

    /// 📨️ The MAC of one 32-byte message in exactly two compressions: both final blocks are the
    /// message or inner digest, the FIPS 180-4 padding and the fixed bit length of pad + 32 bytes.
    pub fn mac32(&self, message: &[u8; 32]) -> [u8; 32] {
        let mut state = self.inner;
        sha256_compress(&mut state, &sha256_last_block_after_pad(message));
        self.outer_of(&sha256_state_bytes(&state))
    }

    fn outer_of(&self, inner_digest: &[u8; 32]) -> [u8; 32] {
        let mut state = self.outer;
        sha256_compress(&mut state, &sha256_last_block_after_pad(inner_digest));
        sha256_state_bytes(&state)
    }
}

fn sha256_last_block_after_pad(message: &[u8; 32]) -> [u8; 64] {
    let mut block = [0u8; 64];
    block[..32].copy_from_slice(message);
    block[32] = 0x80;
    block[56..].copy_from_slice(&(((HMAC_BLOCK_BYTES + 32) * 8) as u64).to_be_bytes());
    block
}

fn sha256_state_bytes(state: &[u32; 8]) -> [u8; 32] {
    let mut digest = [0; 32];
    for (chunk, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        chunk.copy_from_slice(&word.to_be_bytes());
    }
    digest
}

/// ⌨️ HMAC-SHA256 (RFC 2104) of one message under one key.
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    HmacSha256::new(key).mac(message)
}

/// 🖨️ PBKDF2 (RFC 8018 §5.2) with HMAC-SHA256 and one 32-byte output block: the password is keyed
/// once and every further iteration costs two compressions.
pub fn pbkdf2_sha256(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let key = HmacSha256::new(password);
    let mut seed = Vec::with_capacity(salt.len() + 4);
    seed.extend_from_slice(salt);
    seed.extend_from_slice(&1u32.to_be_bytes());
    let mut block = key.mac(&seed);
    let mut accumulator = block;
    for _ in 1..iterations {
        block = key.mac32(&block);
        for (sum, byte) in accumulator.iter_mut().zip(block) {
            *sum ^= byte;
        }
    }
    seed.fill(0);
    accumulator
}
//#endregion 🔑️HmacSha256

//#region 🌳️Blake3
/// 🌳️ Repository-owned BLAKE3 (unkeyed, non-extendable, 32-byte output) — the only mode this
/// codebase ever calls: plain `hash`/`Hasher::update`/`Hasher::finalize`. No keyed hashing, no
/// `derive_key`, no XOF beyond the standard 32-byte root output, since no call site needs them
/// (confirmed by grepping every `blake3::` call across `🧰️framework` before writing this). See
/// <https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf> §2 for the algorithm this
/// mirrors bit-for-bit.
const BLAKE3_IV: [u32; 8] = [0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19];
const BLAKE3_MSG_PERMUTATION: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];
const BLAKE3_BLOCK_LEN: usize = 64;
const BLAKE3_CHUNK_LEN: usize = 1024;
const BLAKE3_CHUNK_START: u32 = 1 << 0;
const BLAKE3_CHUNK_END: u32 = 1 << 1;
const BLAKE3_PARENT: u32 = 1 << 2;
const BLAKE3_ROOT: u32 = 1 << 3;
const BLAKE3_MAX_STACK_DEPTH: usize = 64;

fn blake3_g(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, mx: u32, my: u32) {
    state[a] = state[a].wrapping_add(state[b]).wrapping_add(mx);
    state[d] = (state[d] ^ state[a]).rotate_right(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_right(12);
    state[a] = state[a].wrapping_add(state[b]).wrapping_add(my);
    state[d] = (state[d] ^ state[a]).rotate_right(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_right(7);
}

fn blake3_round(state: &mut [u32; 16], m: &[u32; 16]) {
    blake3_g(state, 0, 4, 8, 12, m[0], m[1]);
    blake3_g(state, 1, 5, 9, 13, m[2], m[3]);
    blake3_g(state, 2, 6, 10, 14, m[4], m[5]);
    blake3_g(state, 3, 7, 11, 15, m[6], m[7]);
    blake3_g(state, 0, 5, 10, 15, m[8], m[9]);
    blake3_g(state, 1, 6, 11, 12, m[10], m[11]);
    blake3_g(state, 2, 7, 8, 13, m[12], m[13]);
    blake3_g(state, 3, 4, 9, 14, m[14], m[15]);
}

fn blake3_permute(m: &mut [u32; 16]) {
    let mut permuted = [0u32; 16];
    for index in 0..16 {
        permuted[index] = m[BLAKE3_MSG_PERMUTATION[index]];
    }
    *m = permuted;
}

fn blake3_compress(chaining_value: &[u32; 8], block_words: &[u32; 16], counter: u64, block_len: u32, flags: u32) -> [u32; 16] {
    let mut state = [
        chaining_value[0],
        chaining_value[1],
        chaining_value[2],
        chaining_value[3],
        chaining_value[4],
        chaining_value[5],
        chaining_value[6],
        chaining_value[7],
        BLAKE3_IV[0],
        BLAKE3_IV[1],
        BLAKE3_IV[2],
        BLAKE3_IV[3],
        counter as u32,
        (counter >> 32) as u32,
        block_len,
        flags,
    ];
    let mut block = *block_words;
    for _ in 0..7 {
        blake3_round(&mut state, &block);
        blake3_permute(&mut block);
    }
    for index in 0..8 {
        state[index] ^= state[index + 8];
        state[index + 8] ^= chaining_value[index];
    }
    state
}

fn blake3_words_from_le_bytes(block: &[u8; BLAKE3_BLOCK_LEN]) -> [u32; 16] {
    let mut words = [0u32; 16];
    for (word, chunk) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_le_bytes(*chunk);
    }
    words
}

struct Blake3Output {
    input_chaining_value: [u32; 8],
    block_words: [u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
}

impl Blake3Output {
    fn chaining_value(&self) -> [u32; 8] {
        let full = blake3_compress(&self.input_chaining_value, &self.block_words, self.counter, self.block_len, self.flags);
        full[..8].try_into().expect("BLAKE3 chaining value width")
    }

    fn root_bytes(&self) -> [u8; 32] {
        let full = blake3_compress(&self.input_chaining_value, &self.block_words, self.counter, self.block_len, self.flags | BLAKE3_ROOT);
        let mut bytes = [0u8; 32];
        for (word, chunk) in full[..8].iter().zip(bytes.chunks_mut(4)) {
            chunk.copy_from_slice(&word.to_le_bytes());
        }
        bytes
    }
}

fn blake3_parent_output(left_child_cv: [u32; 8], right_child_cv: [u32; 8]) -> Blake3Output {
    let mut block_words = [0u32; 16];
    block_words[..8].copy_from_slice(&left_child_cv);
    block_words[8..].copy_from_slice(&right_child_cv);
    Blake3Output { input_chaining_value: BLAKE3_IV, block_words, counter: 0, block_len: BLAKE3_BLOCK_LEN as u32, flags: BLAKE3_PARENT }
}

#[derive(Clone)]
struct Blake3ChunkState {
    chaining_value: [u32; 8],
    chunk_counter: u64,
    block: [u8; BLAKE3_BLOCK_LEN],
    block_len: u8,
    blocks_compressed: u8,
}

impl Blake3ChunkState {
    fn new(chunk_counter: u64) -> Self {
        Self { chaining_value: BLAKE3_IV, chunk_counter, block: [0; BLAKE3_BLOCK_LEN], block_len: 0, blocks_compressed: 0 }
    }

    fn len(&self) -> usize {
        BLAKE3_BLOCK_LEN * self.blocks_compressed as usize + self.block_len as usize
    }

    fn start_flag(&self) -> u32 {
        if self.blocks_compressed == 0 {
            BLAKE3_CHUNK_START
        } else {
            0
        }
    }

    fn update(&mut self, mut input: &[u8]) {
        while !input.is_empty() {
            if self.block_len as usize == BLAKE3_BLOCK_LEN {
                let block_words = blake3_words_from_le_bytes(&self.block);
                let output = blake3_compress(&self.chaining_value, &block_words, self.chunk_counter, BLAKE3_BLOCK_LEN as u32, self.start_flag());
                self.chaining_value.copy_from_slice(&output[..8]);
                self.blocks_compressed += 1;
                self.block = [0; BLAKE3_BLOCK_LEN];
                self.block_len = 0;
            }
            let take = (BLAKE3_BLOCK_LEN - self.block_len as usize).min(input.len());
            self.block[self.block_len as usize..self.block_len as usize + take].copy_from_slice(&input[..take]);
            self.block_len += take as u8;
            input = &input[take..];
        }
    }

    fn output(&self) -> Blake3Output {
        let block_words = blake3_words_from_le_bytes(&self.block);
        Blake3Output { input_chaining_value: self.chaining_value, block_words, counter: self.chunk_counter, block_len: self.block_len as u32, flags: self.start_flag() | BLAKE3_CHUNK_END }
    }
}

/// 🏁️ The 32-byte BLAKE3 digest of a complete input, with a `blake3`-crate-shaped surface
/// (`as_bytes`/`to_hex`) so downstream call sites needed only a crate-path rename.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Hash([u8; 32]);

impl Hash {
    /// 🧱️ Borrows the raw 32-byte digest.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// 🖌️ Renders the digest as lowercase hex.
    pub fn to_hex(&self) -> String {
        hex_lower(&self.0)
    }
}

/// 🍕️ Hashes one complete byte slice with unkeyed BLAKE3.
pub fn hash(bytes: &[u8]) -> Hash {
    let mut hasher = Hasher::new();
    hasher.update(bytes);
    hasher.finalize()
}

/// 🔏️ Incremental unkeyed BLAKE3 hasher — a chunked binary Merkle tree of 1024-byte chunks over
/// 64-byte compression blocks, with a stack of not-yet-merged subtree chaining values so
/// `update` can be called with input of any shape without buffering the whole message.
#[derive(Clone)]
pub struct Hasher {
    chunk_state: Blake3ChunkState,
    cv_stack: [[u32; 8]; BLAKE3_MAX_STACK_DEPTH],
    cv_stack_len: u8,
}

impl Default for Hasher {
    fn default() -> Self {
        Self::new()
    }
}

impl Hasher {
    /// 🪫️ Creates an empty BLAKE3 stream.
    pub fn new() -> Self {
        Self { chunk_state: Blake3ChunkState::new(0), cv_stack: [[0; 8]; BLAKE3_MAX_STACK_DEPTH], cv_stack_len: 0 }
    }

    fn push_stack(&mut self, cv: [u32; 8]) {
        self.cv_stack[self.cv_stack_len as usize] = cv;
        self.cv_stack_len += 1;
    }

    fn pop_stack(&mut self) -> [u32; 8] {
        self.cv_stack_len -= 1;
        self.cv_stack[self.cv_stack_len as usize]
    }

    fn add_chunk_chaining_value(&mut self, mut new_cv: [u32; 8], mut total_chunks: u64) {
        while total_chunks & 1 == 0 {
            let left_child_cv = self.pop_stack();
            new_cv = blake3_parent_output(left_child_cv, new_cv).chaining_value();
            total_chunks >>= 1;
        }
        self.push_stack(new_cv);
    }

    /// 🔄️ Absorbs the next byte segment without retaining caller memory beyond the current chunk.
    pub fn update(&mut self, mut input: &[u8]) -> &mut Self {
        while !input.is_empty() {
            if self.chunk_state.len() == BLAKE3_CHUNK_LEN {
                let chunk_cv = self.chunk_state.output().chaining_value();
                let total_chunks = self.chunk_state.chunk_counter + 1;
                self.add_chunk_chaining_value(chunk_cv, total_chunks);
                self.chunk_state = Blake3ChunkState::new(total_chunks);
            }
            let take = (BLAKE3_CHUNK_LEN - self.chunk_state.len()).min(input.len());
            self.chunk_state.update(&input[..take]);
            input = &input[take..];
        }
        self
    }

    /// 🌊️ Finalizes the stream into the canonical 32-byte digest by folding the chunk stack.
    pub fn finalize(&self) -> Hash {
        let mut output = self.chunk_state.output();
        let mut parent_nodes_remaining = self.cv_stack_len as usize;
        while parent_nodes_remaining > 0 {
            parent_nodes_remaining -= 1;
            output = blake3_parent_output(self.cv_stack[parent_nodes_remaining], output.chaining_value());
        }
        Hash(output.root_bytes())
    }
}
//#endregion 🌳️Blake3

//#region 🔖️Hash
pub fn hash_parts<S: AsRef<[u8]>>(parts: &[S]) -> String {
    let mut hasher = Hasher::new();
    for part in parts {
        hasher.update(part.as_ref());
        hasher.update(b"\x1f");
    }
    hasher.finalize().to_hex()
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    hash(bytes).to_hex()
}

pub fn format_number_for_hash(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_positive() { "inf".into() } else { "-inf".into() };
    }
    if value == 0.0 {
        return "0".into();
    }
    if (value - value.round()).abs() < 1e-9 && value.abs() < 1e15 {
        return format!("{:.0}", value);
    }
    let mut text = format!("{value:.12}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if text == "-0" {
        "0".into()
    } else {
        text
    }
}

pub fn merkle_node(own: &[&str], mut children: Vec<String>) -> String {
    children.sort();
    let mut hasher = Hasher::new();
    for entry in own {
        hasher.update(entry.as_bytes());
        hasher.update(b"\x1f");
    }
    for child in &children {
        hasher.update(child.as_bytes());
        hasher.update(b"\x1f");
    }
    hasher.finalize().to_hex()
}

pub fn merkle_collection(children: Vec<String>) -> String {
    merkle_node(&["RelayCollection"], children)
}
//#endregion 🔖️Hash

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
