//! 🔤️ The owned linear-time pattern matcher. Subset: literals, `.`, classes with ranges and negation, `\d \D \w \W \s \S \n \r \t \f \v`
//! and escaped syntax characters, `^ $`, groups `( ) (?: )`, `|` and `* + ? {n} {n,} {n,m}` (optionally lazy). A pattern matches the
//! WHOLE text, exactly as `RegExp("^(?:" + pattern + ")$", "u")` does on the subset.

pub const PATTERN_MAX_LENGTH: usize = 512;
pub const PATTERN_MAX_REPEAT: u32 = 1000;
pub const PATTERN_MAX_PROGRAM: usize = 2000;
pub const PATTERN_MAX_DEPTH: u32 = 32;

type Ranges = Vec<(u32, u32)>;

enum Node {
    Set(Ranges),
    Start,
    End,
    Sequence(Vec<Node>),
    Choice(Vec<Node>),
    Repeat(Box<Node>, u32, Option<u32>),
}

enum Instruction {
    Set(Ranges),
    Start,
    End,
    Split(usize, usize),
    Jump(usize),
    Match,
}

/// 🏗️ A bounded program compiled from one pattern.
pub struct CompiledPattern {
    program: Vec<Instruction>,
}

const MAX_CODE: u32 = 0x10FFFF;
const DIGIT: &[(u32, u32)] = &[(48, 57)];
const WORD: &[(u32, u32)] = &[(48, 57), (65, 90), (95, 95), (97, 122)];
const SPACE: &[(u32, u32)] = &[(9, 13), (32, 32), (160, 160), (5760, 5760), (8192, 8202), (8232, 8233), (8239, 8239), (8287, 8287), (12288, 12288), (65279, 65279)];
const DOT: &[(u32, u32)] = &[(0, 9), (11, 12), (14, 8231), (8234, MAX_CODE)];
const SYNTAX: &str = "^$\\.*+?()[]{}|/";

fn complement(ranges: &[(u32, u32)]) -> Ranges {
    let mut sorted = ranges.to_vec();
    sorted.sort_unstable();
    let mut out = Vec::new();
    let mut next = 0;
    for (low, high) in sorted {
        if low > next {
            out.push((next, low - 1));
        }
        next = next.max(high + 1);
    }
    if next <= MAX_CODE {
        out.push((next, MAX_CODE));
    }
    out
}

struct Parser {
    chars: Vec<char>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn take(&mut self) -> Option<char> {
        let value = self.peek();
        self.at += 1;
        value
    }

    fn escape(&mut self, in_class: bool) -> Option<Ranges> {
        let value = self.take()?;
        Some(match value {
            'd' => DIGIT.to_vec(),
            'D' => complement(DIGIT),
            'w' => WORD.to_vec(),
            'W' => complement(WORD),
            's' => SPACE.to_vec(),
            'S' => complement(SPACE),
            'n' => vec![(10, 10)],
            'r' => vec![(13, 13)],
            't' => vec![(9, 9)],
            'f' => vec![(12, 12)],
            'v' => vec![(11, 11)],
            _ if SYNTAX.contains(value) || in_class && value == '-' => vec![(value as u32, value as u32)],
            _ => return None,
        })
    }

    fn item(&mut self) -> Option<Ranges> {
        match self.take()? {
            '\\' => self.escape(true),
            value => Some(vec![(value as u32, value as u32)]),
        }
    }

    fn set(&mut self) -> Option<Ranges> {
        let negated = self.peek() == Some('^');
        if negated {
            self.at += 1;
        }
        let mut ranges = Vec::new();
        while self.peek().is_some_and(|value| value != ']') {
            let low = self.item()?;
            if self.peek() == Some('-') && self.chars.get(self.at + 1).is_some_and(|value| *value != ']') {
                self.at += 1;
                let high = self.item()?;
                let ([(low_start, low_end)], [(high_start, high_end)]) = (low.as_slice(), high.as_slice()) else { return None };
                if low_start != low_end || high_start != high_end || low_start > high_start {
                    return None;
                }
                ranges.push((*low_start, *high_start));
            } else {
                ranges.extend(low);
            }
        }
        if self.take()? != ']' {
            return None;
        }
        Some(if negated { complement(&ranges) } else { ranges })
    }

    fn number(&mut self) -> Option<u32> {
        let mut digits = String::new();
        while let Some(value) = self.peek().filter(char::is_ascii_digit) {
            digits.push(value);
            self.at += 1;
        }
        if digits.len() > 4 {
            return None;
        }
        digits.parse::<u32>().ok().filter(|value| *value <= PATTERN_MAX_REPEAT)
    }

    fn quantified(&mut self, node: Node) -> Option<Node> {
        let (min, max) = match self.peek() {
            Some('*') => (0, None),
            Some('+') => (1, None),
            Some('?') => (0, Some(1)),
            Some('{') => {
                self.at += 1;
                let min = self.number()?;
                let mut max = Some(min);
                if self.peek() == Some(',') {
                    self.at += 1;
                    max = if self.peek() == Some('}') { None } else { Some(self.number()?) };
                }
                if self.peek() != Some('}') || max.is_some_and(|max| max < min) {
                    return None;
                }
                (min, max)
            }
            _ => return Some(node),
        };
        self.at += 1;
        if matches!(node, Node::Start | Node::End) {
            return None;
        }
        if self.peek() == Some('?') {
            self.at += 1;
        }
        Some(Node::Repeat(Box::new(node), min, max))
    }

