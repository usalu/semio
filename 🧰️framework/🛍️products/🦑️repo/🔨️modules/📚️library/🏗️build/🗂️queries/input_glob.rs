//! ✳️ The glob of a task's declared inputs: the compiled spec of a pattern list below a root and the additive digest of the matched files, as the TypeScript `globSpecV1`, `entryHashV1` and `hexOfV1` of the derived-nodes kinds define them.
#![cfg_attr(not(test), allow(dead_code))]

use serde_json::json;

enum Part { Literal(char), Directories, Rest, Star, One, Either(Vec<Vec<Part>>) }

fn compile(pattern: &[char]) -> Vec<Part> {
    let (mut parts, mut at) = (Vec::new(), 0);
    while at < pattern.len() {
        match pattern[at] {
            '*' if pattern.get(at + 1) == Some(&'*') => {
                if pattern.get(at + 2) == Some(&'/') { parts.push(Part::Directories); at += 2; } else { parts.push(Part::Rest); at += 1; }
            }
            '*' => parts.push(Part::Star),
            '?' => parts.push(Part::One),
            '{' => match pattern[at..].iter().position(|&character| character == '}') {
                Some(offset) => {
                    let inside = &pattern[at + 1..at + offset];
                    parts.push(Part::Either(inside.split(|&character| character == ',').map(compile).collect()));
                    at += offset;
                }
                None => parts.push(Part::Literal('{')),
            },
            character => parts.push(Part::Literal(character)),
        }
        at += 1;
    }
    parts
}

fn line_end(character: char) -> bool { matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}') }

fn walk(parts: &[Part], text: &[char], at: usize, then: &mut dyn FnMut(usize) -> bool) -> bool {
    let Some((part, rest)) = parts.split_first() else { return then(at) };
    let run = |allowed: &dyn Fn(char) -> bool| text[at..].iter().take_while(|&&character| allowed(character)).count();
    match part {
        Part::Literal(expected) => text.get(at) == Some(expected) && walk(rest, text, at + 1, then),
        Part::One => text.get(at).is_some_and(|&character| character != '/') && walk(rest, text, at + 1, then),
        Part::Star => (0..=run(&|character| character != '/')).rev().any(|length| walk(rest, text, at + length, &mut *then)),
        Part::Rest => (0..=run(&|character| !line_end(character))).rev().any(|length| walk(rest, text, at + length, &mut *then)),
        Part::Directories => {
            let reach = run(&|character| !line_end(character));
            (1..=reach).rev().any(|length| text[at + length - 1] == '/' && walk(rest, text, at + length, &mut *then)) || walk(rest, text, at, &mut *then)
        }
        Part::Either(options) => options.iter().any(|option| walk(option, text, at, &mut |next| walk(rest, text, next, &mut *then))),
    }
}

fn accepts(parts: &[Part], text: &str) -> bool {
    let text: Vec<char> = text.chars().collect();
    walk(parts, &text, 0, &mut |end| end == text.len())
}

struct Group { base: String, rest: Vec<Part> }

/// 🧭️ The compiled form of a pattern list below a root: the directory bases to list and the membership test of a workspace relative path; a leading `!` excludes, `{projectRoot}/` is the root itself and `{workspaceRoot}/` the workspace.
pub(super) struct Spec { groups: Vec<Group>, excluded: Vec<Vec<Part>>, pub bases: Vec<String> }

fn resolve(root: &str, pattern: &str) -> String {
    let clean = pattern.strip_prefix("{projectRoot}/").unwrap_or(pattern);
    match clean.strip_prefix("{workspaceRoot}/") { Some(workspace) => workspace.to_owned(), None if root.is_empty() => clean.to_owned(), None => format!("{root}/{clean}") }
}

fn split(full: &str) -> (String, String) {
    let parts: Vec<&str> = full.split('/').collect();
    let cut = parts.iter().position(|part| part.contains(['*', '?', '{'])).unwrap_or(parts.len() - 1);
    (parts[..cut].join("/"), parts[cut..].join("/"))
}

