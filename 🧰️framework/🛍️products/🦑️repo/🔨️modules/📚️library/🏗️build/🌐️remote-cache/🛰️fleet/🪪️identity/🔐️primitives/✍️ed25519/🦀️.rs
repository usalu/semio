//! ✍️ Ed25519 signatures (RFC 8032) on the field arithmetic of 16 limbs of 16 bits, the construction of the public TweetNaCl design; checked against `node:crypto`.

use super::sha512;

type Field = [i64; 16];

const ZERO: Field = [0; 16];
const ONE: Field = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const D: Field = [0x78a3, 0x1359, 0x4dca, 0x75eb, 0xd8ab, 0x4141, 0x0a4d, 0x0070, 0xe898, 0x7779, 0x4079, 0x8cc7, 0xfe73, 0x2b6f, 0x6cee, 0x5203];
const I: Field = [0xa0b0, 0x4a0e, 0x1b27, 0xc4ee, 0xe478, 0xad2f, 0x1806, 0x2f43, 0xd7a7, 0x3dfb, 0x0099, 0x2b4d, 0xdf0b, 0x4fc1, 0x2480, 0x2b83];
const D2: Field = [0xf159, 0x26b2, 0x9b94, 0xebd6, 0xb156, 0x8283, 0x149a, 0x00e0, 0xd130, 0xeef3, 0x80f2, 0x198e, 0xfce7, 0x56df, 0xd9dc, 0x2406];
const X: Field = [0xd51a, 0x8f25, 0x2d60, 0xc956, 0xa7b2, 0x9525, 0xc760, 0x692c, 0xdc5c, 0xfdd6, 0xe231, 0xc0a4, 0x53fe, 0xcd6e, 0x36d3, 0x2169];
const Y: Field = [0x6658, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666];
const L: [i64; 32] = [0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10];

fn carry(o: &mut Field) {
    for index in 0..16 {
        o[index] += 1 << 16;
        let c = o[index] >> 16;
        let next = (index + 1) * usize::from(index < 15);
        o[next] += c - 1 + 37 * (c - 1) * i64::from(index == 15);
        o[index] -= c << 16;
    }
}

fn select(p: &mut Field, q: &mut Field, bit: i64) {
    let mask = !(bit - 1);
    for index in 0..16 {
        let t = mask & (p[index] ^ q[index]);
        p[index] ^= t;
        q[index] ^= t;
    }
}

fn pack(n: &Field) -> [u8; 32] {
    let mut t = *n;
    for _ in 0..3 { carry(&mut t); }
    let mut m = ZERO;
    for _ in 0..2 {
        m[0] = t[0] - 0xffed;
        for index in 1..15 {
            m[index] = t[index] - 0xffff - ((m[index - 1] >> 16) & 1);
            m[index - 1] &= 0xffff;
        }
        m[15] = t[15] - 0x7fff - ((m[14] >> 16) & 1);
        let bit = (m[15] >> 16) & 1;
        m[14] &= 0xffff;
        select(&mut t, &mut m, 1 - bit);
    }
    let mut out = [0u8; 32];
    for index in 0..16 {
        out[2 * index] = (t[index] & 0xff) as u8;
        out[2 * index + 1] = (t[index] >> 8) as u8;
    }
    out
}

fn add(a: &Field, b: &Field) -> Field { std::array::from_fn(|index| a[index] + b[index]) }

fn sub(a: &Field, b: &Field) -> Field { std::array::from_fn(|index| a[index] - b[index]) }

fn mul(a: &Field, b: &Field) -> Field {
    let mut t = [0i64; 31];
    for i in 0..16 { for j in 0..16 { t[i + j] += a[i] * b[j]; } }
    for i in 0..15 { t[i] += 38 * t[i + 16]; }
    let mut o: Field = std::array::from_fn(|index| t[index]);
    carry(&mut o);
    carry(&mut o);
    o
}

fn invert(i: &Field) -> Field {
    let mut c = *i;
    for a in (0..=253).rev() {
        c = mul(&c, &c);
        if a != 2 && a != 4 { c = mul(&c, i); }
    }
    c
}

type Point = [Field; 4];

fn add_points(p: &mut Point, q: &Point) {
    let a = mul(&sub(&p[1], &p[0]), &sub(&q[1], &q[0]));
    let b = mul(&add(&p[0], &p[1]), &add(&q[0], &q[1]));
    let c = mul(&mul(&p[3], &q[3]), &D2);
    let d = mul(&p[2], &q[2]);
    let d = add(&d, &d);
    let (e, f, g, h) = (sub(&b, &a), sub(&d, &c), add(&d, &c), add(&b, &a));
    p[0] = mul(&e, &f);
    p[1] = mul(&h, &g);
    p[2] = mul(&g, &f);
    p[3] = mul(&e, &h);
}

fn swap(p: &mut Point, q: &mut Point, bit: i64) { for index in 0..4 { select(&mut p[index], &mut q[index], bit); } }

fn point_bytes(p: &Point) -> [u8; 32] {
    let zi = invert(&p[2]);
    let (tx, ty) = (mul(&p[0], &zi), mul(&p[1], &zi));
    let mut out = pack(&ty);
    out[31] ^= (pack(&tx)[0] & 1) << 7;
    out
}

