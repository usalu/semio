//! 🔡️ JavaScript-compatible backtracking regular expressions with `u`-flag semantics: the engine behind every source-text pattern the
//! discovery ports copy verbatim from the TypeScript. Matching runs on an explicit backtrack stack (no recursion except nested look-arounds),
//! single-character quantifiers are executed as counted runs, and look-behinds match backwards like ECMAScript.
//! Approximations: `\p{M}`, `\p{ID_Start}`, `\p{ID_Continue}`, `\p{Emoji}` use std character classes plus small range tables; case folding is
//! simple lower/upper mapping; without the `u` flag astral characters are still one code point.
//! @see https://tc39.es/ecma262/#sec-regexp-regular-expression-objects

use std::collections::HashMap;

const NONE: usize = usize::MAX;
const INF: u32 = u32::MAX;
const PROGRAM_LIMIT: usize = 2_000_000;

/// 🎯️ One match: byte offsets into the searched string; `groups[0]` is the whole match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match { pub start: usize, pub end: usize, pub groups: Vec<Option<(usize, usize)>> }

impl Match {
    /// 📄️ The matched text.
    pub fn text<'a>(&self, haystack: &'a str) -> &'a str { &haystack[self.start..self.end] }
    /// 📄️ One capture group's text.
    pub fn group<'a>(&self, haystack: &'a str, index: usize) -> Option<&'a str> { self.groups.get(index).copied().flatten().map(|(start, end)| &haystack[start..end]) }
}

/// 🎨️ Unicode `Extended_Pictographic`.
fn is_pictographic(c: char) -> bool {
    matches!(u32::from(c),
        0xA9 | 0xAE | 0x203C | 0x2049 | 0x2122 | 0x2139 | 0x2194..=0x2199 | 0x21A9..=0x21AA | 0x231A..=0x231B | 0x2328 | 0x2388 | 0x23CF | 0x23E9..=0x23F3 | 0x23F8..=0x23FA | 0x24C2
        | 0x25AA..=0x25AB | 0x25B6 | 0x25C0 | 0x25FB..=0x25FE | 0x2600..=0x2605 | 0x2607..=0x2612 | 0x2614..=0x2685 | 0x2690..=0x2705 | 0x2708..=0x2712 | 0x2714 | 0x2716 | 0x271D | 0x2721 | 0x2728
        | 0x2733..=0x2734 | 0x2744 | 0x2747 | 0x274C | 0x274E | 0x2753..=0x2755 | 0x2757 | 0x2763..=0x2767 | 0x2795..=0x2797 | 0x27A1 | 0x27B0 | 0x27BF | 0x2934..=0x2935 | 0x2B05..=0x2B07
        | 0x2B1B..=0x2B1C | 0x2B50 | 0x2B55 | 0x3030 | 0x303D | 0x3297 | 0x3299 | 0x1F000..=0x1F0FF | 0x1F10D..=0x1F10F | 0x1F12F | 0x1F16C..=0x1F171 | 0x1F17E..=0x1F17F | 0x1F18E
        | 0x1F191..=0x1F19A | 0x1F1AD..=0x1F1E5 | 0x1F201..=0x1F20F | 0x1F21A | 0x1F22F | 0x1F232..=0x1F23A | 0x1F23C..=0x1F23F | 0x1F249..=0x1F3FA | 0x1F400..=0x1F53D | 0x1F546..=0x1F64F
        | 0x1F680..=0x1F6FF | 0x1F774..=0x1F77F | 0x1F7D5..=0x1F7FF | 0x1F80C..=0x1F80F | 0x1F848..=0x1F84F | 0x1F85A..=0x1F85F | 0x1F888..=0x1F88F | 0x1F8AE..=0x1F8FF | 0x1F90C..=0x1F93A
        | 0x1F93C..=0x1F945 | 0x1F947..=0x1FAFF | 0x1FC00..=0x1FFFD)
}

/// 🙂️ Unicode `Emoji_Presentation` (range table).
fn is_emoji_presentation(c: char) -> bool {
    matches!(u32::from(c),
        0x231A..=0x231B | 0x23E9..=0x23EC | 0x23F0 | 0x23F3 | 0x25FD..=0x25FE | 0x2614..=0x2615 | 0x2648..=0x2653 | 0x267F | 0x2693 | 0x26A1 | 0x26AA..=0x26AB | 0x26BD..=0x26BE | 0x26C4..=0x26C5
        | 0x26CE | 0x26D4 | 0x26EA | 0x26F2..=0x26F3 | 0x26F5 | 0x26FA | 0x26FD | 0x2705 | 0x270A..=0x270B | 0x2728 | 0x274C | 0x274E | 0x2753..=0x2755 | 0x2757 | 0x2795..=0x2797 | 0x27B0 | 0x27BF
        | 0x2B1B..=0x2B1C | 0x2B50 | 0x2B55 | 0x1F004 | 0x1F0CF | 0x1F18E | 0x1F191..=0x1F19A | 0x1F1E6..=0x1F1FF | 0x1F201 | 0x1F21A | 0x1F22F | 0x1F232..=0x1F236 | 0x1F238..=0x1F23A
        | 0x1F250..=0x1F251 | 0x1F300..=0x1F320 | 0x1F32D..=0x1F335 | 0x1F337..=0x1F37C | 0x1F37E..=0x1F393 | 0x1F3A0..=0x1F3CA | 0x1F3CF..=0x1F3D3 | 0x1F3E0..=0x1F3F0 | 0x1F3F4
        | 0x1F3F8..=0x1F43E | 0x1F440 | 0x1F442..=0x1F4FC | 0x1F4FF..=0x1F53D | 0x1F54B..=0x1F54E | 0x1F550..=0x1F567 | 0x1F57A | 0x1F595..=0x1F596 | 0x1F5A4 | 0x1F5FB..=0x1F64F
        | 0x1F680..=0x1F6C5 | 0x1F6CC | 0x1F6D0..=0x1F6D2 | 0x1F6D5..=0x1F6D7 | 0x1F6DC..=0x1F6DF | 0x1F6EB..=0x1F6EC | 0x1F6F4..=0x1F6FC | 0x1F7E0..=0x1F7EB | 0x1F7F0
        | 0x1F90C..=0x1F93A | 0x1F93C..=0x1F945 | 0x1F947..=0x1F9FF | 0x1FA70..=0x1FA7C | 0x1FA80..=0x1FA89 | 0x1FA8F..=0x1FAC6 | 0x1FACE..=0x1FADC | 0x1FADF..=0x1FAE9 | 0x1FAF0..=0x1FAF8)
}

