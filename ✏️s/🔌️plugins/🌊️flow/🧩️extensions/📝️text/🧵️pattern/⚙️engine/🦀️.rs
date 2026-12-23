//! ⚙️ Regular expressions matched by simulating all alternatives at once (Pike's machine), so the time grows with text length times pattern length and never with backtracking.
//!
//! Subset, over Unicode scalar values: literals, `.`, `[…]` and `[^…]` with ranges, `\d` (ASCII digits), `\w` (letters, digits, `_`), `\s` and their
//! negations, `\b` `\B`, `\t` `\n` `\r` `\uHHHH` `\u{H…}`, `^` `$`, `(…)`, `(?:…)`, `(?<name>…)`, `|`, `*` `+` `?` `{n}` `{n,}` `{n,m}` and their lazy forms.
//! Flags: `i` ignores case, `m` lets `^` `$` match at every line, `s` lets `.` match line breaks. Back references and look-around are refused.
//! @see https://swtch.com/~rsc/regexp/regexp2.html

use super::super::work::{refuse, Tick};
use neural_engine::EvalError;
use std::sync::Arc;

const PATTERN_LIMIT: usize = 2000;
const PROGRAM_LIMIT: usize = 8000;
const NESTING_LIMIT: usize = 64;
const GROUP_LIMIT: usize = 32;
const REPEAT_LIMIT: usize = 1000;
/// 🕳️ A capture slot that no thread has passed.
pub const UNSET: usize = usize::MAX;

#[derive(Clone, Copy)]
enum Kind {
    Digit,
    Word,
    Space,
}

impl Kind {
    fn holds(self, character: char) -> bool {
        match self {
            Self::Digit => character.is_ascii_digit(),
            Self::Word => character.is_alphanumeric() || character == '_',
            Self::Space => character.is_whitespace(),
        }
    }
}

#[derive(Clone)]
struct Class {
    ranges: Vec<(char, char)>,
    kinds: Vec<(Kind, bool)>,
    negated: bool,
}

fn fold(character: char) -> char {
    let upper = character.to_uppercase().next().unwrap_or(character);
    upper.to_lowercase().next().unwrap_or(upper)
}

impl Class {
    fn holds(&self, character: char, ignore_case: bool) -> bool {
        let inside = |character: char| self.ranges.iter().any(|&(low, high)| low <= character && character <= high) || self.kinds.iter().any(|&(kind, negated)| kind.holds(character) != negated);
        let found = inside(character) || (ignore_case && (inside(fold(character)) || character.to_uppercase().next().is_some_and(inside)));
        found != self.negated
    }
}

#[derive(Clone)]
enum Node {
    Literal(char),
    Any,
    Set(Class),
    Start,
    End,
    Boundary(bool),
    Sequence(Vec<Node>),
    Choice(Vec<Node>),
    Group(Option<usize>, Box<Node>),
    Repeat(Box<Node>, usize, Option<usize>, bool),
}

struct Parser {
    characters: Vec<char>,
    at: usize,
    groups: usize,
    names: Vec<(String, usize)>,
    depth: usize,
}

impl Parser {
    fn fail(&self, message: &str, at: usize) -> EvalError {
        refuse(format!("pattern: {message} at character {}", at + 1))
    }

    fn peek(&self) -> Option<char> {
        self.characters.get(self.at).copied()
    }

    fn take(&mut self, expected: char) -> bool {
        let found = self.peek() == Some(expected);
        self.at += usize::from(found);
        found
    }

    fn choice(&mut self) -> Result<Node, EvalError> {
        let mut branches = vec![self.sequence()?];
        while self.take('|') {
            branches.push(self.sequence()?);
        }
        Ok(if branches.len() == 1 { branches.swap_remove(0) } else { Node::Choice(branches) })
    }

    fn sequence(&mut self) -> Result<Node, EvalError> {
        let mut nodes = Vec::new();
        while let Some(next) = self.peek() {
            if matches!(next, '|' | ')') {
                break;
            }
            let at = self.at;
            let atom = self.atom()?;
            nodes.push(self.quantified(atom, at)?);
        }
        Ok(Node::Sequence(nodes))
    }

    fn number(&mut self) -> Option<usize> {
        let from = self.at;
        while self.peek().is_some_and(|character| character.is_ascii_digit()) {
            self.at += 1;
        }
        self.characters[from..self.at].iter().collect::<String>().parse().ok()
    }

    fn counts(&mut self) -> Option<(usize, Option<usize>)> {
        let low = self.number()?;
        let high = if self.take(',') { if self.peek() == Some('}') { None } else { Some(self.number()?) } } else { Some(low) };
        self.take('}').then_some((low, high))
    }

