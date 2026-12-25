//! 🎲️ Seeded xoshiro256** (Blackman and Vigna), identical on every platform.

/// 🪜️ SplitMix64, used to spread a seed over the state.
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    /// ➡️ Next mixed word.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// 🎰️ The generator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    s: [u64; 4],
}

impl Rng {
    /// 🌱️ State spread from one seed.
    pub fn from_seed(seed: u64) -> Self {
        let mut mix = SplitMix64(seed);
        Self { s: [mix.next_u64(), mix.next_u64(), mix.next_u64(), mix.next_u64()] }
    }

    /// 💾️ The full state.
    pub fn state(&self) -> [u64; 4] {
        self.s
    }

    /// 📖️ Resumes from [`Self::state`].
    pub fn from_state(s: [u64; 4]) -> Self {
        Self { s }
    }

    /// ⏭️ Next raw word.
    pub fn next_u64(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    /// 🎯️ Uniform in `[0, 1)`.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// 🔢️ Uniform in `[low, high)` without modulo bias; `low` when the range is empty.
    pub fn next_range(&mut self, low: u64, high: u64) -> u64 {
        let range = high.saturating_sub(low);
        if range == 0 {
            return low;
        }
        let limit = u64::MAX - u64::MAX % range;
        loop {
            let draw = self.next_u64();
            if draw < limit {
                return low + draw % range;
            }
        }
    }

    /// 🔀️ Fisher-Yates shuffle.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.next_range(0, i as u64 + 1) as usize);
        }
    }
}
