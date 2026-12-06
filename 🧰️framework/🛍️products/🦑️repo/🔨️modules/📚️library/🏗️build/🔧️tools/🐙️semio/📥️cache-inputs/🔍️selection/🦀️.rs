//! 🔍️ Selects ordered cache inputs from one held scheduler inventory.

use semio_framework_hash::hex_lower;
use semio_framework_process_stdio::{WorkerInput, WorkerOutput};
use semio_framework_repo_workspace::Pattern;
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("cache selection schema"));

fn policy() -> &'static Value { &SCHEMA["definitions"]["Port"]["const"] }
fn limit(key: &str) -> usize { policy()[key].as_u64().expect("cache selection limit") as usize }

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Frame {
    Inventory { version: u8, rows: Vec<(usize, String)> },
    Query { version: u8, include: Vec<String>, exclude: Vec<String> },
    Finish { version: u8 },
}

fn utf16_boundary(value: &str, units: usize) -> Option<usize> {
    let mut remaining = units;
    for (offset, ch) in value.char_indices() {
        if remaining == 0 { return Some(offset); }
        remaining = remaining.checked_sub(ch.len_utf16())?;
    }
    (remaining == 0).then_some(value.len())
}

fn inventory(entries: Vec<(usize, String)>, cancelled: &dyn Fn() -> bool) -> Result<Option<Vec<String>>, i32> {
    if entries.len() > limit("maximumPaths") { return Ok(None); }
    let mut paths: Vec<String> = Vec::with_capacity(entries.len());
    let mut total = 0;
    for (units, suffix) in entries {
        if cancelled() { return Err(130); }
        let prior = paths.last().map(String::as_str).unwrap_or("");
        let offset = utf16_boundary(prior, units).ok_or(2)?;
        let (prefix, rest) = prior.split_at(offset);
        if (!prefix.is_empty() && !prefix.ends_with('/')) || suffix.is_empty() {
            return Err(2);
        }
        let size = prefix.len() + suffix.len();
        total += size;
        if size > limit("maximumPathBytes") || total > limit("maximumDecodedBytes") { return Ok(None); }
        if suffix.split('/').any(|part| matches!(part, "" | "." | "..")) || suffix.contains('\0')
            || rest.encode_utf16().cmp(suffix.encode_utf16()).is_ge()
        {
            return Err(2);
        }
        let mut path = String::with_capacity(size);
        path.push_str(prefix);
        path.push_str(&suffix);
        paths.push(path);
    }
    Ok(Some(paths))
}

struct Rule<'a> {
    prefix: &'a str,
    pattern: Pattern,
}

fn rule(value: &str) -> Option<Rule<'_>> {
    if value.contains(['!', '?', '[', ']', '(', ')', '{', '}', '\\', '\0'])
        || value.split('/').any(|part| matches!(part, "" | "." | "..") || part.contains("**") && part != "**")
    {
        return None;
    }
    let prefix = match value.find('*') {
        Some(at) => value[..at].rfind('/').map_or("", |last| &value[..=last]),
        None => value,
    };
    Some(Rule { prefix, pattern: Pattern::compile(value).ok()? })
}

fn select(paths: &[String], includes: &[String], excludes: &[String], cancelled: &dyn Fn() -> bool) -> Result<Option<Vec<u8>>, i32> {
    let patterns = includes.iter().chain(excludes);
    if patterns.clone().count() > limit("maximumPatternCount") || patterns.clone().any(|pattern| pattern.len() > limit("maximumPathBytes"))
        || patterns.clone().map(String::len).sum::<usize>() > limit("maximumQueryBytes") {
        return Ok(None);
    }
    let Some(includes) = includes.iter().map(|value| rule(value)).collect::<Option<Vec<_>>>() else { return Ok(None); };
    let Some(excludes) = excludes.iter().map(|value| rule(value)).collect::<Option<Vec<_>>>() else { return Ok(None); };
    let mut chosen = vec![0u8; paths.len().div_ceil(8)];
    for rule in includes {
        let start = paths.partition_point(|path| path.encode_utf16().cmp(rule.prefix.encode_utf16()).is_lt());
        for (index, path) in paths.iter().enumerate().skip(start).take_while(|(_, path)| path.starts_with(rule.prefix)) {
            if cancelled() { return Err(130); }
            let bit = 1 << (index % 8);
            if chosen[index / 8] & bit == 0 && rule.pattern.matches_repository_path(path)
                && !excludes.iter().any(|excluded| path.starts_with(excluded.prefix) && excluded.pattern.matches_repository_path(path))
            {
                chosen[index / 8] |= bit;
            }
        }
    }
    if cancelled() { return Err(130); }
    Ok(Some(chosen))
}