    fn choice(&mut self, depth: u32) -> Option<Node> {
        if depth > PATTERN_MAX_DEPTH {
            return None;
        }
        let mut branches = Vec::new();
        loop {
            let mut items = Vec::new();
            while self.peek().is_some_and(|value| value != '|' && value != ')') {
                let node = match self.take()? {
                    '(' => {
                        if self.peek() == Some('?') {
                            self.at += 1;
                            if self.take()? != ':' {
                                return None;
                            }
                        }
                        let node = self.choice(depth + 1)?;
                        if self.take()? != ')' {
                            return None;
                        }
                        node
                    }
                    '[' => Node::Set(self.set()?),
                    '.' => Node::Set(DOT.to_vec()),
                    '^' => Node::Start,
                    '$' => Node::End,
                    '\\' => Node::Set(self.escape(false)?),
                    '*' | '+' | '?' | '{' | '}' | ']' => return None,
                    value => Node::Set(vec![(value as u32, value as u32)]),
                };
                items.push(self.quantified(node)?);
            }
            branches.push(Node::Sequence(items));
            if self.peek() != Some('|') {
                break;
            }
            self.at += 1;
        }
        Some(Node::Choice(branches))
    }
}

struct Emitter {
    program: Vec<Instruction>,
    work: usize,
}

impl Emitter {
    fn push(&mut self, instruction: Instruction) -> Option<usize> {
        if self.program.len() >= PATTERN_MAX_PROGRAM {
            return None;
        }
        self.program.push(instruction);
        Some(self.program.len() - 1)
    }

    fn emit(&mut self, node: &Node) -> Option<()> {
        self.work += 1;
        if self.work > PATTERN_MAX_PROGRAM * 4 {
            return None;
        }
        match node {
            Node::Set(ranges) => {
                self.push(Instruction::Set(ranges.clone()))?;
            }
            Node::Start => {
                self.push(Instruction::Start)?;
            }
            Node::End => {
                self.push(Instruction::End)?;
            }
            Node::Sequence(items) => {
                for item in items {
                    self.emit(item)?;
                }
            }
            Node::Choice(items) => {
                let mut jumps = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    if index + 1 == items.len() {
                        self.emit(item)?;
                        break;
                    }
                    let split = self.push(Instruction::Split(0, 0))?;
                    self.emit(item)?;
                    jumps.push(self.push(Instruction::Jump(0))?);
                    self.program[split] = Instruction::Split(split + 1, self.program.len());
                }
                for jump in jumps {
                    self.program[jump] = Instruction::Jump(self.program.len());
                }
            }
            Node::Repeat(node, min, max) => {
                for _ in 0..*min {
                    self.emit(node)?;
                }
                match max {
                    None => {
                        let split = self.push(Instruction::Split(0, 0))?;
                        self.emit(node)?;
                        self.push(Instruction::Jump(split))?;
                        self.program[split] = Instruction::Split(split + 1, self.program.len());
                    }
                    Some(max) => {
                        let mut splits = Vec::new();
                        for _ in *min..*max {
                            splits.push(self.push(Instruction::Split(0, 0))?);
                            self.emit(node)?;
                        }
                        for split in splits {
                            self.program[split] = Instruction::Split(split + 1, self.program.len());
                        }
                    }
                }
            }
        }
        Some(())
    }
}

/// 🏗️ Compiles `source`; `None` outside the subset or its bounds.
pub fn compile_pattern(source: &str) -> Option<CompiledPattern> {
    let chars: Vec<char> = source.chars().collect();
    if chars.len() > PATTERN_MAX_LENGTH {
        return None;
    }
    let mut parser = Parser { chars, at: 0 };
    let root = parser.choice(0)?;
    if parser.at != parser.chars.len() {
        return None;
    }
    let mut emitter = Emitter { program: Vec::new(), work: 0 };
    emitter.emit(&root)?;
    emitter.push(Instruction::Match)?;
    Some(CompiledPattern { program: emitter.program })
}

impl CompiledPattern {
    fn close(&self, from: usize, position: usize, length: usize, seen: &mut [usize], out: &mut Vec<usize>) {
        let mut pending = vec![from];
        while let Some(index) = pending.pop() {
            if seen[index] == position {
                continue;
            }
            seen[index] = position;
            match self.program[index] {
                Instruction::Jump(to) => pending.push(to),
                Instruction::Split(a, b) => pending.extend([a, b]),
                Instruction::Start => {
                    if position == 0 {
                        pending.push(index + 1);
                    }
                }
                Instruction::End => {
                    if position == length {
                        pending.push(index + 1);
                    }
                }
                Instruction::Set(_) | Instruction::Match => out.push(index),
            }
        }
    }

    /// ✅️ Whether the whole of `text` matches, in time linear in its length.
    pub fn matches(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        let mut seen = vec![usize::MAX; self.program.len()];
        let mut current = Vec::new();
        self.close(0, 0, chars.len(), &mut seen, &mut current);
        let mut next = Vec::new();
        for (position, value) in chars.iter().enumerate() {
            if current.is_empty() {
                break;
            }
            next.clear();
            for &index in &current {
                if let Instruction::Set(ranges) = &self.program[index] {
                    if ranges.iter().any(|&(low, high)| (low..=high).contains(&(*value as u32))) {
                        self.close(index + 1, position + 1, chars.len(), &mut seen, &mut next);
                    }
                }
            }
            std::mem::swap(&mut current, &mut next);
        }
        current.iter().any(|&index| matches!(self.program[index], Instruction::Match))
    }
}
