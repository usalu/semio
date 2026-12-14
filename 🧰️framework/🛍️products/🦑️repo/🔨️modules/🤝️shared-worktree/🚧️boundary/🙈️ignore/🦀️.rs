//! 🙈️ A dependency-free gitignore matcher with the full semantics of `compileIgnoreV1` (anchoring, `**`, negation, directory-only rules, classes, escapes); matching is case-sensitive unless compiled with `case_insensitive`. A path below an excluded directory is always excluded.
//! @see ../🧪️tests/🧫️fixtures/🔣️.json

use crate::fold::fold_name;
use semio_framework_hash::sha256_hex;
use std::{cell::RefCell, collections::HashMap};

const LIMIT: usize = 20000;

/// 🙈️ What the scanner and `shared` ask of a compiled root `.gitignore`.
pub trait IgnoreRules {
    fn digest(&self) -> &str;
    fn ignores(&self, path: &str, directory: bool) -> bool;
    fn child(&self, path: &str, directory: bool) -> bool;
    fn local(&self, _path: &str) -> bool { false }
}

#[derive(Debug)]
enum Token { Literal(char), One, Star, Optional, Any, AnyOne, Class { negate: bool, ranges: Vec<(char, char)> }, Never }

/// 🧱️ One compiled rule; `tail` is the literal run the pattern ends with, so a text that does not end like it is refused without running the matcher.
struct Rule { index: usize, negate: bool, directory: bool, anchored: bool, tokens: Vec<Token>, literal: Option<String>, tail: Vec<char> }

thread_local! { static SCRATCH: RefCell<(Vec<char>, Vec<bool>)> = const { RefCell::new((Vec::new(), Vec::new())) }; }

/// 🧱️ A compiled gitignore text.
pub struct Ignore {
    digest: String,
    insensitive: bool,
    rules: Vec<Rule>,
    literals: HashMap<String, Vec<usize>>,
    wild: Vec<usize>,
    anchored: Vec<usize>,
    names: RefCell<HashMap<(bool, String), i64>>,
    directories: RefCell<HashMap<String, bool>>,
    candidates: std::cell::Cell<u64>,
}

fn posix(name: &str) -> Option<&'static [(char, char)]> {
    Some(match name {
        "alpha" => &[('A', 'Z'), ('a', 'z')],
        "digit" => &[('0', '9')],
        "alnum" => &[('A', 'Z'), ('a', 'z'), ('0', '9')],
        "upper" => &[('A', 'Z')],
        "lower" => &[('a', 'z')],
        "space" => &[('\t', '\r'), (' ', ' ')],
        "blank" => &[('\t', '\t'), (' ', ' ')],
        "punct" => &[('!', '/'), (':', '@'), ('[', '`'), ('{', '~')],
        "xdigit" => &[('0', '9'), ('A', 'F'), ('a', 'f')],
        "cntrl" => &[('\0', '\u{1f}'), ('\u{7f}', '\u{7f}')],
        "print" => &[(' ', '~')],
        "graph" => &[('!', '~')],
        "word" => &[('A', 'Z'), ('a', 'z'), ('0', '9'), ('_', '_')],
        _ => return None,
    })
}

fn parse_class(chars: &[char], open: usize) -> Option<(Token, usize)> {
    let mut at = open + 1;
    let mut negate = false;
    let mut ranges = Vec::new();
    let mut first = true;
    if matches!(chars.get(at), Some('!' | '^')) { negate = true; at += 1; }
    while at < chars.len() {
        let mut character = chars[at];
        if character == ']' && !first { return Some((if ranges.is_empty() && !negate { Token::Never } else { Token::Class { negate, ranges } }, at + 1)); }
        first = false;
        if character == '[' && chars.get(at + 1) == Some(&':') {
            let close = (at + 2..chars.len()).find(|&k| chars[k] == ':' && chars.get(k + 1) == Some(&']'));
            if let Some(close) = close {
                if let Some(set) = posix(&chars[at + 2..close].iter().collect::<String>()) { ranges.extend_from_slice(set); at = close + 2; continue; }
            }
        }
        if character == '\\' && at + 1 < chars.len() { at += 1; character = chars[at]; }
        if chars.get(at + 1) == Some(&'-') && at + 2 < chars.len() && chars[at + 2] != ']' {
            let (mut high, mut skip) = (chars[at + 2], 3);
            if high == '\\' && at + 3 < chars.len() { high = chars[at + 3]; skip = 4; }
            if character <= high { ranges.push((character, high)); }
            at += skip;
            continue;
        }
        ranges.push((character, character));
        at += 1;
    }
    None
}

