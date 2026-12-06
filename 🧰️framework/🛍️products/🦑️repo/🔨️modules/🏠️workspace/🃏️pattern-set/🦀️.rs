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
    unfiltered: Vec<u64>,
}

const LINEAR_RULE_LIMIT: usize = 8;

impl PatternSet {
    /// ➕ Append an ordered rule with the verdict to return when it matches.
    pub fn push(&mut self, pattern: Pattern, verdict: bool) {
        let literals = pattern.required_literals().unwrap_or_default();
        self.rules.push(Rule { pattern, verdict, literals });
        let count = self.rules.len();
        if count == LINEAR_RULE_LIMIT + 1 {
            for index in 0..count { self.index_rule(index); }
        } else if count > LINEAR_RULE_LIMIT {
            self.index_rule(count - 1);
        }
    }

    fn index_rule(&mut self, index: usize) {
        let literals = &self.rules[index].literals;
        if index % 64 == 0 { self.unfiltered.push(0); }
        if literals.is_empty() {
            self.unfiltered[index / 64] |= 1u64 << (index % 64);
        } else {
            for literal in literals {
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
    }

    /// 🎯 Resolve the last matching rule against a slash-normalized path.
    pub fn matches_normalized(&self, path: &str) -> bool {
        if self.rules.len() <= LINEAR_RULE_LIMIT {
            let mut chars = None;
            return self.rules.iter().rev().find(|rule| rule.pattern.matches_with_buffer(path, &mut chars)).is_some_and(|rule| rule.verdict);
        }
        let mut candidates = self.unfiltered.clone();
        let mut key = 0u32;
        for (index, byte) in path.bytes().enumerate() {
            key = (key << 8 | u32::from(byte)) & 0x00ff_ffff;
            let single = self.single.get(byte as usize).copied().unwrap_or(0);
            let mut cursor = single;
            while cursor != 0 {
                let entry = &self.candidates[cursor as usize - 1];
                candidates[entry.rule / 64] |= 1u64 << (entry.rule % 64);
                cursor = entry.next;
            }
            if index == 0 { continue; }
            let pair = key & 0xffff;
            let mut cursor = self.pairs.get(pair as usize).copied().unwrap_or(0);
            while cursor != 0 {
                let entry = &self.candidates[cursor as usize - 1];
                if entry.key == (2 << 24 | pair) || index >= 2 && entry.key == (3 << 24 | key) {
                    candidates[entry.rule / 64] |= 1u64 << (entry.rule % 64);
                }
                cursor = entry.next;
            }
        }
        let mut chars: Option<Vec<char>> = None;
        for (word, mut bits) in candidates.into_iter().enumerate().rev() {
            while bits != 0 {
                let bit = 63 - bits.leading_zeros();
                bits &= !(1u64 << bit);
                let rule = &self.rules[word * 64 + bit as usize];
                if !rule.literals.is_empty() && !rule.literals.iter().any(|literal| path.contains(literal)) { continue; }
                if rule.pattern.matches_with_buffer(path, &mut chars) { return rule.verdict; }
            }
        }
        false
    }
}