/// 🔗️ Approximate `\p{M}`: the combining-mark blocks.
fn is_mark(c: char) -> bool {
    matches!(u32::from(c), 0x300..=0x36F | 0x483..=0x489 | 0x591..=0x5BD | 0x5BF | 0x5C1..=0x5C2 | 0x5C4..=0x5C5 | 0x5C7 | 0x610..=0x61A | 0x64B..=0x65F | 0x670 | 0x6D6..=0x6DC | 0x6DF..=0x6E4
        | 0x6E7..=0x6E8 | 0x6EA..=0x6ED | 0x900..=0x903 | 0x93A..=0x93C | 0x93E..=0x94F | 0x951..=0x957 | 0x962..=0x963 | 0xE31 | 0xE34..=0xE3A | 0xE47..=0xE4E | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF
        | 0x20D0..=0x20FF | 0x302A..=0x302F | 0x3099..=0x309A | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0xE0100..=0xE01EF)
}

/// 🔤️ Approximate `\p{L}`.
fn is_letter(c: char) -> bool { c.is_alphabetic() && !c.is_numeric() && !is_mark(c) }

/// 🆔️ Approximate `\p{ID_Start}`.
fn is_id_start(c: char) -> bool { c.is_alphabetic() && !is_mark(c) }

/// 🆔️ Approximate `\p{ID_Continue}`.
fn is_id_continue(c: char) -> bool { c.is_alphanumeric() || is_mark(c) || c == '_' || matches!(u32::from(c), 0x200C | 0x200D | 0xB7 | 0x387 | 0x203F | 0x2040) }