fn translate(glob: &str) -> (Vec<Token>, Option<String>) {
    let chars: Vec<char> = glob.chars().collect();
    let (mut tokens, mut literal, mut plain, mut at) = (Vec::new(), String::new(), true, 0);
    while at < chars.len() {
        let character = chars[at];
        if character == '*' {
            let mut end = at;
            while chars.get(end + 1) == Some(&'*') { end += 1; }
            let next = chars.get(end + 1).copied();
            plain = false;
            if end > at && (at == 0 || chars[at - 1] == '/') && matches!(next, None | Some('/')) {
                if next == Some('/') { tokens.push(Token::Optional); at = end + 2; } else { tokens.push(if at == 0 { Token::Any } else { Token::AnyOne }); at = end + 1; }
                continue;
            }
            tokens.push(Token::Star);
            at = end + 1;
            continue;
        }
        if character == '?' { tokens.push(Token::One); plain = false; at += 1; continue; }
        if character == '[' {
            if let Some((token, next)) = parse_class(&chars, at) { tokens.push(token); plain = false; at = next; continue; }
        }
        let value = if character == '\\' && at + 1 < chars.len() { at += 1; chars[at] } else { character };
        tokens.push(Token::Literal(value));
        literal.push(value);
        at += 1;
    }
    (tokens, plain.then_some(literal))
}

fn parse_line(raw: &str, index: usize, insensitive: bool) -> Option<Rule> {
    let mut line: Vec<char> = raw.strip_suffix('\r').unwrap_or(raw).chars().collect();
    let mut end = line.len();
    while end > 0 && line[end - 1] == ' ' { end -= 1; }
    if end < line.len() {
        let mut slashes = 0;
        while slashes < end && line[end - 1 - slashes] == '\\' { slashes += 1; }
        if slashes % 2 == 1 { end += 1; }
    }
    line.truncate(end);
    if line.is_empty() || line[0] == '#' { return None; }
    let negate = line[0] == '!';
    if negate { line.remove(0); }
    let directory = line.last() == Some(&'/');
    if directory { line.pop(); }
    let anchored = line.contains(&'/');
    if line.first() == Some(&'/') { line.remove(0); }
    if line.is_empty() { return None; }
    let (tokens, literal) = translate(&line.iter().collect::<String>());
    let tail: Vec<char> = tokens.iter().rev().map_while(|token| if let Token::Literal(value) = token { Some(*value) } else { None }).collect::<Vec<_>>().into_iter().rev().collect();
    Some(Rule { index, negate, directory, anchored, tokens, literal: literal.map(|text| if insensitive { fold_name(&text) } else { text }), tail })
}

fn same(left: char, right: char, insensitive: bool) -> bool {
    left == right || insensitive && left.to_lowercase().eq(right.to_lowercase())
}

fn in_class(character: char, ranges: &[(char, char)], insensitive: bool) -> bool {
    let hit = |value: char| ranges.iter().any(|&(low, high)| low <= value && value <= high);
    hit(character) || insensitive && (character.to_lowercase().chain(character.to_uppercase()).any(|value| value != character && hit(value)))
}

fn run(tokens: &[Token], text: &[char], insensitive: bool, token: usize, at: usize, seen: &mut Vec<bool>) -> bool {
    let key = token * (text.len() + 1) + at;
    if seen[key] { return false; }
    seen[key] = true;
    let Some(current) = tokens.get(token) else { return at == text.len(); };
    let one = |test: bool, seen: &mut Vec<bool>| test && run(tokens, text, insensitive, token + 1, at + 1, seen);
    match current {
        Token::Literal(value) => one(at < text.len() && same(text[at], *value, insensitive), seen),
        Token::One => one(at < text.len() && text[at] != '/', seen),
        Token::Class { negate, ranges } => one(at < text.len() && if *negate { text[at] != '/' && !in_class(text[at], ranges, insensitive) } else { in_class(text[at], ranges, insensitive) }, seen),
        Token::Never => false,
        Token::Star => {
            let mut end = at;
            loop {
                if run(tokens, text, insensitive, token + 1, end, seen) { return true; }
                if end < text.len() && text[end] != '/' { end += 1; } else { return false; }
            }
        }
        Token::Optional => run(tokens, text, insensitive, token + 1, at, seen) || (at..text.len()).filter(|&k| text[k] == '/').any(|k| run(tokens, text, insensitive, token + 1, k + 1, seen)),
        Token::Any => (at..=text.len()).any(|k| run(tokens, text, insensitive, token + 1, k, seen)),
        Token::AnyOne => (at + 1..=text.len()).any(|k| run(tokens, text, insensitive, token + 1, k, seen)),
    }
}

impl Rule {
    fn matches(&self, text: &str, insensitive: bool) -> bool {
        let mut end = text.chars().rev();
        if !self.tail.iter().rev().all(|&value| end.next().is_some_and(|found| same(found, value, insensitive))) { return false; }
        SCRATCH.with(|scratch| {
            let (chars, seen) = &mut *scratch.borrow_mut();
            chars.clear();
            chars.extend(text.chars());
            seen.clear();
            seen.resize((self.tokens.len() + 1) * (chars.len() + 1), false);
            run(&self.tokens, chars, insensitive, 0, 0, seen)
        })
    }
}