fn read(input: &mut impl BufRead, bound: usize, cancelled: &dyn Fn() -> bool) -> Result<Frame, i32> {
    let mut bytes = Vec::new();
    if input.take((bound + 1) as u64).read_until(b'\n', &mut bytes).is_err() || cancelled() {
        return Err(if cancelled() { 130 } else { 2 });
    }
    if bytes.len() > bound || bytes.last() != Some(&b'\n') { return Err(2); }
    serde_json::from_slice(&bytes).map_err(|_| 2)
}

fn send(output: &mut impl Write, response: &Value, cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    if cancelled() { return Err(130); }
    writeln!(output, "{response}").and_then(|_| output.flush()).map_err(|_| if cancelled() { 130 } else { 1 })
}

fn serve(cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    if cancelled() { return Err(130); }
    let mut input = WorkerInput::stdin(limit("chunkBytes"), cancelled).map_err(|_| 1)?;
    let mut output = WorkerOutput::stdout(cancelled).map_err(|_| 1)?;
    writeln!(output, "{}", policy()["ready"].as_str().expect("cache selection handshake")).map_err(|_| 1)?;
    output.flush().map_err(|_| 1)?;
    let Frame::Inventory { version: 1, rows } = read(&mut input, limit("maximumEncodedBytes"), cancelled)? else {
        return Err(2);
    };
    let paths = inventory(rows, cancelled)?;
    let state = if paths.is_some() { "ready" } else { "defer" };
    send(&mut output, &json!({"version":1,"kind":state}), cancelled)?;
    for index in 0..=limit("maximumQueries") {
        match read(&mut input, limit("maximumQueryBytes"), cancelled)? {
            Frame::Finish { version: 1 } => return Ok(()),
            Frame::Query { version: 1, include, exclude } if index < limit("maximumQueries") => {
                let paths = paths.as_deref().ok_or(2)?;
                let response = match select(paths, &include, &exclude, cancelled)? {
                    Some(indices) => json!({"version":1,"kind":"selection","indices":hex_lower(&indices)}),
                    None => json!({"version":1,"kind":"defer"}),
                };
                send(&mut output, &response, cancelled)?;
            }
            _ => return Err(2),
        }
    }
    Err(2)
}

pub(crate) fn configure(command: &mut std::process::Command) {
    command.env(policy()["environment"].as_str().expect("cache selection environment"), "1");
}

pub(crate) fn try_run(argument: &std::ffi::OsStr, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    (argument == policy()["argument"].as_str().expect("cache selection argument")).then(|| serve(cancelled).err().unwrap_or(0))
}

#[cfg(test)]
#[test]
fn portable_cache_selection_matches_shared_rows() {
    let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    let strings = |value: &Value| serde_json::from_value::<Vec<String>>(value.clone()).unwrap();
    let mut paths = strings(&fixture["paths"]);
    paths.sort_unstable_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    for case in fixture["cases"].as_array().unwrap() {
        let actual = select(&paths, &strings(&case["include"]), &strings(&case["exclude"]), &|| false).unwrap();
        let actual = actual.map(|bits| paths.iter().enumerate()
            .filter(|(index, _)| bits[index / 8] & (1 << (index % 8)) != 0)
            .map(|(_, path)| path.clone()).collect::<Vec<_>>());
        let expected = case["selected"].as_array().map(|_| strings(&case["selected"]));
        assert_eq!(actual, expected, "{}", case["name"]);
    }
    assert_eq!(select(&paths, &["**/*".to_owned()], &[], &|| true), Err(130));
    assert_eq!(inventory(vec![(0, "😀/a".to_owned()), (3, "b".to_owned())], &|| false).unwrap().unwrap(), ["😀/a", "😀/b"]);
    assert_eq!(inventory(vec![(0, "😀/a".to_owned()), (1, "b".to_owned())], &|| false), Err(2));
    assert_eq!(inventory(vec![(0, "z".to_owned()), (0, "a".to_owned())], &|| false), Err(2));
}