/// ␣️ JavaScript `\s`.
fn is_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn is_terminator(c: char) -> bool { matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') }

fn is_word(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

fn lower1(c: char) -> char { let mut it = c.to_lowercase(); match (it.next(), it.next()) { (Some(a), None) => a, _ => c } }

fn upper1(c: char) -> char { let mut it = c.to_uppercase(); match (it.next(), it.next()) { (Some(a), None) => a, _ => c } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pred { Digit, Word, Space, Letter, Number, Mark, Pictographic, EmojiPresentation, RegionalIndicator, IdStart, IdContinue, Emoji, Upper, Lower, Digits, WhiteSpace, Ascii, Any }

impl Pred {
    fn test(self, c: char) -> bool {
        match self {
            Pred::Digit => c.is_ascii_digit(),
            Pred::Digits => c.is_ascii_digit() || (!c.is_ascii() && c.is_numeric() && !matches!(u32::from(c), 0xB2 | 0xB3 | 0xB9 | 0xBC..=0xBE | 0x2150..=0x218F | 0x2460..=0x24FF)),
            Pred::Word => is_word(c),
            Pred::Space => is_space(c),
            Pred::WhiteSpace => c.is_whitespace(),
            Pred::Letter => is_letter(c),
            Pred::Number => c.is_numeric(),
            Pred::Mark => is_mark(c),
            Pred::Pictographic => is_pictographic(c),
            Pred::EmojiPresentation => is_emoji_presentation(c),
            Pred::RegionalIndicator => matches!(u32::from(c), 0x1F1E6..=0x1F1FF),
            Pred::IdStart => is_id_start(c),
            Pred::IdContinue => is_id_continue(c),
            Pred::Emoji => is_pictographic(c) || c.is_ascii_digit() || c == '#' || c == '*' || is_emoji_presentation(c),
            Pred::Upper => c.is_uppercase(),
            Pred::Lower => c.is_lowercase(),
            Pred::Ascii => c.is_ascii(),
            Pred::Any => true,
        }
    }
}

#[derive(Debug, Clone, Default)]
struct ClassSet { neg: bool, ranges: Vec<(u32, u32)>, preds: Vec<(Pred, bool)> }

impl ClassSet {
    fn raw(&self, c: char) -> bool {
        let code = u32::from(c);
        self.ranges.iter().any(|&(low, high)| low <= code && code <= high) || self.preds.iter().any(|&(pred, negated)| pred.test(c) != negated)
    }
    fn test(&self, c: char, icase: bool) -> bool {
        let hit = self.raw(c) || (icase && (self.raw(lower1(c)) || self.raw(upper1(c))));
        hit != self.neg
    }
}

#[derive(Debug, Clone)]
enum Node {
    Empty, Char(char), Any, Set(usize), Seq(Vec<Node>), Alt(Vec<Node>), Group(Box<Node>, usize), Bol, Eol, WordB(bool), Back(usize), Named(String),
    Repeat { node: Box<Node>, min: u32, max: u32, greedy: bool, first: usize, count: usize },
    Look { node: Box<Node>, ahead: bool, neg: bool },
}

struct Parser { chars: Vec<char>, at: usize, unicode: bool, total: usize, named: bool, groups: usize, names: HashMap<String, usize>, sets: Vec<ClassSet> }

enum Escape { Char(char), Set(ClassSet), Boundary(bool), Back(usize), Named(String) }

fn digit(c: char, radix: u32) -> Option<u32> { c.to_digit(radix) }

impl Parser {
    fn peek(&self) -> Option<char> { self.chars.get(self.at).copied() }
    fn peek_at(&self, offset: usize) -> Option<char> { self.chars.get(self.at + offset).copied() }
    fn eat(&mut self, c: char) -> bool { if self.peek() == Some(c) { self.at += 1; true } else { false } }
    fn fail<T>(&self, message: &str) -> Result<T, String> { Err(format!("Invalid regular expression: {message}")) }

    fn prescan(&mut self) {
        let (mut index, mut class) = (0, false);
        while index < self.chars.len() {
            match self.chars[index] {
                '\\' => index += 1,
                '[' => class = true,
                ']' => class = false,
                '(' if !class => {
                    if self.chars.get(index + 1) != Some(&'?') { self.total += 1; }
                    else if self.chars.get(index + 2) == Some(&'<') && !matches!(self.chars.get(index + 3), Some('=') | Some('!')) { self.total += 1; self.named = true; }
                }
                _ => {}
            }
            index += 1;
        }
    }

    fn alternation(&mut self) -> Result<Node, String> {
        let mut rows = vec![self.sequence()?];
        while self.eat('|') { rows.push(self.sequence()?); }
        Ok(if rows.len() == 1 { rows.pop().unwrap_or(Node::Empty) } else { Node::Alt(rows) })
    }

    fn sequence(&mut self) -> Result<Node, String> {
        let mut items = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' { break; }
            items.push(self.term()?);
        }
        Ok(match items.len() { 0 => Node::Empty, 1 => items.pop().unwrap_or(Node::Empty), _ => Node::Seq(items) })
    }

    fn quantifier(&mut self) -> Result<Option<(u32, u32)>, String> {
        let saved = self.at;
        let number = |this: &mut Parser| -> Option<u32> {
            let start = this.at;
            let mut value: u64 = 0;
            while let Some(d) = this.peek().and_then(|c| digit(c, 10)) { value = (value * 10 + u64::from(d)).min(u64::from(INF - 1)); this.at += 1; }
            (this.at > start).then_some(value as u32)
        };
        let bounds = match self.peek() {
            Some('*') => { self.at += 1; Some((0, INF)) }
            Some('+') => { self.at += 1; Some((1, INF)) }
            Some('?') => { self.at += 1; Some((0, 1)) }
            Some('{') => {
                self.at += 1;
                let parsed = number(self).and_then(|low| {
                    if self.eat('}') { return Some((low, low)); }
                    if !self.eat(',') { return None; }
                    if self.eat('}') { return Some((low, INF)); }
                    let high = number(self)?;
                    self.eat('}').then_some((low, high))
                });
                if parsed.is_none() { self.at = saved; if self.unicode { return self.fail("incomplete quantifier"); } }
                parsed
            }
            _ => None,
        };
        if let Some((low, high)) = bounds { if low > high { return self.fail("numbers out of order in {} quantifier"); } }
        Ok(bounds)
    }

    fn term(&mut self) -> Result<Node, String> {
        let c = self.peek().unwrap_or('\0');
        let before = self.groups;
        let (atom, repeatable) = match c {
            '^' => { self.at += 1; (Node::Bol, false) }
            '$' => { self.at += 1; (Node::Eol, false) }
            '.' => { self.at += 1; (Node::Any, true) }
            '(' => self.group()?,
            '[' => (self.class()?, true),
            '\\' => {
                self.at += 1;
                match self.escape(false)? {
                    Escape::Char(ch) => (Node::Char(ch), true),
                    Escape::Set(set) => { self.sets.push(set); (Node::Set(self.sets.len() - 1), true) }
                    Escape::Boundary(neg) => (Node::WordB(neg), false),
                    Escape::Back(index) => (Node::Back(index), true),
                    Escape::Named(name) => (Node::Named(name), true),
                }
            }
            '*' | '+' | '?' => return self.fail("nothing to repeat"),
            '{' if self.unicode => return self.fail("nothing to repeat"),
            '{' => {
                let saved = self.at;
                let quantified = self.quantifier().map(|q| q.is_some()).unwrap_or(false);
                self.at = saved;
                if quantified { return self.fail("nothing to repeat"); }
                self.at += 1;
                (Node::Char('{'), true)
            }
            ']' | '}' if self.unicode => return self.fail("lone quantifier brackets"),
            _ => { self.at += 1; (Node::Char(c), true) }
        };
        let lookahead = matches!(atom, Node::Look { ahead: true, .. });
        match self.quantifier()? {
            None => Ok(atom),
            Some((min, max)) => {
                if !repeatable && !(lookahead && !self.unicode) { return self.fail("nothing to repeat"); }
                let greedy = !self.eat('?');
                Ok(Node::Repeat { node: Box::new(atom), min, max, greedy, first: before + 1, count: self.groups - before })
            }
        }
    }

    fn group(&mut self) -> Result<(Node, bool), String> {
        self.at += 1;
        if self.eat('?') {
            let look = |ahead, neg| (ahead, neg);
            let kind = match (self.peek(), self.peek_at(1)) {
                (Some(':'), _) => { self.at += 1; None }
                (Some('='), _) => { self.at += 1; Some(look(true, false)) }
                (Some('!'), _) => { self.at += 1; Some(look(true, true)) }
                (Some('<'), Some('=')) => { self.at += 2; Some(look(false, false)) }
                (Some('<'), Some('!')) => { self.at += 2; Some(look(false, true)) }
                (Some('<'), _) => {
                    self.at += 1;
                    let mut name = String::new();
                    while let Some(c) = self.peek() { self.at += 1; if c == '>' { break; } name.push(c); }
                    if name.is_empty() || self.names.contains_key(&name) { return self.fail("invalid capture group name"); }
                    self.groups += 1;
                    let index = self.groups;
                    self.names.insert(name, index);
                    let inner = self.alternation()?;
                    if !self.eat(')') { return self.fail("unterminated group"); }
                    return Ok((Node::Group(Box::new(inner), index), true));
                }
                _ => return self.fail("invalid group"),
            };
            let inner = self.alternation()?;
            if !self.eat(')') { return self.fail("unterminated group"); }
            return Ok(match kind {
                None => (inner, true),
                Some((ahead, neg)) => (Node::Look { node: Box::new(inner), ahead, neg }, ahead && !self.unicode),
            });
        }
        self.groups += 1;
        let index = self.groups;
        let inner = self.alternation()?;
        if !self.eat(')') { return self.fail("unterminated group"); }
        Ok((Node::Group(Box::new(inner), index), true))
    }

    fn property(&mut self, negated: bool) -> Result<ClassSet, String> {
        if !self.eat('{') { return self.fail("invalid property name"); }
        let mut name = String::new();
        while let Some(c) = self.peek() { self.at += 1; if c == '}' { break; } name.push(c); }
        let key = name.strip_prefix("General_Category=").or_else(|| name.strip_prefix("gc=")).unwrap_or(&name);
        let pred = match key {
            "L" | "Letter" => Pred::Letter, "N" | "Number" => Pred::Number, "M" | "Mark" | "Combining_Mark" => Pred::Mark, "Nd" | "Decimal_Number" => Pred::Digits,
            "Lu" | "Uppercase_Letter" | "Uppercase" => Pred::Upper, "Ll" | "Lowercase_Letter" | "Lowercase" => Pred::Lower,
            "Extended_Pictographic" | "ExtPict" => Pred::Pictographic, "Emoji_Presentation" | "EPres" => Pred::EmojiPresentation, "Emoji" => Pred::Emoji,
            "Regional_Indicator" | "RI" => Pred::RegionalIndicator, "ID_Start" | "IDS" => Pred::IdStart, "ID_Continue" | "IDC" => Pred::IdContinue,
            "Alphabetic" | "Alpha" => Pred::IdStart, "White_Space" | "space" => Pred::WhiteSpace, "ASCII" => Pred::Ascii, "Any" => Pred::Any,
            _ => return self.fail(&format!("invalid property name {name}")),
        };
        Ok(ClassSet { neg: false, ranges: Vec::new(), preds: vec![(pred, negated)] })
    }

    fn hex(&mut self, width: usize) -> Option<u32> {
        let mut value = 0;
        for offset in 0..width { value = value * 16 + self.peek_at(offset).and_then(|c| digit(c, 16))?; }
        self.at += width;
        Some(value)
    }

    fn escape(&mut self, in_class: bool) -> Result<Escape, String> {
        let Some(c) = self.peek() else { return self.fail("\\ at end of pattern") };
        self.at += 1;
        let class = |pred: Pred, neg: bool| Escape::Set(ClassSet { neg: false, ranges: Vec::new(), preds: vec![(pred, neg)] });
        Ok(match c {
            'd' => class(Pred::Digit, false), 'D' => class(Pred::Digit, true), 'w' => class(Pred::Word, false), 'W' => class(Pred::Word, true),
            's' => class(Pred::Space, false), 'S' => class(Pred::Space, true),
            'p' | 'P' if self.unicode => Escape::Set(self.property(c == 'P')?),
            'b' if in_class => Escape::Char('\u{8}'),
            'b' => Escape::Boundary(false),
            'B' if !in_class => Escape::Boundary(true),
            'n' => Escape::Char('\n'), 'r' => Escape::Char('\r'), 't' => Escape::Char('\t'), 'v' => Escape::Char('\u{b}'), 'f' => Escape::Char('\u{c}'),
            '0' if !self.peek().is_some_and(|d| d.is_ascii_digit()) => Escape::Char('\0'),
            '1'..='9' if !in_class => {
                let start = self.at - 1;
                let mut value: usize = c.to_digit(10).unwrap_or(0) as usize;
                while let Some(d) = self.peek().and_then(|ch| digit(ch, 10)) { value = value.saturating_mul(10).saturating_add(d as usize); self.at += 1; }
                if value <= self.total { Escape::Back(value) } else if self.unicode { return self.fail("invalid escape") } else { self.at = start + 1; Escape::Char(c) }
            }
            'c' => match self.peek() {
                Some(letter) if letter.is_ascii_alphabetic() => { self.at += 1; Escape::Char(char::from_u32(u32::from(letter) % 32).unwrap_or('\0')) }
                _ if self.unicode => return self.fail("invalid unicode escape"),
                _ => { self.at -= 1; Escape::Char('\\') }
            },
            'x' => match self.hex(2) { Some(v) => Escape::Char(char::from_u32(v).unwrap_or('\0')), None if self.unicode => return self.fail("invalid escape"), None => Escape::Char('x') },
            'u' => {
                if self.unicode && self.peek() == Some('{') {
                    self.at += 1;
                    let mut value: u32 = 0;
                    let mut seen = false;
                    while let Some(d) = self.peek().and_then(|ch| digit(ch, 16)) { value = value.saturating_mul(16).saturating_add(d); seen = true; self.at += 1; }
                    if !seen || !self.eat('}') || value > 0x10FFFF { return self.fail("invalid unicode escape"); }
                    Escape::Char(char::from_u32(value).unwrap_or('\u{fffd}'))
                } else {
                    match self.hex(4) {
                        Some(high @ 0xD800..=0xDBFF) if self.peek() == Some('\\') && self.peek_at(1) == Some('u') => {
                            let saved = self.at;
                            self.at += 2;
                            match self.hex(4) {
                                Some(low @ 0xDC00..=0xDFFF) => Escape::Char(char::from_u32(0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)).unwrap_or('\u{fffd}')),
                                _ => { self.at = saved; Escape::Char('\u{fffd}') }
                            }
                        }
                        Some(v) => Escape::Char(char::from_u32(v).unwrap_or('\u{fffd}')),
                        None if self.unicode => return self.fail("invalid unicode escape"),
                        None => Escape::Char('u'),
                    }
                }
            }
            'k' if !in_class && (self.unicode || self.named) => {
                if !self.eat('<') { return self.fail("invalid named reference"); }
                let mut name = String::new();
                while let Some(ch) = self.peek() { self.at += 1; if ch == '>' { break; } name.push(ch); }
                Escape::Named(name)
            }
            '-' if in_class && self.unicode => Escape::Char('-'),
            '^' | '$' | '\\' | '.' | '*' | '+' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '/' => Escape::Char(c),
            _ if self.unicode => return self.fail("invalid escape"),
            _ => Escape::Char(c),
        })
    }

    fn class(&mut self) -> Result<Node, String> {
        self.at += 1;
        let mut set = ClassSet { neg: self.eat('^'), ..ClassSet::default() };
        loop {
            let Some(c) = self.peek() else { return self.fail("unterminated character class") };
            if c == ']' { self.at += 1; break; }
            let low = self.class_atom()?;
            if self.peek() == Some('-') && self.peek_at(1).is_some_and(|next| next != ']') {
                self.at += 1;
                let high = self.class_atom()?;
                match (low, high) {
                    (Escape::Char(a), Escape::Char(b)) => { if a > b { return self.fail("range out of order in character class"); } set.ranges.push((u32::from(a), u32::from(b))); }
                    (a, b) => {
                        if self.unicode { return self.fail("invalid character class"); }
                        for item in [a, Escape::Char('-'), b] { Self::absorb(&mut set, item); }
                    }
                }
            } else { Self::absorb(&mut set, low); }
        }
        self.sets.push(set);
        Ok(Node::Set(self.sets.len() - 1))
    }

    fn absorb(set: &mut ClassSet, item: Escape) {
        match item {
            Escape::Char(c) => set.ranges.push((u32::from(c), u32::from(c))),
            Escape::Set(inner) => set.preds.extend(inner.preds),
            _ => {}
        }
    }

    fn class_atom(&mut self) -> Result<Escape, String> {
        let c = self.peek().unwrap_or('\0');
        self.at += 1;
        if c == '\\' { return self.escape(true); }
        Ok(Escape::Char(c))
    }
}

#[derive(Debug, Clone, Copy)]
enum Atom { Char(char), Any, Set(usize) }

#[derive(Debug)]
enum Inst {
    Atom(Atom, bool), Rep { atom: Atom, min: u32, max: u32, greedy: bool, back: bool }, Split(usize, usize), Jmp(usize), Save(usize), Clear(usize, usize),
    Bol, Eol, WordB(bool), Backref(usize, bool), Look { neg: bool, end: usize }, EmptyStart(usize), EmptyCheck(usize), End,
}

struct Compiler<'a> { prog: Vec<Inst>, names: &'a HashMap<String, usize>, total: usize, regs: usize }