pub(super) fn spec(root: &str, patterns: &[String]) -> Spec {
    let (mut groups, mut excluded): (Vec<Group>, Vec<Vec<Part>>) = (Vec::new(), Vec::new());
    let mut seen = std::collections::BTreeSet::new();
    for pattern in patterns {
        if let Some(negative) = pattern.strip_prefix('!') { excluded.push(compile(&resolve(root, negative).chars().collect::<Vec<_>>())); continue; }
        let (base, rest) = split(&resolve(root, pattern));
        if seen.insert((base.clone(), rest.clone())) { groups.push(Group { base, rest: compile(&rest.chars().collect::<Vec<_>>()) }); }
    }
    let mut bases: Vec<String> = groups.iter().map(|group| group.base.clone()).collect();
    bases.sort_unstable();
    bases.dedup();
    Spec { groups, excluded, bases }
}

impl Spec {
    pub(super) fn has(&self, path: &str) -> bool {
        let hit = self.groups.iter().any(|group| {
            let rest = if group.base.is_empty() { Some(path) } else { path.strip_prefix(group.base.as_str()).and_then(|tail| tail.strip_prefix('/')) };
            rest.is_some_and(|rest| accepts(&group.rest, rest))
        });
        hit && !self.excluded.iter().any(|parts| accepts(parts, path))
    }
}

fn add(sum: &mut [u8; 32], value: &[u8]) {
    let mut carry = 0u16;
    for index in (0..32).rev() {
        let total = sum[index] as u16 + value[index] as u16 + carry;
        sum[index] = total as u8;
        carry = total >> 8;
    }
}

/// #️⃣ The additive multiset digest of matched `(path, file digest)` entries: the sum of their entry hashes modulo 2^256 as 64 hex digits, the digest a glob node answers.
pub(super) fn digest<'a>(entries: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let mut sum = [0u8; 32];
    for (path, file) in entries {
        let hash = semio_framework_hash::sha256_hex(super::task_keys::canonical(&json!([path, file])).as_bytes());
        let bytes: Vec<u8> = (0..32).map(|index| u8::from_str_radix(&hash[index * 2..index * 2 + 2], 16).unwrap_or(0)).collect();
        add(&mut sum, &bytes);
    }
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn vectors() -> Value { serde_json::from_str(include_str!("🧪️tests/input-glob.json")).unwrap() }

    #[test]
    fn specs_match_the_paths_and_name_the_bases_the_typescript_spec_does() {
        let vectors = vectors();
        let paths: Vec<&str> = vectors["paths"].as_array().unwrap().iter().map(|path| path.as_str().unwrap()).collect();
        for case in vectors["cases"].as_array().unwrap() {
            let patterns: Vec<String> = case["patterns"].as_array().unwrap().iter().map(|pattern| pattern.as_str().unwrap().to_owned()).collect();
            let made = spec(case["root"].as_str().unwrap(), &patterns);
            assert_eq!(json!(made.bases), case["bases"], "{case}");
            let matched: Vec<&str> = paths.iter().copied().filter(|path| made.has(path)).collect();
            assert_eq!(json!(matched), case["matches"], "{case}");
        }
    }

    #[test]
    fn the_additive_digest_is_the_modular_sum_of_the_entry_hashes() {
        let vectors = vectors();
        let sums = &vectors["sums"];
        let rows: Vec<(&str, &str)> = sums["entries"].as_array().unwrap().iter().map(|row| (row["path"].as_str().unwrap(), row["digest"].as_str().unwrap())).collect();
        assert_eq!(json!(digest(rows.iter().copied())), sums["total"]);
        assert_eq!(json!(digest([])), sums["empty"]);
        for (row, expected) in rows.iter().zip(sums["single"].as_array().unwrap()) { assert_eq!(json!(digest([*row])), *expected); }
    }
}
