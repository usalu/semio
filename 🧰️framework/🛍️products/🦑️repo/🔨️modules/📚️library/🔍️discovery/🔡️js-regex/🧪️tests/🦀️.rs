//! 🧪️ Language-agnostic vectors produced by V8 (`RegExp`, `matchAll`, `split`) over hand-written constructs, every regex literal of the discovery TypeScript,
//! generated glob expressions and every `slugPattern` of the real taxonomy, replayed against the Rust engine; plus stack and speed guards.
//! @see ../🧫️fixtures/🔣️.json

use super::Regex;
use serde_json::Value;
use std::time::Instant;

fn fixture() -> Value { serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧫️fixtures/🔣️.json")).unwrap()).unwrap() }

fn utf16(text: &str, byte: usize) -> usize { text[..byte].encode_utf16().count() }

fn check(case: &Value, inputs: &[Value], limit: usize) -> Result<(), String> {
    let (pattern, flags) = (case["pattern"].as_str().unwrap(), case["flags"].as_str().unwrap());
    let haystack = case["input"].as_str().or_else(|| case["inputIndex"].as_u64().and_then(|at| inputs[at as usize].as_str())).unwrap();
    let compiled = Regex::new(pattern, flags);
    if case["error"].as_bool() == Some(true) { return if compiled.is_err() { Ok(()) } else { Err("expected a syntax error".to_owned()) }; }
    let regex = compiled.map_err(|error| format!("compile failed: {error}"))?;
    let found = regex.find_iter(haystack);
    let expected = case["matchCount"].as_u64().unwrap() as usize;
    if found.len() != expected { return Err(format!("match count {} != {expected}", found.len())); }
    for (row, want) in found.iter().zip(case["matches"].as_array().unwrap()).take(limit) {
        let ok = row.text(haystack) == want["text"].as_str().unwrap() && utf16(haystack, row.start) as u64 == want["index"].as_u64().unwrap()
            && want["groups"].as_array().unwrap().iter().enumerate().all(|(at, group)| row.group(haystack, at + 1) == group.as_str());
        if !ok { return Err(format!("match {:?} {:?} differs from {want}", row.text(haystack), row.groups)); }
    }
    if let Some(split) = case.get("split").and_then(Value::as_array) {
        let want: Vec<&str> = split.iter().map(|part| part.as_str().unwrap_or("")).collect();
        if regex.split(haystack) != want { return Err(format!("split {:?} != {want:?}", regex.split(haystack))); }
    }
    Ok(())
}

#[test]
fn engine_agrees_with_v8_on_every_vector() {
    let fixture = fixture();
    let inputs = fixture["inputs"].as_array().unwrap();
    let limit = fixture["limit"].as_u64().unwrap() as usize;
    let cases = fixture["cases"].as_array().unwrap();
    assert!(cases.iter().filter(|case| case["matchCount"].as_u64().unwrap_or(0) > 0).count() > 1000 && cases.iter().filter(|case| case["error"].as_bool() == Some(true)).count() > 15);
    let failures: Vec<String> = cases.iter().filter_map(|case| check(case, inputs, limit).err().map(|why| format!("/{}/{} on {:?}: {why}", case["pattern"].as_str().unwrap(), case["flags"].as_str().unwrap(), case["input"].as_str().map(|text| text.chars().take(40).collect::<String>()))))
        .collect();
    assert!(failures.is_empty(), "{} of {} vectors differ; first: {:#?}", failures.len(), cases.len(), &failures[..failures.len().min(12)]);
}

#[test]
fn replace_and_sticky_helpers_follow_javascript() {
    let regex = Regex::new("a(b)?", "").unwrap();
    assert_eq!(regex.replace_all("xabyaz", &mut |found| format!("<{}>", found.group("xabyaz", 0).unwrap_or(""))), "x<ab>y<a>z".replace("<ab>", "<ab>"));
    assert_eq!(regex.replace_first("aa", &mut |_| "-".to_owned()), "-a");
    assert!(regex.match_at("xa", 0).is_none() && regex.match_at("xa", 1).is_some());
    assert!(Regex::new("a", "z").is_err());
}

#[test]
fn long_inputs_neither_overflow_the_stack_nor_crawl() {
    let big = "export const value = (a: number) => { return a + 1; };\n".repeat(40_000);
    for (pattern, flags) in [("[\\s\\S]*?x", ""), ("[^;]+", ""), ("(?:a|b|[^;])*;", ""), ("\\bimport\\s*[\\s\\S]*?\\s*from\\s*[\"'][\\s\\S]*?[\"'](?:\\s*with\\s*\\{[^{}]*\\})?\\s*;?", "u"), ("^(?:\\s*(?:export|const)\\s+)+", "mu"), ("\\b(?:export\\s+)?(?:declare\\s+)?(?:interface|type)\\s+[A-Za-z_$][\\w$]*", "u")] {
        let regex = Regex::new(pattern, flags).unwrap();
        let started = Instant::now();
        let _ = regex.find_iter(&big[..big.len().min(300_000)]);
        let _ = regex.find_at(&big, 0);
        assert!(started.elapsed().as_secs() < 20, "/{pattern}/ too slow: {:?}", started.elapsed());
    }
    assert_eq!(Regex::new("[^;]+", "").unwrap().find_at(&big, 0).unwrap().end, "export const value = (a: number) => { return a + 1".len());
    let two_megabytes = "x".repeat(2_000_000);
    assert_eq!(Regex::new("(?:x|y)*", "").unwrap().find_at(&two_megabytes, 0).unwrap().end, 2_000_000);
    assert_eq!(Regex::new("[\\s\\S]*?$", "").unwrap().find_at(&two_megabytes, 0).unwrap().end, 2_000_000);
}