fn can_empty(node: &Node) -> bool {
    match node {
        Node::Char(_) | Node::Any | Node::Set(_) => false,
        Node::Seq(items) => items.iter().all(can_empty),
        Node::Alt(items) => items.iter().any(can_empty),
        Node::Group(inner, _) => can_empty(inner),
        Node::Repeat { node, min, .. } => *min == 0 || can_empty(node),
        _ => true,
    }
}

impl Compiler<'_> {
    fn push(&mut self, inst: Inst) -> Result<usize, String> {
        if self.prog.len() >= PROGRAM_LIMIT { return Err("Invalid regular expression: regular expression too large".to_owned()); }
        self.prog.push(inst);
        Ok(self.prog.len() - 1)
    }

    fn atom(node: &Node) -> Option<Atom> {
        match node { Node::Char(c) => Some(Atom::Char(*c)), Node::Any => Some(Atom::Any), Node::Set(i) => Some(Atom::Set(*i)), _ => None }
    }

    fn emit(&mut self, node: &Node, back: bool) -> Result<(), String> {
        match node {
            Node::Empty => {}
            Node::Char(_) | Node::Any | Node::Set(_) => { if let Some(atom) = Self::atom(node) { self.push(Inst::Atom(atom, back))?; } }
            Node::Seq(items) => { if back { for item in items.iter().rev() { self.emit(item, back)?; } } else { for item in items { self.emit(item, back)?; } } }
            Node::Alt(items) => {
                let mut jumps = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    if index + 1 < items.len() {
                        let split = self.push(Inst::Split(0, 0))?;
                        self.emit(item, back)?;
                        jumps.push(self.push(Inst::Jmp(0))?);
                        let next = self.prog.len();
                        self.prog[split] = Inst::Split(split + 1, next);
                    } else { self.emit(item, back)?; }
                }
                let end = self.prog.len();
                for jump in jumps { self.prog[jump] = Inst::Jmp(end); }
            }
            Node::Group(inner, index) => {
                self.push(Inst::Save(if back { 2 * index + 1 } else { 2 * index }))?;
                self.emit(inner, back)?;
                self.push(Inst::Save(if back { 2 * index } else { 2 * index + 1 }))?;
            }
            Node::Bol => { self.push(Inst::Bol)?; }
            Node::Eol => { self.push(Inst::Eol)?; }
            Node::WordB(neg) => { self.push(Inst::WordB(*neg))?; }
            Node::Back(index) => { self.push(Inst::Backref(*index, back))?; }
            Node::Named(name) => {
                let Some(index) = self.names.get(name).copied().filter(|index| *index <= self.total) else { return Err(format!("Invalid regular expression: invalid named capture referenced {name}")) };
                self.push(Inst::Backref(index, back))?;
            }
            Node::Look { node, ahead, neg } => {
                let look = self.push(Inst::Look { neg: *neg, end: 0 })?;
                self.emit(node, !*ahead)?;
                self.push(Inst::End)?;
                let end = self.prog.len();
                self.prog[look] = Inst::Look { neg: *neg, end };
            }
            Node::Repeat { node, min, max, greedy, first, count } => self.repeat(node, *min, *max, *greedy, (*first, *count), back)?,
        }
        Ok(())
    }

    fn copy(&mut self, node: &Node, groups: (usize, usize), back: bool, check: Option<usize>) -> Result<(), String> {
        if let Some(reg) = check { self.push(Inst::EmptyStart(reg))?; }
        if groups.1 > 0 { self.push(Inst::Clear(groups.0, groups.1))?; }
        self.emit(node, back)?;
        if let Some(reg) = check { self.push(Inst::EmptyCheck(reg))?; }
        Ok(())
    }

    fn repeat(&mut self, node: &Node, min: u32, max: u32, greedy: bool, groups: (usize, usize), back: bool) -> Result<(), String> {
        if max == 0 { return Ok(()); }
        if let Some(atom) = Self::atom(node) { self.push(Inst::Rep { atom, min, max, greedy, back })?; return Ok(()); }
        let empty = can_empty(node);
        for _ in 0..min { self.copy(node, groups, back, None)?; }
        if max == INF {
            let check = if empty { self.regs += 1; Some(self.regs - 1) } else { None };
            let top = self.push(Inst::Split(0, 0))?;
            self.copy(node, groups, back, check)?;
            self.push(Inst::Jmp(top))?;
            let exit = self.prog.len();
            self.prog[top] = if greedy { Inst::Split(top + 1, exit) } else { Inst::Split(exit, top + 1) };
        } else {
            let mut holes = Vec::new();
            for _ in min..max {
                holes.push(self.push(Inst::Split(0, 0))?);
                let check = if empty { let value = self.regs; self.regs += 1; Some(value) } else { None };
                self.copy(node, groups, back, check)?;
            }
            let end = self.prog.len();
            for hole in holes { self.prog[hole] = if greedy { Inst::Split(hole + 1, end) } else { Inst::Split(end, hole + 1) }; }
        }
        Ok(())
    }
}

