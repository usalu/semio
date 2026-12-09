//! 🔤️ A small backtracking pattern matcher for the one regular expression a twin dialect declares (`recordPrefix`): literals, `.`, `^`, `$`, classes, `\d \w \s`, groups, alternation and the greedy quantifiers `* + ?`.
//! @see https://262.ecma-international.org/15.0/#sec-regexp-regular-expression-objects

use crate::json::{is_space, is_word};

enum Item { Single(char), Range(char, char), Digit(bool), Word(bool), Space(bool) }

enum Atom {
    Char(char),
    Any,
    Class(Vec<Item>, bool),
    Item(Item),
    Start,
    End,
    Group(Vec<Vec<Piece>>),
}

struct Piece { atom: Atom, min: usize, max: Option<usize> }

/// 🧩️ A compiled pattern.
pub struct Pattern { alternatives: Vec<Vec<Piece>> }

struct Source { chars: Vec<char>, at: usize }

impl Source {
    fn peek(&self) -> Option<char> { self.chars.get(self.at).copied() }

    fn alternatives(&mut self, nested: bool) -> Result<Vec<Vec<Piece>>, String> {
        let mut result = vec![Vec::new()];
        while let Some(character) = self.peek() {
            match character {
                ')' if nested => break,
                ')' => return Err("unmatched )".to_owned()),
                '|' => { self.at += 1; result.push(Vec::new()); }
                _ => {
                    let atom = self.atom()?;
                    let (min, max) = match self.peek() {
                        Some('*') => { self.at += 1; (0, None) }
                        Some('+') => { self.at += 1; (1, None) }
                        Some('?') => { self.at += 1; (0, Some(1)) }
                        _ => (1, Some(1)),
                    };
                    if matches!(self.peek(), Some('*' | '+' | '?' | '{')) { return Err("unsupported quantifier".to_owned()); }
                    result.last_mut().map(|row| row.push(Piece { atom, min, max }));
                }
            }
        }
        Ok(result)
    }

    fn escape(&mut self) -> Result<Item, String> {
        let character = self.peek().ok_or("dangling escape")?;
        self.at += 1;
        Ok(match character {
            'd' => Item::Digit(true), 'D' => Item::Digit(false), 'w' => Item::Word(true), 'W' => Item::Word(false), 's' => Item::Space(true), 'S' => Item::Space(false),
            'n' => Item::Single('\n'), 'r' => Item::Single('\r'), 't' => Item::Single('\t'),
            other if other.is_ascii_alphanumeric() => return Err(format!("unsupported escape \\{other}")),
            other => Item::Single(other),
        })
    }

    fn atom(&mut self) -> Result<Atom, String> {
        let character = self.peek().ok_or("unexpected end")?;
        self.at += 1;
        match character {
            '^' => Ok(Atom::Start),
            '$' => Ok(Atom::End),
            '.' => Ok(Atom::Any),
            '\\' => Ok(Atom::Item(self.escape()?)),
            '(' => {
                if self.chars[self.at..].starts_with(&['?', ':']) { self.at += 2; }
                let inner = self.alternatives(true)?;
                if self.peek() != Some(')') { return Err("unterminated group".to_owned()); }
                self.at += 1;
                Ok(Atom::Group(inner))
            }
            '[' => {
                let negated = self.peek() == Some('^');
                if negated { self.at += 1; }
                let mut items = Vec::new();
                loop {
                    let next = self.peek().ok_or("unterminated class")?;
                    self.at += 1;
                    if next == ']' { break; }
                    let item = if next == '\\' { self.escape()? } else { Item::Single(next) };
                    if let (Item::Single(low), Some('-')) = (&item, self.peek()) {
                        if self.chars.get(self.at + 1).is_some_and(|after| *after != ']') {
                            self.at += 1;
                            let high = self.peek().ok_or("unterminated class")?;
                            self.at += 1;
                            items.push(Item::Range(*low, high));
                            continue;
                        }
                    }
                    items.push(item);
                }
                Ok(Atom::Class(items, negated))
            }
            '*' | '+' | '?' | '{' | '}' | ']' => Err(format!("unsupported token {character}")),
            other => Ok(Atom::Char(other)),
        }
    }
}

fn item_matches(item: &Item, character: char) -> bool {
    match item {
        Item::Single(expected) => *expected == character,
        Item::Range(low, high) => *low <= character && character <= *high,
        Item::Digit(positive) => character.is_ascii_digit() == *positive,
        Item::Word(positive) => is_word(character) == *positive,
        Item::Space(positive) => is_space(character) == *positive,
    }
}

fn run_atom(atom: &Atom, text: &[char], at: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
    match atom {
        Atom::Start => at == 0 && next(at),
        Atom::End => at == text.len() && next(at),
        Atom::Char(expected) => text.get(at) == Some(expected) && next(at + 1),
        Atom::Any => text.get(at).is_some_and(|character| !crate::json::is_line_end(*character)) && next(at + 1),
        Atom::Item(item) => text.get(at).is_some_and(|character| item_matches(item, *character)) && next(at + 1),
        Atom::Class(items, negated) => text.get(at).is_some_and(|character| items.iter().any(|item| item_matches(item, *character)) != *negated) && next(at + 1),
        Atom::Group(alternatives) => alternatives.iter().any(|row| run_row(row, text, at, next)),
    }
}

fn run_piece(piece: &Piece, count: usize, text: &[char], at: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
    if piece.max.is_none_or(|limit| count < limit) {
        let advanced = run_atom(&piece.atom, text, at, &mut |to| (to != at || count < piece.min) && run_piece(piece, count + 1, text, to, next));
        if advanced { return true; }
    }
    count >= piece.min && next(at)
}

fn run_row(row: &[Piece], text: &[char], at: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
    match row.split_first() {
        None => next(at),
        Some((piece, rest)) => run_piece(piece, 0, text, at, &mut |to| run_row(rest, text, to, next)),
    }
}

impl Pattern {
    /// 🛠️ Compiles the source of a pattern, refusing syntax this matcher does not implement.
    pub fn compile(source: &str) -> Result<Pattern, String> {
        let mut reader = Source { chars: source.chars().collect(), at: 0 };
        let alternatives = reader.alternatives(false)?;
        Ok(Pattern { alternatives })
    }

    /// 🔎️ The text of the leftmost match, as `RegExp.prototype.exec(text)?.[0]`.
    pub fn first_match(&self, text: &str) -> Option<String> {
        let chars: Vec<char> = text.chars().collect();
        for start in 0..=chars.len() {
            let mut end = None;
            if self.alternatives.iter().any(|row| run_row(row, &chars, start, &mut |to| { end = Some(to); true })) {
                return end.map(|to| chars[start..to].iter().collect());
            }
        }
        None
    }
}