fn scalar_mult(q: &mut Point, scalar: &[u8; 32]) -> Point {
    let mut p: Point = [ZERO, ONE, ONE, ZERO];
    for index in (0..=255).rev() {
        let bit = i64::from((scalar[index / 8] >> (index & 7)) & 1);
        swap(&mut p, q, bit);
        let copy = p;
        add_points(q, &copy);
        let copy = p;
        add_points(&mut p, &copy);
        swap(&mut p, q, bit);
    }
    p
}

fn scalar_base(scalar: &[u8; 32]) -> Point {
    let mut q: Point = [X, Y, ONE, mul(&X, &Y)];
    scalar_mult(&mut q, scalar)
}

fn reduce_mod_l(x: &mut [i64; 64]) -> [u8; 32] {
    for i in (32..=63).rev() {
        let mut carry = 0;
        for j in i - 32..i - 12 {
            x[j] += carry - 16 * x[i] * L[j - (i - 32)];
            carry = (x[j] + 128) >> 8;
            x[j] -= carry << 8;
        }
        x[i - 12] += carry;
        x[i] = 0;
    }
    let mut carry = 0;
    for j in 0..32 {
        x[j] += carry - (x[31] >> 4) * L[j];
        carry = x[j] >> 8;
        x[j] &= 255;
    }
    for j in 0..32 { x[j] -= carry * L[j]; }
    let mut out = [0u8; 32];
    for i in 0..32 {
        x[i + 1] += x[i] >> 8;
        out[i] = (x[i] & 255) as u8;
    }
    out
}

fn reduce(hash: &[u8; 64]) -> [u8; 32] {
    let mut x = [0i64; 64];
    for index in 0..64 { x[index] = i64::from(hash[index]); }
    reduce_mod_l(&mut x)
}

/// 🔑️ The public key of a 32-byte seed.
pub fn public_key(seed: &[u8; 32]) -> [u8; 32] {
    let mut d = [0u8; 32];
    d.copy_from_slice(&sha512(seed)[..32]);
    d[0] &= 248;
    d[31] &= 127;
    d[31] |= 64;
    point_bytes(&scalar_base(&d))
}

/// ✍️ The 64-byte signature of a message under a 32-byte seed (deterministic, as `node:crypto` signs).
pub fn sign(seed: &[u8; 32], message: &[u8]) -> [u8; 64] {
    let digest = sha512(seed);
    let mut d = [0u8; 32];
    d.copy_from_slice(&digest[..32]);
    d[0] &= 248;
    d[31] &= 127;
    d[31] |= 64;
    let public = point_bytes(&scalar_base(&d));
    let mut prefixed = digest[32..].to_vec();
    prefixed.extend_from_slice(message);
    let r = reduce(&sha512(&prefixed));
    let commitment = point_bytes(&scalar_base(&r));
    let mut challenge = commitment.to_vec();
    challenge.extend_from_slice(&public);
    challenge.extend_from_slice(message);
    let h = reduce(&sha512(&challenge));
    let mut x = [0i64; 64];
    for index in 0..32 { x[index] = i64::from(r[index]); }
    for i in 0..32 { for j in 0..32 { x[i + j] += i64::from(h[i]) * i64::from(d[j]); } }
    let mut out = [0u8; 64];
    out[..32].copy_from_slice(&commitment);
    out[32..].copy_from_slice(&reduce_mod_l(&mut x));
    out
}

fn unpack(bytes: &[u8; 32]) -> Field {
    let mut out = ZERO;
    for index in 0..16 { out[index] = i64::from(bytes[2 * index]) + (i64::from(bytes[2 * index + 1]) << 8); }
    out[15] &= 0x7fff;
    out
}

fn power_2523(i: &Field) -> Field {
    let mut c = *i;
    for a in (0..=250).rev() {
        c = mul(&c, &c);
        if a != 1 { c = mul(&c, i); }
    }
    c
}

fn unpack_negated(public: &[u8; 32]) -> Option<Point> {
    let y = unpack(public);
    let squared = mul(&y, &y);
    let num = sub(&squared, &ONE);
    let den = add(&ONE, &mul(&squared, &D));
    let den2 = mul(&den, &den);
    let den6 = mul(&mul(&den2, &den2), &den2);
    let mut t = mul(&mul(&den6, &num), &den);
    t = power_2523(&t);
    t = mul(&mul(&mul(&t, &num), &den), &den);
    let mut x = mul(&t, &den);
    if pack(&mul(&mul(&x, &x), &den)) != pack(&num) { x = mul(&x, &I); }
    if pack(&mul(&mul(&x, &x), &den)) != pack(&num) { return None; }
    if pack(&x)[0] & 1 == public[31] >> 7 { x = sub(&ZERO, &x); }
    let t = mul(&x, &y);
    Some([x, y, ONE, t])
}

/// 🔎️ Whether a signature of a message verifies under a public key (RFC 8032, as `node:crypto` verifies).
pub fn verify(public: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> bool {
    let Some(mut negated) = unpack_negated(public) else { return false };
    let mut challenge = signature[..32].to_vec();
    challenge.extend_from_slice(public);
    challenge.extend_from_slice(message);
    let h = reduce(&sha512(&challenge));
    let mut point = scalar_mult(&mut negated, &h);
    let mut s = [0u8; 32];
    s.copy_from_slice(&signature[32..]);
    add_points(&mut point, &scalar_base(&s));
    point_bytes(&point)[..] == signature[..32]
}