enum Entry { Branch(usize, usize), Cap(usize, usize), Reg(usize, usize), Greedy { pc: usize, pos: usize, min_pos: usize, back: bool }, Lazy { rep: usize, pos: usize, remaining: u32 } }

struct State<'a> { text: &'a str, caps: Vec<usize>, regs: Vec<usize>, stack: Vec<Entry> }

/// 🧩️ A compiled expression; cheap to share between threads.
pub struct Regex { prog: Vec<Inst>, sets: Vec<ClassSet>, icase: bool, multiline: bool, dotall: bool, groups: usize, regs: usize }

fn read(text: &str, pos: usize, back: bool) -> Option<(char, usize)> {
    if back { let c = text[..pos].chars().next_back()?; Some((c, pos - c.len_utf8())) } else { let c = text[pos..].chars().next()?; Some((c, pos + c.len_utf8())) }
}

impl Regex {
    /// 🔨️ Compiles a pattern; flags are a subset of `gimsuy` (`g` and `y` are expressed by the method used).
    pub fn new(pattern: &str, flags: &str) -> Result<Regex, String> {
        if let Some(bad) = flags.chars().find(|c| !"gimsuy".contains(*c)) { return Err(format!("Invalid flags supplied to RegExp constructor '{bad}'")); }
        let mut parser = Parser { chars: pattern.chars().collect(), at: 0, unicode: flags.contains('u'), total: 0, named: false, groups: 0, names: HashMap::new(), sets: Vec::new() };
        parser.prescan();
        let root = parser.alternation()?;
        if parser.at < parser.chars.len() { return parser.fail("unmatched ')'"); }
        let mut compiler = Compiler { prog: Vec::new(), names: &parser.names, total: parser.groups, regs: 0 };
        compiler.emit(&root, false)?;
        compiler.push(Inst::End)?;
        let regs = compiler.regs;
        let prog = compiler.prog;
        Ok(Regex { prog, sets: parser.sets, icase: flags.contains('i'), multiline: flags.contains('m'), dotall: flags.contains('s'), groups: parser.groups + 1, regs })
    }

