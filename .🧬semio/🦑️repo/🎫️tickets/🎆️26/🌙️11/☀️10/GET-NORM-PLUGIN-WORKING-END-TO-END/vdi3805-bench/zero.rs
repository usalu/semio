//! 🕳️ Zero test: clears one entry at a time in every example and data set and lists the rows that do not get worse although they changed.
#[path = "assets_gen.rs"]
mod g;
use semio_framework_value::*;
use semio_s_artifact_norm_vdi3805_inferences::*;
use semio_s_artifact_norm_vdi3805_model::*;
use semio_s_plugin_norm_compliance::CheckStatus;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone)]
enum Step { Key(String), At(usize) }
fn leaves(v: &DslValue, p: &mut Vec<Step>, out: &mut Vec<(Vec<Step>, DslValue)>) {
    match v {
        DslValue::Object(e) => { if !p.is_empty() { out.push((p.clone(), DslValue::Null)); } for (k, v) in e { p.push(Step::Key(k.clone())); leaves(v, p, out); p.pop(); } }
        DslValue::Array(a) => { if !a.is_empty() { out.push((p.clone(), DslValue::Array(vec![]))); } for (i, v) in a.iter().enumerate() { p.push(Step::At(i)); leaves(v, p, out); p.pop(); } }
        DslValue::Number(n) if n.as_f64() != 0.0 => out.push((p.clone(), match n { Number::Float(_) => DslValue::float(0.0), _ => DslValue::uint(0) })),
        DslValue::String(s) if !s.is_empty() => { out.push((p.clone(), DslValue::String(String::new()))); out.push((p.clone(), DslValue::Null)); if s.parse::<f64>().is_ok() { out.push((p.clone(), DslValue::String("0".into()))); } }
        _ => {}
    }
}
fn set(v: &mut DslValue, p: &[Step], n: &DslValue) {
    let Some(s) = p.first() else { *v = n.clone(); return };
    match (s, v) { (Step::Key(k), DslValue::Object(e)) => set(&mut e.iter_mut().find(|(n, _)| n == k).unwrap().1, &p[1..], n), (Step::At(i), DslValue::Array(a)) => set(&mut a[*i], &p[1..], n), _ => {} }
}
fn rank(s: CheckStatus) -> u8 { match s { CheckStatus::Fail => 3, CheckStatus::UnverifiedBasis => 2, _ => 0 } }
type Row = (CheckStatus, String, String);
fn rows(d: &Vdi3805Snapshot) -> BTreeMap<String, Row> { evaluate(d).checks.iter().map(|c| (c.id.clone(), (c.status, format!("{:?}", c.utilization), c.explanation.en.clone()))).collect() }
fn main() {
    let mut docs: Vec<(String, DslValue)> = g::assets().into_iter().map(|(n, t)| (n.to_string(), t)).collect();
    for s in [2u16, 3, 4, 5, 6, 7, 11, 14, 17, 18, 19, 20, 22, 23, 26, 29, 32, 99, 100] { docs.push((format!("data-{s}"), conforming_blatt_dataset(s).to_value())); }
    let mut found: BTreeMap<(String, String, String, String), (usize, bool, String, String)> = BTreeMap::new();
    let mut tried = 0; let mut unread: BTreeMap<String, (usize, String)> = BTreeMap::new(); let mut read: BTreeSet<String> = BTreeSet::new();
    for (name, tree) in &docs {
        let Ok(doc) = Vdi3805Snapshot::from_value(tree.clone()) else { println!("UNDECODED {name}"); continue };
        let base = rows(&doc);
        let mut ids: BTreeSet<String> = doc.curves.keys().cloned().chain(doc.geometry.keys().cloned()).collect();
        for p in &doc.catalog.products { ids.insert(p.id.as_str().to_string()); }
        let mut ids: Vec<_> = ids.into_iter().filter(|i| !i.is_empty()).collect(); ids.sort_by_key(|i| std::cmp::Reverse(i.len()));
        let gen = |k: &str| { let mut k = k.to_string(); for i in &ids { k = k.replace(i.as_str(), "@"); } k.split('.').map(|s| if s.parse::<u32>().is_ok() && s.len() < 3 { "#" } else { s }).collect::<Vec<_>>().join(".") };
        let mut all = vec![]; leaves(tree, &mut vec![], &mut all);
        for (p, n) in all {
            let mut t = tree.clone(); set(&mut t, &p, &n);
            let Ok(d) = Vdi3805Snapshot::from_value(t) else { continue };
            tried += 1;
            let Ok(now) = std::panic::catch_unwind(|| rows(&d)) else { println!("PANIC {name}"); continue };
            let worse = now.iter().any(|(k, v)| base.get(k).map_or(rank(v.0) >= 2, |b| rank(v.0) > rank(b.0)));
            let field = p.iter().map(|s| match s { Step::Key(k) if ids.contains(k) => "@".into(), Step::Key(k) => k.clone(), Step::At(i) => if p.len() > 1 && matches!(&p[p.len() - 2], Step::Key(f) if f == "fields") { i.to_string() } else { "[]".into() } }).collect::<Vec<_>>().join(".");
            let val = match &n { DslValue::Null => "null", DslValue::Array(_) => "[]", DslValue::String(s) if s.is_empty() => "\"\"", DslValue::String(_) => "\"0\"", _ => "0" };
            if now == base { unread.entry(format!("{field}={val}")).or_insert((0, name.clone())).0 += 1; } else { read.insert(format!("{field}={val}")); }
            for (k, b) in &base {
                let (kind, text) = match now.get(k) {
                    None => (format!("{:?}->gone", b.0), String::new()),
                    Some(v) if v == b || rank(v.0) > rank(b.0) => continue,
                    Some(v) => (format!("{:?}->{:?}", b.0, v.0), v.2.clone()),
                };
                let e = found.entry((gen(k), format!("{field}={val}"), kind, String::new())).or_insert((0, true, name.clone(), text));
                e.0 += 1; e.1 &= worse;
                if !worse && e.2.starts_with(|_: char| true) && !e.3.starts_with('!') { e.2 = name.clone(); e.3 = format!("!{}", e.3); }
            }
        }
    }
    println!("tried {tried}");
    for (f, (n, d)) in &unread { println!("UNREAD\t{f}\t{n}\t{d}\t{}", if read.contains(f) { "elsewhere read" } else { "never" }); }
    for ((k, f, kind, _), (n, noted, doc, text)) in &found { println!("{}\t{k}\t{f}\t{kind}\t{n}\t{doc}\t{}", if *noted { "noted" } else { "SILENT" }, text.replace('\n', " ")); }
}
