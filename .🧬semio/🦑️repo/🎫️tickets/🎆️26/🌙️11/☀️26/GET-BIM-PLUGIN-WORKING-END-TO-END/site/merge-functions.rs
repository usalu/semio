//! 🧬 Merges defined functions of a core wasm module that are equal up to equal callees (coarsest bisimulation), and renumbers the module.
//! usage: merge-functions IN OUT [MAP]; MAP lists per kept function its new index followed by the old indices it stands for.
//! Table slots keep their positions, so function pointers stay distinct; no frame is added or removed.
//! Each merged function is compared byte for byte with its representative after renumbering; index-bearing custom sections and table initializers are refused.
//! After https://webassembly.github.io/spec/core/binary/modules.html, from the energy plugin's `dfe.rs`.
use std::{collections::HashMap, env, fs, hash::{Hash, Hasher}, collections::hash_map::DefaultHasher};
struct R<'a> { b: &'a [u8], k: usize }
impl<'a> R<'a> {
    fn u8(&mut self) -> u8 { let v = self.b[self.k]; self.k += 1; v }
    fn u(&mut self) -> u64 { let (mut v, mut s) = (0u64, 0); loop { let c = self.u8(); v |= ((c & 127) as u64) << s; s += 7; if c & 128 == 0 { return v } } }
    fn skip_leb(&mut self) { while self.u8() & 128 != 0 {} }
    fn n(&mut self, n: usize) { self.k += n }
    fn valtype(&mut self) { let c = self.u8(); if c == 0x63 || c == 0x64 { self.skip_leb() } }
    fn blocktype(&mut self) { let c = self.b[self.k]; if c == 0x40 { self.k += 1 } else if c == 0x63 || c == 0x64 { self.valtype() } else { self.skip_leb() } }
    fn memarg(&mut self) { let a = self.u(); if a & 64 != 0 { self.skip_leb() } self.skip_leb() }
}
fn put(o: &mut Vec<u8>, mut v: u64) { loop { let c = (v & 127) as u8; v >>= 7; if v == 0 { o.push(c); return } o.push(c | 128) } }
fn instrs(r: &mut R, end: usize, refs: &mut Vec<(u32, u32, u32)>, base: usize, expr: bool) {
    let mut depth = 0i64;
    while r.k < end {
        let at = r.k; let op = r.u8();
        match op {
            0x02 | 0x03 | 0x04 | 0x06 => { r.blocktype(); depth += 1 }
            0x1f => { r.blocktype(); let n = r.u(); for _ in 0..n { let k = r.u8(); if k < 2 { r.skip_leb() } r.skip_leb() } depth += 1 }
            0x0b => { if depth == 0 && expr { return } depth -= 1 }
            0x18 => { r.skip_leb(); depth -= 1 }
            0x07 | 0x08 | 0x09 | 0x0c | 0x0d | 0x14 | 0x15 | 0x20..=0x26 | 0xd5 | 0xd6 => r.skip_leb(),
            0x0e => { let n = r.u(); for _ in 0..=n { r.skip_leb() } }
            0x10 | 0x12 | 0xd2 => { let s = r.k; let f = r.u(); refs.push(((s - base) as u32, (r.k - s) as u32, f as u32)) }
            0x11 | 0x13 => { r.skip_leb(); r.skip_leb() }
            0x1c => { let n = r.u(); for _ in 0..n { r.valtype() } }
            0x28..=0x3e => r.memarg(),
            0x3f | 0x40 | 0x41 | 0x42 => r.skip_leb(),
            0x43 => r.n(4), 0x44 => r.n(8),
            0xd0 => r.skip_leb(),
            0xfc => { let s = r.u(); match s { 0..=7 => {} 8 | 10 | 12 | 14 => { r.skip_leb(); r.skip_leb() } 9 | 11 | 13 | 15 | 16 | 17 => r.skip_leb(), _ => panic!("fc {s} at {at}") } }
            0xfd => { let s = r.u(); match s { 0..=11 | 92 | 93 => r.memarg(), 12 | 13 => r.n(16), 21..=34 => r.n(1), 84..=91 => { r.memarg(); r.n(1) } _ => {} } }
            0xfe => { let s = r.u(); if s == 3 { r.n(1) } else { r.memarg() } }
            0x00 | 0x01 | 0x05 | 0x0a | 0x0f | 0x19 | 0x1a | 0x1b | 0x45..=0xc4 | 0xd1 | 0xd3 | 0xd4 => {}
            _ => panic!("opcode {op:#x} at {at}"),
        }
    }
}
fn h128(x: &impl Hash) -> u128 { let mut a = DefaultHasher::new(); 1u8.hash(&mut a); x.hash(&mut a); let mut b = DefaultHasher::new(); 2u8.hash(&mut b); x.hash(&mut b); (a.finish() as u128) << 64 | b.finish() as u128 }
fn main() {
    let a: Vec<String> = env::args().collect(); let b = fs::read(&a[1]).unwrap();
    let mut secs = vec![]; let mut r = R { b: &b, k: 8 };
    while r.k < b.len() { let id = r.u8(); let l = r.u() as usize; secs.push((id, r.k, r.k + l)); r.k += l }
    let (mut nimp, mut types, mut bodies) = (0usize, vec![], vec![]);
    for &(id, s, e) in &secs {
        let mut r = R { b: &b, k: s };
        match id {
            0 => { let l = r.u() as usize; let name = &b[r.k..r.k + l]; assert!(!(name == b"name" || name == b"linking" || name.starts_with(b"reloc.") || name.starts_with(b".debug") || name == b"sourceMappingURL" || name == b"external_debug_info"), "custom section {} holds function indices or code offsets", String::from_utf8_lossy(name)) }
            4 => { if r.u() > 0 { assert_ne!(b[r.k], 0x40, "a table initializer can name functions") } }
            2 => { let n = r.u(); for _ in 0..n { for _ in 0..2 { let l = r.u() as usize; r.n(l) } match r.u8() { 0 => { r.skip_leb(); nimp += 1 } 1 => { r.valtype(); let f = r.u(); r.skip_leb(); if f & 1 == 1 { r.skip_leb() } } 2 => { let f = r.u(); r.skip_leb(); if f & 1 == 1 { r.skip_leb() } } 3 => { r.valtype(); r.n(1) } 4 => { r.n(1); r.skip_leb() } k => panic!("import kind {k}") } } }
            3 => { let n = r.u(); for _ in 0..n { types.push(r.u() as u32) } }
            10 => { let n = r.u(); for _ in 0..n { let l = r.u() as usize; bodies.push((r.k, r.k + l)); r.k += l } assert_eq!(r.k, e) }
            _ => {}
        }
    }
    let nd = bodies.len(); assert_eq!(nd, types.len());
    let (mut refs, mut off) = (vec![], vec![0usize]);
    for &(s, e) in &bodies { let mut r = R { b: &b, k: s }; let n = r.u(); for _ in 0..n { r.skip_leb(); r.valtype() } instrs(&mut r, e, &mut refs, s, false); assert_eq!(r.k, e); off.push(refs.len()) }
    let mut class: Vec<u128> = (0..nimp).map(|i| h128(&("import", i))).collect();
    for i in 0..nd { let (s, e) = bodies[i]; let mut h = (types[i], vec![] as Vec<u128>); let mut p = s; for &(o, l, _) in &refs[off[i]..off[i + 1]] { let q = s + o as usize; h.1.push(h128(&b[p..q].to_vec())); p = q + l as usize } h.1.push(h128(&b[p..e].to_vec())); class.push(h128(&h)) }
    let count = |c: &Vec<u128>| c.iter().collect::<std::collections::HashSet<_>>().len();
    let mut n = count(&class); eprintln!("functions {} imported {nimp}, masked classes {n}", nimp + nd);
    loop { let next: Vec<u128> = (0..nimp + nd).map(|i| if i < nimp { class[i] } else { let j = i - nimp; h128(&(class[i], refs[off[j]..off[j + 1]].iter().map(|x| class[x.2 as usize]).collect::<Vec<_>>())) }).collect(); let m = count(&next); class = next; eprintln!("refined {m}"); if m == n { break } n = m }
    let mut first: HashMap<u128, u32> = HashMap::new(); let mut map = vec![0u32; nimp + nd]; let mut keep = vec![]; let mut next = 0u32;
    for i in 0..nimp + nd { let v = *first.entry(class[i]).or_insert_with(|| { let v = next; next += 1; if i >= nimp { keep.push(i - nimp) } v }); map[i] = v }
    drop(class); drop(first);
    let mut out = b[..8].to_vec();
    let mut section = |id: u8, p: Vec<u8>| { out.push(id); put(&mut out, p.len() as u64); out.extend(p) };
    let patch = |s: usize, e: usize, rf: &[(u32, u32, u32)], o: &mut Vec<u8>| { let mut p = s; for &(at, l, f) in rf { let q = s + at as usize; o.extend(&b[p..q]); put(o, map[f as usize] as u64); p = q + l as usize } o.extend(&b[p..e]) };
    let (mut t, mut u) = (vec![], vec![]);
    for j in 0..nd { let k = keep[map[nimp + j] as usize - nimp]; if k != j { t.clear(); u.clear(); patch(bodies[j].0, bodies[j].1, &refs[off[j]..off[j + 1]], &mut t); patch(bodies[k].0, bodies[k].1, &refs[off[k]..off[k + 1]], &mut u); assert!(types[j] == types[k] && t == u, "function {} is not equal to its representative {}", nimp + j, nimp + k) } }
    eprintln!("verified {} merged functions against their representatives", nd - keep.len());
    for &(id, s, e) in &secs {
        let mut r = R { b: &b, k: s }; let mut p = vec![];
        match id {
            3 => { put(&mut p, keep.len() as u64); for &i in &keep { put(&mut p, types[i] as u64) } }
            10 => { put(&mut p, keep.len() as u64); let mut t = vec![]; for &i in &keep { t.clear(); let (s, e) = bodies[i]; patch(s, e, &refs[off[i]..off[i + 1]], &mut t); put(&mut p, t.len() as u64); p.extend(&t) } }
            6 => { let mut rf = vec![]; let n = r.u(); for _ in 0..n { r.valtype(); r.n(1); instrs(&mut r, e, &mut rf, s, true) } patch(s, e, &rf, &mut p) }
            7 => { let n = r.u(); put(&mut p, n); for _ in 0..n { let q = r.k; let l = r.u() as usize; r.n(l); let k = r.u8(); p.extend(&b[q..r.k]); let x = r.u(); put(&mut p, if k == 0 { map[x as usize] as u64 } else { x }) } }
            8 => put(&mut p, map[r.u() as usize] as u64),
            9 => { let mut rf = vec![]; let n = r.u(); for _ in 0..n { let f = r.u(); if f & 1 == 0 { if f & 2 != 0 { r.skip_leb() } instrs(&mut r, e, &mut rf, s, true) } if f & 3 != 0 { if f & 4 == 0 { r.n(1) } else { r.valtype() } } let c = r.u(); for _ in 0..c { if f & 4 == 0 { let q = r.k; let x = r.u(); rf.push(((q - s) as u32, (r.k - q) as u32, x as u32)) } else { instrs(&mut r, e, &mut rf, s, true) } } } assert_eq!(r.k, e); patch(s, e, &rf, &mut p) }
            _ => p.extend(&b[s..e]),
        }
        section(id, p)
    }
    eprintln!("kept {} of {nd} functions, {} -> {} MB", keep.len(), b.len() / 1_000_000, out.len() / 1_000_000);
    fs::write(&a[2], out).unwrap();
    if let Some(path) = a.get(3) {
        let mut members = vec![vec![] as Vec<usize>; nimp + keep.len()];
        for (old, &new) in map.iter().enumerate() { members[new as usize].push(old) }
        fs::write(path, members.iter().enumerate().map(|(new, old)| format!("{new}\t{}\n", old.iter().map(usize::to_string).collect::<Vec<_>>().join(" "))).collect::<String>()).unwrap()
    }
}