    fn atom_matches(&self, atom: Atom, c: char) -> bool {
        match atom {
            Atom::Char(expected) => c == expected || (self.icase && lower1(c) == lower1(expected)),
            Atom::Any => self.dotall || !is_terminator(c),
            Atom::Set(index) => self.sets[index].test(c, self.icase),
        }
    }

    fn step(&self, atom: Atom, text: &str, pos: usize, back: bool) -> Option<usize> {
        let (c, next) = read(text, pos, back)?;
        self.atom_matches(atom, c).then_some(next)
    }

    fn unwind(state: &mut State<'_>, base: usize) {
        while state.stack.len() > base {
            match state.stack.pop() { Some(Entry::Cap(index, old)) => state.caps[index] = old, Some(Entry::Reg(index, old)) => state.regs[index] = old, _ => {} }
        }
    }

    fn backref(&self, state: &State<'_>, index: usize, pos: usize, back: bool) -> Option<usize> {
        let (start, end) = (state.caps[2 * index], state.caps[2 * index + 1]);
        if start == NONE || end == NONE { return Some(pos); }
        let captured = &state.text[start..end];
        let mut cursor = pos;
        let mut chars: Box<dyn Iterator<Item = char>> = if back { Box::new(captured.chars().rev()) } else { Box::new(captured.chars()) };
        for expected in &mut chars {
            let (c, next) = read(state.text, cursor, back)?;
            if !(c == expected || (self.icase && lower1(c) == lower1(expected))) { return None; }
            cursor = next;
        }
        Some(cursor)
    }

