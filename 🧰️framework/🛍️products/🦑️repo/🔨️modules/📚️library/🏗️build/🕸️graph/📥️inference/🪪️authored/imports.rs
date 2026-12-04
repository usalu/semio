use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Token<'a> {
    Word(&'a str),
    Literal(&'a str),
    Character(u8),
}

use Token::{Character, Literal, Word};

fn tokens<'a>(line: &'a str, cancelled: &dyn Fn() -> bool) -> Option<Vec<Token<'a>>> {
    let bytes = line.as_bytes();
    let mut at = 0;
    let mut output = Vec::new();
    while let Some(&next) = bytes.get(at) {
        if cancelled() { return None; }
        let start = at;
        at += 1;
        match next {
            b' ' | b'\t' | b'\r' => (),
            b'/' if bytes.get(at) == Some(&b'/') => break,
            b'/' | b'`' | b'\\' => return None,
            quote @ (b'\'' | b'"') => {
                let tail = &bytes[at..];
                let end = tail.iter().position(|byte| *byte == quote || *byte == b'\\')?;
                if tail[end] != quote { return None; }
                output.push(Literal(&line[at..at + end]));
                at += end + 1;
            }
            byte if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$') => {
                while bytes.get(at).is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$')) { at += 1; }
                output.push(Word(&line[start..at]));
            }
            byte if byte.is_ascii() && !byte.is_ascii_control() => output.push(Character(byte)),
            _ => return None,
        }
    }
    Some(output)
}

fn binding(name: &str) -> bool {
    name.as_bytes().first().is_some_and(|byte| byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'$'))
        && !matches!(name, "as" | "from" | "import" | "export" | "require" | "createRequire" | "type")
}

fn named(mut names: &[Token<'_>]) -> bool {
    while let [Word(name), tail @ ..] = names {
        if !binding(name) { return false; }
        names = match tail {
            [Word("as"), Word(alias), rest @ ..] if binding(alias) => rest,
            _ => tail,
        };
        match names {
            [] => return true,
            [Character(b','), rest @ ..] => names = rest,
            _ => return false,
        }
    }
    names.is_empty()
}

fn import_binding(tokens: &[Token<'_>]) -> bool {
    let tokens = match tokens {
        [Word(name)] if binding(name) => return true,
        [Word(name), Character(b','), rest @ ..] if binding(name) => rest,
        _ => tokens,
    };
    match tokens {
        [Character(b'*'), Word("as"), Word(name)] => binding(name),
        [Character(b'{'), body @ .., Character(b'}')] => named(body),
        _ => false,
    }
}

fn statement<'a>(tokens: &[Token<'a>]) -> Option<(&'a str, bool)> {
    let (export, typed, tokens) = match tokens {
        [Word("import"), Literal(path), Character(b';')] => return Some((path, false)),
        [Word(kind @ ("import" | "export")), Word("type"), rest @ ..] => (*kind == "export", true, rest),
        [Word(kind @ ("import" | "export")), rest @ ..] => (*kind == "export", false, rest),
        _ => return None,
    };
    let [bindings @ .., Word("from"), Literal(path), Character(b';')] = tokens else { return None; };
    let valid = if export {
        match bindings {
            [Character(b'*')] => true,
            [Character(b'*'), Word("as"), Word(name)] => binding(name),
            [Character(b'{'), body @ .., Character(b'}')] => named(body),
            _ => false,
        }
    } else { import_binding(bindings) };
    valid.then_some((path, typed))
}

pub(super) fn authored_script_imports<'a>(source: &'a str, cancelled: &dyn Fn() -> bool) -> Option<(Vec<&'a str>, Vec<&'a str>)> {
    let (mut all, mut runtime) = (Vec::new(), Vec::new());
    let (mut all_seen, mut runtime_seen) = (BTreeSet::new(), BTreeSet::new());
    let mut depth = Vec::new();
    let mut prefix = true;
    if source.contains(['\u{2028}', '\u{2029}']) { return None; }
    for (index, line) in source.split(['\n', '\r']).enumerate() {
        if cancelled() { return None; }
        if index == 0 && line.starts_with("#!") { continue; }
        let tokens = tokens(line, cancelled)?;
        if tokens.is_empty() { continue; }
        if prefix && depth.is_empty() {
            if let Some((path, typed)) = statement(&tokens) {
                if path.is_empty() || path.len() > 256 || path.chars().any(|character| character.is_whitespace() || character.is_control()) {
                    return None;
                }
                if all_seen.insert(path) { all.push(path); }
                if !typed && runtime_seen.insert(path) { runtime.push(path); }
                continue;
            }
            if matches!(tokens.as_slice(), [Literal(_), Character(b';')]) { continue; }
        }
        prefix = false;
        let mut tokens = tokens.as_slice();
        if let [Word("export"), Word("const" | "function" | "default" | "async" | "class" | "let" | "var" | "interface"), rest @ ..] = tokens {
            if rest.contains(&Word("from")) { return None; }
            tokens = rest;
        }
        for token in tokens {
            match token {
                Word("import" | "export" | "require" | "createRequire") => return None,
                Character(b'(') => depth.push(b')'),
                Character(b'[') => depth.push(b']'),
                Character(b'{') => depth.push(b'}'),
                Character(byte @ (b')' | b']' | b'}')) => {
                    if depth.pop() != Some(*byte) { return None; }
                }
                _ => (),
            }
        }
    }
    depth.is_empty().then_some((all, runtime))
}