    fn quantified(&mut self, atom: Node, atom_at: usize) -> Result<Node, EvalError> {
        let at = self.at;
        let (low, high) = if self.take('*') {
            (0, None)
        } else if self.take('+') {
            (1, None)
        } else if self.take('?') {
            (0, Some(1))
        } else if self.take('{') {
            self.counts().ok_or_else(|| self.fail("incomplete repetition", at))?
        } else {
            return Ok(atom);
        };
        if matches!(atom, Node::Start | Node::End | Node::Boundary(_)) {
            return Err(self.fail("nothing to repeat", atom_at));
        }
        if low > REPEAT_LIMIT || high.is_some_and(|high| high > REPEAT_LIMIT) {
            return Err(self.fail("more than 1000 repetitions", at));
        }
        if high.is_some_and(|high| high < low) {
            return Err(self.fail("repetition bounds out of order", at));
        }
        let greedy = !self.take('?');
        if matches!(self.peek(), Some('*' | '+' | '?' | '{')) {
            return Err(self.fail("nothing to repeat", self.at));
        }
        Ok(Node::Repeat(Box::new(atom), low, high, greedy))
    }

    fn atom(&mut self) -> Result<Node, EvalError> {
        let at = self.at;
        let character = self.characters[at];
        self.at += 1;
        Ok(match character {
            '.' => Node::Any,
            '^' => Node::Start,
            '$' => Node::End,
            '(' => self.group(at)?,
            '[' => Node::Set(self.class(at)?),
            '\\' => self.escape(at)?,
            '*' | '+' | '?' | '{' => return Err(self.fail("nothing to repeat", at)),
            ']' | '}' => return Err(self.fail(&format!("unmatched {character}"), at)),
            _ => Node::Literal(character),
        })
    }

    fn group(&mut self, at: usize) -> Result<Node, EvalError> {
        let mut capture = true;
        let mut name = None;
        if self.take('?') {
            if self.take(':') {
                capture = false;
            } else if self.take('<') && !matches!(self.peek(), Some('=' | '!')) {
                let from = self.at;
                while self.peek().is_some_and(|character| character.is_alphanumeric() || character == '_') {
                    self.at += 1;
                }
                let found: String = self.characters[from..self.at].iter().collect();
                if found.is_empty() || !self.take('>') {
                    return Err(self.fail("incomplete group name", at));
                }
                if self.names.iter().any(|(existing, _)| *existing == found) {
                    return Err(self.fail("group name used twice", at));
                }
                name = Some(found);
            } else {
                return Err(self.fail("look-around is not supported", at));
            }
        }
        let index = if capture {
            if self.groups == GROUP_LIMIT {
                return Err(self.fail("more than 32 groups", at));
            }
            self.groups += 1;
            Some(self.groups)
        } else {
            None
        };
        if let (Some(name), Some(index)) = (name, index) {
            self.names.push((name, index));
        }
        self.depth += 1;
        if self.depth > NESTING_LIMIT {
            return Err(self.fail("groups nested too deeply", at));
        }
        let inner = self.choice()?;
        self.depth -= 1;
        if !self.take(')') {
            return Err(self.fail("unclosed group", at));
        }
        Ok(Node::Group(index, Box::new(inner)))
    }

    fn hexadecimal(&mut self, at: usize) -> Result<char, EvalError> {
        let braced = self.take('{');
        let from = self.at;
        while self.peek().is_some_and(|character| character.is_ascii_hexdigit()) && (braced || self.at - from < 4) {
            self.at += 1;
        }
        let digits: String = self.characters[from..self.at].iter().collect();
        let complete = if braced { self.take('}') } else { digits.len() == 4 };
        u32::from_str_radix(&digits, 16).ok().filter(|_| complete).and_then(char::from_u32).ok_or_else(|| self.fail("invalid code point", at))
    }

    fn escaped(&mut self, at: usize) -> Result<Result<char, (Kind, bool)>, EvalError> {
        let character = self.peek().ok_or_else(|| self.fail("trailing backslash", at))?;
        self.at += 1;
        Ok(match character {
            'd' | 'D' => Err((Kind::Digit, character == 'D')),
            'w' | 'W' => Err((Kind::Word, character == 'W')),
            's' | 'S' => Err((Kind::Space, character == 'S')),
            't' => Ok('\t'),
            'n' => Ok('\n'),
            'r' => Ok('\r'),
            'u' => Ok(self.hexadecimal(at)?),
            '1'..='9' | 'k' => return Err(self.fail("back references are not supported", at)),
            _ if character.is_alphanumeric() => return Err(self.fail("unknown escape", at)),
            _ => Ok(character),
        })
    }

