//! 🧮️ Fixed point helpers: exact division, square root, a power without the platform `pow`, and the noise hash.

pub(crate) const ONE: i64 = 1 << 24;
pub(crate) const FULL: i64 = 65_025;

pub(crate) fn floor_div(a: i64, b: i64) -> i64 {
    a.div_euclid(b)
}

pub(crate) fn round_div(a: i64, b: i64) -> i64 {
    (2 * a + b).div_euclid(2 * b)
}

pub(crate) fn luma(r: u8, g: u8, b: u8) -> i64 {
    2126 * i64::from(r) + 7152 * i64::from(g) + 722 * i64::from(b)
}

pub(crate) fn root(n: i64) -> i64 {
    let mut r = (n as f64).sqrt() as i64;
    while r * r > n {
        r -= 1;
    }
    while (r + 1) * (r + 1) <= n {
        r += 1;
    }
    r
}

fn log2q(value: i64) -> i64 {
    let exponent = 63 - i64::from(value.leading_zeros());
    let mut mantissa = value << (24 - exponent);
    let mut fraction = 0;
    for _ in 0..24 {
        mantissa = mantissa * mantissa / ONE;
        fraction *= 2;
        if mantissa >= 2 * ONE {
            mantissa /= 2;
            fraction += 1;
        }
    }
    exponent * ONE + fraction
}

/// 🔢️ `(n / d) ^ (num / den)` in units of `2^-24`, for `0 <= n <= d <= 65535`.
pub fn pow_q(n: i64, d: i64, num: i64, den: i64) -> i64 {
    if n == 0 {
        return 0;
    }
    let exponent = floor_div((log2q(n) - log2q(d)) * num, den);
    let shift = floor_div(exponent, ONE);
    let fraction = exponent - shift * ONE;
    let mut factor = root(2 * ONE * ONE);
    let mut value = ONE;
    for bit in 0..24 {
        if (fraction >> (23 - bit)) & 1 == 1 {
            value = value * factor / ONE;
        }
        factor = root(factor * ONE);
    }
    if shift == 0 {
        value
    } else if -shift > 25 {
        0
    } else {
        round_div(value, 1 << -shift)
    }
}

fn mix(mut h: u32) -> u32 {
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
    h = (h ^ (h >> 15)).wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}

/// 🎲️ The 32 random bits of one channel of one pixel: a pure function of seed and position.
pub fn noise_bits(seed: u32, x: u32, y: u32, channel: u32) -> u32 {
    let column = mix(seed ^ x.wrapping_mul(0x9e37_79b1));
    let row = mix(column ^ y.wrapping_mul(0x85eb_ca77));
    mix(row ^ channel.wrapping_mul(0xc2b2_ae3d))
}
