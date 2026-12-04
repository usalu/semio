//! 🃏 Ordered matching for a collection of compiled workspace globs.

use super::Pattern;

#[derive(Clone, Debug)]
struct Rule {
    pattern: Pattern,
    verdict: bool,
    literals: Vec<String>,
}

#[derive(Clone, Debug)]
struct Candidate {
    key: u32,
    rule: usize,
    next: u32,
}

/// 🔎 Selects candidate globs by byte sequences required by their alternatives.
#[derive(Clone, Debug, Default)]
pub struct PatternSet {
    rules: Vec<Rule>,
    single: Vec<u32>,
    pairs: Vec<u32>,
    candidates: Vec<Candidate>,
    unfiltered: Vec<usize>,
}

impl PatternSet {
    /// ➕ Append an ordered rule with the verdict to return when it matches.
    pub fn push(&mut self, pattern: Pattern, verdict: bool) {
        let literals = pattern.required_literals().unwrap_or_default();
        let index = self.rules.len();
        if literals.is_empty() {
            self.unfiltered.push(index);
        } else {
            for literal in &literals {
                let bytes = literal.as_bytes();
                let width = bytes.len().min(3);
                let key = bytes[bytes.len()-width..].iter().fold(0u32, |value, &byte| value << 8 | u32::from(byte));
                let heads = if width == 1 { &mut self.single } else { &mut self.pairs };
                if heads.is_empty() { heads.resize(if width == 1 { 256 } else { 65536 }, 0); }
                let bucket = &mut heads[(key & 0xffff) as usize];
                self.candidates.push(Candidate { key: key | (width as u32) << 24, rule: index, next: *bucket });
                *bucket = u32::try_from(self.candidates.len()).expect("pattern index capacity");

            }
        }
        self.rules.push(Rule { pattern, verdict, literals });
    }

    /// 🎯 Resolve the last matching rule against a slash-normalized path.
    pub fn matches_normalized(&self, path: &str) -> bool {
        let mut candidates = self.unfiltered.clone();
        let mut key = 0u32;
        for (index, byte) in path.bytes().enumerate() {
            key = (key << 8 | u32::from(byte)) & 0x00ff_ffff;
            let single = self.single.get(byte as usize).copied().unwrap_or(0);
            let mut cursor = single;
            while cursor != 0 {
                let entry = &self.candidates[cursor as usize - 1];
                candidates.push(entry.rule);
                cursor = entry.next;
            }
            if index == 0 { continue; }
            let pair = key & 0xffff;
            let mut cursor = self.pairs.get(pair as usize).copied().unwrap_or(0);
            while cursor != 0 {
                let entry = &self.candidates[cursor as usize - 1];
                if entry.key == (2 << 24 | pair) || index >= 2 && entry.key == (3 << 24 | key) {
                    candidates.push(entry.rule);
                }
                cursor = entry.next;
            }
        }
        candidates.sort_unstable();
        candidates.dedup();
        let mut chars: Option<Vec<char>> = None;
        for index in candidates.into_iter().rev() {
            let rule = &self.rules[index];
            if !rule.literals.is_empty() && !rule.literals.iter().any(|literal| path.contains(literal)) { continue; }
            let chars = chars.get_or_insert_with(|| path.chars().collect());
            if rule.pattern.alternatives.iter().any(|tokens| super::matches_tokens(tokens, chars)) { return rule.verdict; }
        }
        false
    }
}