    fn escape(&mut self, at: usize) -> Result<Node, EvalError> {
        if self.take('b') {
            return Ok(Node::Boundary(false));
        }
        if self.take('B') {
            return Ok(Node::Boundary(true));
        }
        Ok(match self.escaped(at)? {
            Ok(character) => Node::Literal(character),
            Err(kind) => Node::Set(Class { ranges: Vec::new(), kinds: vec![kind], negated: false }),
        })
    }

    fn member(&mut self, open: usize) -> Result<Result<char, (Kind, bool)>, EvalError> {
        let at = self.at;
        let character = self.peek().ok_or_else(|| self.fail("unclosed character class", open))?;
        self.at += 1;
        if character == '\\' { self.escaped(at) } else { Ok(Ok(character)) }
    }

    fn class(&mut self, open: usize) -> Result<Class, EvalError> {
        let mut class = Class { ranges: Vec::new(), kinds: Vec::new(), negated: self.take('^') };
        while !self.take(']') {
            let at = self.at;
            match self.member(open)? {
                Err(kind) => class.kinds.push(kind),
                Ok(low) => {
                    if self.peek() == Some('-') && self.characters.get(self.at + 1).is_some_and(|&next| next != ']') {
                        self.at += 1;
                        let high = self.member(open)?.map_err(|_| self.fail("a range needs two characters", at))?;
                        if high < low {
                            return Err(self.fail("range out of order", at));
                        }
                        class.ranges.push((low, high));
                    } else {
                        class.ranges.push((low, low));
                    }
                }
            }
        }
        Ok(class)
    }
}

enum Instruction {
    Literal(char),
    Any,
    Set(Class),
    Start,
    End,
    Boundary(bool),
    Split(usize, usize),
    Jump(usize),
    Save(usize),
    Match,
}

fn emit(program: &mut Vec<Instruction>, instruction: Instruction) -> Result<usize, EvalError> {
    if program.len() == PROGRAM_LIMIT {
        return Err(refuse("pattern: too large once its repetitions are written out"));
    }
    program.push(instruction);
    Ok(program.len() - 1)
}

fn split(greedy: bool, into: usize, past: usize) -> Instruction {
    if greedy { Instruction::Split(into, past) } else { Instruction::Split(past, into) }
}

fn compile(node: &Node, program: &mut Vec<Instruction>) -> Result<(), EvalError> {
    match node {
        Node::Literal(character) => drop(emit(program, Instruction::Literal(*character))?),
        Node::Any => drop(emit(program, Instruction::Any)?),
        Node::Set(class) => drop(emit(program, Instruction::Set(class.clone()))?),
        Node::Start => drop(emit(program, Instruction::Start)?),
        Node::End => drop(emit(program, Instruction::End)?),
        Node::Boundary(negated) => drop(emit(program, Instruction::Boundary(*negated))?),
        Node::Sequence(nodes) => {
            for node in nodes {
                compile(node, program)?;
            }
        }
        Node::Choice(branches) => {
            let mut ends = Vec::new();
            for (index, branch) in branches.iter().enumerate() {
                if index + 1 == branches.len() {
                    compile(branch, program)?;
                } else {
                    let fork = emit(program, Instruction::Jump(0))?;
                    compile(branch, program)?;
                    ends.push(emit(program, Instruction::Jump(0))?);
                    program[fork] = Instruction::Split(fork + 1, program.len());
                }
            }
            for end in ends {
                program[end] = Instruction::Jump(program.len());
            }
        }
        Node::Group(index, inner) => {
            if let Some(index) = index {
                emit(program, Instruction::Save(2 * index))?;
            }
            compile(inner, program)?;
            if let Some(index) = index {
                emit(program, Instruction::Save(2 * index + 1))?;
            }
        }
        Node::Repeat(inner, low, high, greedy) => {
            for _ in 0..*low {
                compile(inner, program)?;
            }
            match high {
                None => {
                    let fork = emit(program, Instruction::Jump(0))?;
                    compile(inner, program)?;
                    emit(program, Instruction::Jump(fork))?;
                    program[fork] = split(*greedy, fork + 1, program.len());
                }
                Some(high) => {
                    let mut forks = Vec::new();
                    for _ in *low..*high {
                        forks.push(emit(program, Instruction::Jump(0))?);
                        compile(inner, program)?;
                    }
                    for fork in forks {
                        program[fork] = split(*greedy, fork + 1, program.len());
                    }
                }
            }
        }
    }
    Ok(())
}

/// 🧵️ A compiled pattern.
pub struct Pattern {
    program: Vec<Instruction>,
    pub groups: usize,
    pub names: Vec<(String, usize)>,
    ignore_case: bool,
    multiline: bool,
    dot_all: bool,
}

struct Threads {
    list: Vec<(usize, Arc<Vec<usize>>)>,
    seen: Vec<usize>,
    mark: usize,
}