impl Ignore {
    /// 🧱️ Compiles gitignore text; `case_insensitive` applies the rules the way a git with `core.ignorecase=true` does.
    pub fn compile(text: &str, case_insensitive: bool) -> Self {
        let mut rules = Vec::new();
        for line in text.split('\n') { if let Some(rule) = parse_line(line, rules.len(), case_insensitive) { rules.push(rule); } }
        let (mut literals, mut wild, mut anchored) = (HashMap::<String, Vec<usize>>::new(), Vec::new(), Vec::new());
        for (position, rule) in rules.iter().enumerate() {
            if rule.anchored { anchored.push(position); } else if let Some(literal) = &rule.literal { literals.entry(literal.clone()).or_default().push(position); } else { wild.push(position); }
        }
        Self { digest: sha256_hex(text.as_bytes()), insensitive: case_insensitive, rules, literals, wild, anchored, names: RefCell::default(), directories: RefCell::default(), candidates: std::cell::Cell::new(0) }
    }

    /// 🔢️ How many pattern rules were tried against a name or a path so far: the work of the matcher counted in units, so a test can bound the cost without a clock; a name and a directory are decided once each (cached), never once per path below them.
    pub fn candidates(&self) -> u64 { self.candidates.get() }

    /// 🔢️ How many rules the compiled text holds.
    pub fn rule_count(&self) -> usize { self.rules.len() }

    fn by_name(&self, name: &str, directory: bool) -> i64 {
        let key = (directory, name.to_owned());
        if let Some(known) = self.names.borrow().get(&key) { return *known; }
        let mut best = -1i64;
        let lookup = if self.insensitive { fold_name(name) } else { name.to_owned() };
        for &position in self.literals.get(&lookup).into_iter().flatten() {
            let rule = &self.rules[position];
            if directory || !rule.directory { best = best.max(rule.index as i64); }
        }
        for &position in self.wild.iter().rev() {
            let rule = &self.rules[position];
            if rule.index as i64 <= best { break; }
            if directory || !rule.directory { self.candidates.set(self.candidates.get() + 1); if rule.matches(name, self.insensitive) { best = rule.index as i64; break; } }
        }
        let mut names = self.names.borrow_mut();
        if names.len() > LIMIT { names.clear(); }
        names.insert(key, best);
        best
    }

    fn decide(&self, path: &str, directory: bool) -> bool {
        let mut best = self.by_name(path.rsplit('/').next().unwrap_or(path), directory);
        for &position in self.anchored.iter().rev() {
            let rule = &self.rules[position];
            if rule.index as i64 <= best { break; }
            if directory || !rule.directory { self.candidates.set(self.candidates.get() + 1); if rule.matches(path, self.insensitive) { best = rule.index as i64; break; } }
        }
        usize::try_from(best).ok().and_then(|index| self.rules.get(index)).is_some_and(|rule| !rule.negate)
    }
}

impl IgnoreRules for Ignore {
    fn digest(&self) -> &str { &self.digest }

    fn ignores(&self, path: &str, directory: bool) -> bool {
        let clean = path.strip_suffix('/').unwrap_or(path);
        if clean.is_empty() { return false; }
        for (cut, _) in clean.match_indices('/').filter(|(cut, _)| *cut > 0) {
            let prefix = &clean[..cut];
            let known = self.directories.borrow().get(prefix).copied();
            let state = known.unwrap_or_else(|| {
                let state = self.decide(prefix, true);
                let mut directories = self.directories.borrow_mut();
                if directories.len() > LIMIT { directories.clear(); }
                directories.insert(prefix.to_owned(), state);
                state
            });
            if state { return true; }
        }
        let state = self.decide(clean, directory);
        if directory { self.directories.borrow_mut().insert(clean.to_owned(), state); }
        state
    }

    fn child(&self, path: &str, directory: bool) -> bool { self.decide(path.strip_suffix('/').unwrap_or(path), directory) }
}

/// 🪞️ Lists the shallowest paths that a case-insensitive `.gitignore` match would hide but the case-sensitive match of the replica shares; `cancelled` is polled every 2000 judgements and stops the walk with `None`.
pub fn case_dependent_ignores(text: &str, paths: &[String], cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    let (strict, loose) = (Ignore::compile(text, false), Ignore::compile(text, true));
    let mut sorted: Vec<&String> = paths.iter().collect();
    sorted.sort();
    let mut found = std::collections::BTreeSet::new();
    let (mut previous, mut levels, mut calls): (Vec<&str>, Vec<bool>, usize) = (Vec::new(), Vec::new(), 0);
    for path in sorted {
        let parts: Vec<&str> = path.split('/').collect();
        let mut common = 0;
        while common + 1 < parts.len() && common + 1 < previous.len() && parts[common] == previous[common] { common += 1; }
        let mut state: Vec<bool> = levels.iter().take(common).copied().collect();
        if !state.iter().any(|hidden| *hidden) {
            for level in common..parts.len() {
                let prefix = parts[..=level].join("/");
                let directory = level + 1 < parts.len();
                let hit = loose.child(&prefix, directory) && !strict.child(&prefix, directory);
                state.push(hit);
                if hit { found.insert(prefix); break; }
                calls += 1;
                if calls % 2000 == 0 && cancelled() { return None; }
            }
        }
        previous = parts;
        levels = state;
    }
    Some(found.into_iter().collect())
}