    fn run(&self, state: &mut State<'_>, mut pc: usize, mut pos: usize, base: usize) -> Option<usize> {
        loop {
            let ok = match &self.prog[pc] {
                Inst::End => return Some(pos),
                Inst::Atom(atom, back) => match self.step(*atom, state.text, pos, *back) { Some(next) => { pos = next; pc += 1; true } None => false },
                Inst::Rep { atom, min, max, greedy, back } => {
                    let (mut cur, mut count, mut min_pos) = (pos, 0u32, pos);
                    if *greedy {
                        while count < *max {
                            let Some(next) = self.step(*atom, state.text, cur, *back) else { break };
                            cur = next;
                            count += 1;
                            if count == *min { min_pos = cur; }
                        }
                        if count < *min { false } else {
                            if cur != min_pos { state.stack.push(Entry::Greedy { pc: pc + 1, pos: cur, min_pos, back: *back }); }
                            pos = cur;
                            pc += 1;
                            true
                        }
                    } else {
                        while count < *min {
                            let Some(next) = self.step(*atom, state.text, cur, *back) else { break };
                            cur = next;
                            count += 1;
                        }
                        if count < *min { false } else {
                            if *max > *min { state.stack.push(Entry::Lazy { rep: pc, pos: cur, remaining: if *max == INF { INF } else { *max - *min } }); }
                            pos = cur;
                            pc += 1;
                            true
                        }
                    }
                }
                Inst::Split(first, second) => { state.stack.push(Entry::Branch(*second, pos)); pc = *first; true }
                Inst::Jmp(target) => { pc = *target; true }
                Inst::Save(index) => { state.stack.push(Entry::Cap(*index, state.caps[*index])); state.caps[*index] = pos; pc += 1; true }
                Inst::Clear(first, count) => {
                    for index in 2 * first..2 * (first + count) { if state.caps[index] != NONE { state.stack.push(Entry::Cap(index, state.caps[index])); state.caps[index] = NONE; } }
                    pc += 1;
                    true
                }
                Inst::Bol => { let ok = pos == 0 || (self.multiline && state.text[..pos].chars().next_back().is_some_and(is_terminator)); pc += 1; ok }
                Inst::Eol => { let ok = pos == state.text.len() || (self.multiline && state.text[pos..].chars().next().is_some_and(is_terminator)); pc += 1; ok }
                Inst::WordB(neg) => {
                    let before = state.text[..pos].chars().next_back().is_some_and(is_word);
                    let after = state.text[pos..].chars().next().is_some_and(is_word);
                    pc += 1;
                    (before != after) != *neg
                }
                Inst::Backref(index, back) => match self.backref(state, *index, pos, *back) { Some(next) => { pos = next; pc += 1; true } None => false },
                Inst::EmptyStart(reg) => { state.stack.push(Entry::Reg(*reg, state.regs[*reg])); state.regs[*reg] = pos; pc += 1; true }
                Inst::EmptyCheck(reg) => { let ok = state.regs[*reg] != pos; pc += 1; ok }
                Inst::Look { neg, end } => {
                    let inner = state.stack.len();
                    let found = self.run(state, pc + 1, pos, inner).is_some();
                    match (found, *neg) {
                        (true, false) => {
                            let tail = state.stack.split_off(inner);
                            state.stack.extend(tail.into_iter().filter(|entry| matches!(entry, Entry::Cap(..) | Entry::Reg(..))));
                            pc = *end;
                            true
                        }
                        (true, true) => { Self::unwind(state, inner); false }
                        (false, false) => false,
                        (false, true) => { pc = *end; true }
                    }
                }
            };
            if ok { continue; }
            loop {
                if state.stack.len() <= base { return None; }
                match state.stack.pop() {
                    Some(Entry::Branch(next, at)) => { pc = next; pos = at; break; }
                    Some(Entry::Cap(index, old)) => state.caps[index] = old,
                    Some(Entry::Reg(index, old)) => state.regs[index] = old,
                    Some(Entry::Greedy { pc: next, pos: at, min_pos, back }) => {
                        let Some((_, retreat)) = read(state.text, at, !back) else { continue };
                        if retreat != min_pos { state.stack.push(Entry::Greedy { pc: next, pos: retreat, min_pos, back }); }
                        pc = next;
                        pos = retreat;
                        break;
                    }
                    Some(Entry::Lazy { rep, pos: at, remaining }) => {
                        let Inst::Rep { atom, back, .. } = &self.prog[rep] else { continue };
                        let Some(next) = self.step(*atom, state.text, at, *back) else { continue };
                        let left = if remaining == INF { INF } else { remaining - 1 };
                        if left > 0 { state.stack.push(Entry::Lazy { rep, pos: next, remaining: left }); }
                        pc = rep + 1;
                        pos = next;
                        break;
                    }
                    None => return None,
                }
            }
        }
    }