impl Threads {
    fn clear(&mut self) {
        self.list.clear();
        self.mark += 1;
    }
}

impl Pattern {
    /// 🏗️ Parses and compiles a pattern with its flags.
    pub fn new(pattern: &str, flags: &str) -> Result<Self, EvalError> {
        if let Some(flag) = flags.chars().find(|flag| !matches!(flag, 'i' | 'm' | 's')) {
            return Err(refuse(format!("flags: {flag} is not one of i, m, s")));
        }
        let characters: Vec<char> = pattern.chars().take(PATTERN_LIMIT + 1).collect();
        if characters.len() > PATTERN_LIMIT {
            return Err(refuse("pattern: longer than 2000 characters"));
        }
        let mut parser = Parser { characters, at: 0, groups: 0, names: Vec::new(), depth: 0 };
        let tree = parser.choice()?;
        if parser.at < parser.characters.len() {
            return Err(parser.fail("unmatched )", parser.at));
        }
        let mut program = vec![Instruction::Save(0)];
        compile(&tree, &mut program)?;
        emit(&mut program, Instruction::Save(1))?;
        emit(&mut program, Instruction::Match)?;
        Ok(Self { program, groups: parser.groups, names: parser.names, ignore_case: flags.contains('i'), multiline: flags.contains('m'), dot_all: flags.contains('s') })
    }

    /// ⚖️ Instructions of the compiled pattern, the work spent per character at most.
    pub fn size(&self) -> usize {
        self.program.len()
    }

    fn follow(&self, threads: &mut Threads, start: usize, captures: Arc<Vec<usize>>, text: &str, at: usize) {
        let mut pending = vec![(start, captures)];
        while let Some((counter, mut captures)) = pending.pop() {
            if threads.seen[counter] == threads.mark {
                continue;
            }
            threads.seen[counter] = threads.mark;
            let previous = || text[..at].chars().next_back();
            let next = || text[at..].chars().next();
            match &self.program[counter] {
                Instruction::Jump(to) => pending.push((*to, captures)),
                Instruction::Split(first, second) => {
                    pending.push((*second, captures.clone()));
                    pending.push((*first, captures));
                }
                Instruction::Save(slot) => {
                    Arc::make_mut(&mut captures)[*slot] = at;
                    pending.push((counter + 1, captures));
                }
                Instruction::Start => {
                    if at == 0 || (self.multiline && previous() == Some('\n')) {
                        pending.push((counter + 1, captures));
                    }
                }
                Instruction::End => {
                    if at == text.len() || (self.multiline && next() == Some('\n')) {
                        pending.push((counter + 1, captures));
                    }
                }
                Instruction::Boundary(negated) => {
                    let word = |character: Option<char>| character.is_some_and(|character| Kind::Word.holds(character));
                    if (word(previous()) != word(next())) != *negated {
                        pending.push((counter + 1, captures));
                    }
                }
                _ => threads.list.push((counter, captures)),
            }
        }
    }

    fn consumes(&self, instruction: &Instruction, character: char) -> bool {
        match instruction {
            Instruction::Literal(expected) => *expected == character || (self.ignore_case && fold(*expected) == fold(character)),
            Instruction::Any => self.dot_all || !matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}'),
            Instruction::Set(class) => class.holds(character, self.ignore_case),
            _ => false,
        }
    }

    /// 🔎️ The leftmost match at or after `from` as byte offsets per slot, preferring what a backtracking engine would find first.
    pub async fn find(&self, text: &str, from: usize, tick: &Tick) -> Option<Vec<usize>> {
        let empty = Arc::new(vec![UNSET; 2 * (self.groups + 1)]);
        let mut current = Threads { list: Vec::new(), seen: vec![0; self.program.len()], mark: 1 };
        let mut following = Threads { list: Vec::new(), seen: vec![0; self.program.len()], mark: 1 };
        let mut matched = None;
        let mut at = from;
        loop {
            if matched.is_none() {
                self.follow(&mut current, 0, empty.clone(), text, at);
            }
            let character = text[at..].chars().next();
            let width = character.map_or(0, char::len_utf8);
            following.clear();
            for index in 0..current.list.len() {
                let (counter, captures) = current.list[index].clone();
                if matches!(self.program[counter], Instruction::Match) {
                    matched = Some(captures);
                    break;
                }
                if character.is_some_and(|character| self.consumes(&self.program[counter], character)) {
                    self.follow(&mut following, counter + 1, captures, text, at + width);
                }
            }
            tick.advance(current.list.len() + 1).await;
            std::mem::swap(&mut current, &mut following);
            if character.is_none() || (matched.is_some() && current.list.is_empty()) {
                break;
            }
            at += width;
        }
        matched.map(|captures| captures.to_vec())
    }
}
