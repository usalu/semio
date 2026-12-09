//! 🔑️ X25519 (RFC 7748) on 16 limbs of 16 bits, and the Ed25519 → X25519 key conversion of the fleet identity.
//!
//! @see https://www.rfc-editor.org/rfc/rfc7748

use semio_framework_repo_fleet_identity::primitives::sha512;

type Field = [i64; 16];

const K121665: Field = [0xdb41, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

fn carry(value: &mut Field) {
    for index in 0..16 {
        value[index] += 1 << 16;
        let high = value[index] >> 16;
        if index < 15 { value[index + 1] += high - 1; } else { value[0] += 38 * (high - 1); }
        value[index] -= high << 16;
    }
}

fn select(left: &mut Field, right: &mut Field, bit: i64) {
    let mask = !(bit - 1);
    for index in 0..16 {
        let swap = mask & (left[index] ^ right[index]);
        left[index] ^= swap;
        right[index] ^= swap;
    }
}

fn pack(value: &Field) -> [u8; 32] {
    let mut work = *value;
    for _ in 0..3 { carry(&mut work); }
    for _ in 0..2 {
        let mut minus = [0i64; 16];
        minus[0] = work[0] - 0xffed;
        for index in 1..15 {
            minus[index] = work[index] - 0xffff - ((minus[index - 1] >> 16) & 1);
            minus[index - 1] &= 0xffff;
        }
        minus[15] = work[15] - 0x7fff - ((minus[14] >> 16) & 1);
        let borrow = (minus[15] >> 16) & 1;
        minus[14] &= 0xffff;
        select(&mut work, &mut minus, 1 - borrow);
    }
    let mut out = [0u8; 32];
    for index in 0..16 {
        out[2 * index] = (work[index] & 0xff) as u8;
        out[2 * index + 1] = (work[index] >> 8) as u8;
    }
    out
}

fn unpack(bytes: &[u8; 32]) -> Field {
    let mut out = [0i64; 16];
    for index in 0..16 { out[index] = i64::from(bytes[2 * index]) + (i64::from(bytes[2 * index + 1]) << 8); }
    out[15] &= 0x7fff;
    out
}

fn add(left: &Field, right: &Field) -> Field { std::array::from_fn(|index| left[index] + right[index]) }

fn sub(left: &Field, right: &Field) -> Field { std::array::from_fn(|index| left[index] - right[index]) }

fn mul(left: &Field, right: &Field) -> Field {
    let mut product = [0i64; 31];
    for first in 0..16 { for second in 0..16 { product[first + second] += left[first] * right[second]; } }
    for index in 0..15 { product[index] += 38 * product[index + 16]; }
    let mut out: Field = std::array::from_fn(|index| product[index]);
    carry(&mut out);
    carry(&mut out);
    out
}

fn invert(value: &Field) -> Field {
    let mut result = *value;
    for exponent in (0..=253).rev() {
        result = mul(&result, &result);
        if exponent != 2 && exponent != 4 { result = mul(&result, value); }
    }
    result
}

/// 🔑️ `scalar · point` on Curve25519; the scalar is clamped as RFC 7748 asks.
pub fn scalar_mult(scalar: &[u8; 32], point: &[u8; 32]) -> [u8; 32] {
    let mut clamped = *scalar;
    clamped[0] &= 248;
    clamped[31] = (clamped[31] & 127) | 64;
    let x = unpack(point);
    let (mut a, mut b, mut c, mut d): (Field, Field, Field, Field) = ([0; 16], x, [0; 16], [0; 16]);
    a[0] = 1;
    d[0] = 1;
    for index in (0..=254).rev() {
        let bit = i64::from((clamped[index >> 3] >> (index & 7)) & 1);
        select(&mut a, &mut b, bit);
        select(&mut c, &mut d, bit);
        let mut e = add(&a, &c);
        a = sub(&a, &c);
        c = add(&b, &d);
        b = sub(&b, &d);
        d = mul(&e, &e);
        let f = mul(&a, &a);
        a = mul(&c, &a);
        c = mul(&b, &e);
        e = add(&a, &c);
        a = sub(&a, &c);
        b = mul(&a, &a);
        c = sub(&d, &f);
        a = mul(&c, &K121665);
        a = add(&a, &d);
        c = mul(&c, &a);
        a = mul(&d, &f);
        d = mul(&b, &x);
        b = mul(&e, &e);
        select(&mut a, &mut b, bit);
        select(&mut c, &mut d, bit);
    }
    pack(&mul(&a, &invert(&c)))
}

/// 🔑️ The X25519 public key of a private scalar (the base point is u = 9).
pub fn public_key(scalar: &[u8; 32]) -> [u8; 32] {
    let mut base = [0u8; 32];
    base[0] = 9;
    scalar_mult(scalar, &base)
}

/// 🔑️ The X25519 public key that belongs to an Ed25519 public key: u = (1 + y) / (1 - y); `None` when y = 1.
pub fn from_ed25519_public(ed25519: &[u8; 32]) -> Option<[u8; 32]> {
    let mut raw = *ed25519;
    raw[31] &= 127;
    let y = unpack(&raw);
    let mut one = [0i64; 16];
    one[0] = 1;
    let denominator = sub(&one, &y);
    if pack(&denominator) == [0u8; 32] { return None; }
    Some(pack(&mul(&add(&one, &y), &invert(&denominator))))
}

/// 🗝️ The X25519 private scalar of an Ed25519 seed: the clamped first half of its SHA-512.
pub fn from_ed25519_seed(seed: &[u8; 32]) -> [u8; 32] {
    let digest = sha512(seed);
    let mut scalar = [0u8; 32];
    scalar.copy_from_slice(&digest[..32]);
    scalar[0] &= 248;
    scalar[31] = (scalar[31] & 127) | 64;
    scalar
}