    /// 📌️ Sticky attempt at exactly the byte offset `at`.
    pub fn match_at(&self, haystack: &str, at: usize) -> Option<Match> {
        if at > haystack.len() || !haystack.is_char_boundary(at) { return None; }
        let mut state = State { text: haystack, caps: vec![NONE; 2 * self.groups], regs: vec![NONE; self.regs], stack: Vec::new() };
        let end = self.run(&mut state, 0, at, 0)?;
        let mut groups = vec![Some((at, end))];
        groups.extend((1..self.groups).map(|index| { let (start, stop) = (state.caps[2 * index], state.caps[2 * index + 1]); (start != NONE && stop != NONE).then_some((start.min(stop), start.max(stop))) }));
        Some(Match { start: at, end, groups })
    }

    /// 🔎️ First match whose start is at or after the byte offset `from`.
    pub fn find_at(&self, haystack: &str, from: usize) -> Option<Match> {
        let mut at = from;
        if at > haystack.len() { return None; }
        while !haystack.is_char_boundary(at) { at += 1; }
        loop {
            if let Some(found) = self.match_at(haystack, at) { return Some(found); }
            at += haystack[at..].chars().next()?.len_utf8();
        }
    }

    /// ❓️ `RegExp.test` without the global flag.
    pub fn is_match(&self, haystack: &str) -> bool { self.find_at(haystack, 0).is_some() }

    /// 🔁️ Every match, advancing by one code point after an empty match.
    pub fn find_iter(&self, haystack: &str) -> Vec<Match> {
        let (mut found, mut from) = (Vec::new(), 0);
        while let Some(next) = self.find_at(haystack, from) {
            let end = next.end;
            let empty = next.end == next.start;
            found.push(next);
            from = if empty { match haystack[end..].chars().next() { Some(c) => end + c.len_utf8(), None => break } } else { end };
        }
        found
    }

    fn splice(haystack: &str, matches: &[Match], replacement: &mut dyn FnMut(&Match) -> String) -> String {
        let (mut out, mut last) = (String::new(), 0);
        for found in matches { out.push_str(&haystack[last..found.start]); out.push_str(&replacement(found)); last = found.end; }
        out.push_str(&haystack[last..]);
        out
    }

    /// ✏️ `String.replace(/re/g, fn)`.
    pub fn replace_all(&self, haystack: &str, replacement: &mut dyn FnMut(&Match) -> String) -> String { Self::splice(haystack, &self.find_iter(haystack), replacement) }

    /// ✏️ `String.replace(/re/, fn)`.
    pub fn replace_first(&self, haystack: &str, replacement: &mut dyn FnMut(&Match) -> String) -> String {
        let first: Vec<Match> = self.find_at(haystack, 0).into_iter().collect();
        Self::splice(haystack, &first, replacement)
    }

    /// ✂️ `String.split(regex)`, captures included; an unmatched capture becomes the empty string.
    pub fn split(&self, haystack: &str) -> Vec<String> {
        if haystack.is_empty() { return if self.match_at(haystack, 0).is_some() { Vec::new() } else { vec![String::new()] }; }
        let (mut out, mut last, mut at) = (Vec::new(), 0, 0);
        while at < haystack.len() {
            match self.match_at(haystack, at) {
                Some(found) if found.end.min(haystack.len()) != last => {
                    out.push(haystack[last..at].to_owned());
                    out.extend(found.groups.iter().skip(1).map(|group| group.map_or(String::new(), |(start, end)| haystack[start..end].to_owned())));
                    last = found.end;
                    at = last;
                }
                _ => at += haystack[at..].chars().next().map_or(1, char::len_utf8),
            }
        }
        out.push(haystack[last..].to_owned());
        out
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
