//! 🔤️ Owned backtracking matcher for the ECMA-262 `pattern` subset.

#[path = "🧬️unicode/🦀️.rs"]
mod unicode;

//#region 🔤️Pattern

/// 🔣️ Owned backtracking matcher for the ECMA-262 subset JSON Schema `pattern` needs — anchors,
/// classes, groups, lookahead, word boundaries, alternation and quantifiers over Unicode code points.
///
/// Not reusing `semio-framework-math`'s `🎯️sampling` DFA: that engine is byte-level with no anchors
/// and no `\d`/`\w`/`\s` shorthand, exposes an `async` per-byte `step`, and would invert the layering
/// by making the boundary schema module depend on the sampling crate.
/// See <https://262.ecma-international.org/#sec-patterns>.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub struct PatternMatcher {
    node: PatternNode,
}

#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
enum PatternNode {
    Empty,
    Literal(u32),
    Any,
    Class { negated: bool, items: Vec<ClassItem> },
    Start,
    Boundary(bool),
    End,
    Concat(Vec<PatternNode>),
    Alternate(Vec<PatternNode>),
    Repeat(Box<Repeat>),
    Look { negated: bool, node: Box<PatternNode> },
}

#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
struct Repeat {
    node: PatternNode,
    min: usize,
    max: Option<usize>,
    greedy: bool,
}

#[derive(Clone, Copy, Debug, semio_framework_value::RetireOwned)]
enum ClassItem {
    Literal(u32),
    Range(u32, u32),
    Digit(bool),
    Word(bool),
    Space(bool),
    Property(UnicodeProperty, bool),
}

#[derive(Clone, Copy, Debug, semio_framework_value::RetireOwned)]
enum UnicodeProperty { Control, ExtendedPictographic, EmojiModifier }

impl UnicodeProperty {
    fn contains(self, value: char) -> bool {
        match self {
            Self::Control => value.is_control(),
            Self::ExtendedPictographic => unicode::contains(unicode::EXTENDED_PICTOGRAPHIC, value),
            Self::EmojiModifier => unicode::contains(unicode::EMOJI_MODIFIER, value),
        }
    }
}

impl PatternMatcher {
    /// 📥 Compiles one `pattern` string, rejecting constructs outside the supported subset.
    pub fn compile(pattern: &str) -> Result<Self, String> {
        let chars: Vec<char> = pattern.chars().collect();
        let mut parser = PatternParser { chars: &chars, position: 0 };
        let node = parser.parse_alternate()?;
        if parser.position != chars.len() {
            return Err(format!("unbalanced pattern at offset {}", parser.position));
        }
        Ok(Self { node })
    }

    /// 🔎 Whether the pattern matches anywhere in `text`, the unanchored JSON Schema semantics.
    pub fn is_match(&self, text: &str) -> bool {
        if let Some(run) = self.anchored_class_run() {
            return run.matches(text, &|| false) == Some(true);
        }
        let chars: Vec<char> = text.chars().collect();
        self.search(&chars, None) == Some(true)
    }

    /// 🛑 Returns no verdict when cancellation interrupts input decoding or matching.
    pub fn is_match_with_cancellation(&self, text: &str, cancelled: &dyn Fn() -> bool) -> Option<bool> {
        if cancelled() { return None; }
        if let Some(run) = self.anchored_class_run() {
            return run.matches(text, cancelled);
        }
        let mut chars = Vec::with_capacity(text.chars().size_hint().0);
        for (index, ch) in text.chars().enumerate() {
            if index != 0 && index % 4096 == 0 && cancelled() { return None; }
            chars.push(ch);
        }
        self.search(&chars, Some(cancelled))
    }

    fn anchored_class_run(&self) -> Option<ClassRun<'_>> {
        let PatternNode::Concat(nodes) = &self.node else { return None; };
        let [PatternNode::Start, PatternNode::Repeat(repeat), PatternNode::End] = nodes.as_slice() else { return None; };
        let PatternNode::Class { negated, items } = &repeat.node else { return None; };
        Some(ClassRun { negated: *negated, items, min: repeat.min, max: repeat.max })
    }

    fn search(&self, chars: &[char], cancelled: Option<&dyn Fn() -> bool>) -> Option<bool> {
        let input = MatchInput { chars, cancelled, steps: std::cell::Cell::new(0), stopped: std::cell::Cell::new(false) };
        for start in 0..=chars.len() {
            let matched = match_node(&self.node, &input, start, &mut |_| true);
            if input.stopped.get() { return None; }
            if matched { return Some(true); }
        }
        Some(false)
    }
}

struct ClassRun<'a> {
    negated: bool,
    items: &'a [ClassItem],
    min: usize,
    max: Option<usize>,
}

impl ClassRun<'_> {
    fn matches(self, text: &str, cancelled: &dyn Fn() -> bool) -> Option<bool> {
        let maximum = self.max.unwrap_or(usize::MAX);
        if !self.negated && matches!(self.items, [ClassItem::Range(48,57),ClassItem::Range(97,102)] | [ClassItem::Range(97,102),ClassItem::Range(48,57)]) {
            if !(self.min..=maximum).contains(&text.len()) { return Some(false); }
            for (index, chunk) in text.as_bytes().chunks(256).enumerate() {
                if index != 0 && cancelled() { return None; }
                if !chunk.iter().all(|byte| matches!(byte,b'0'..=b'9'|b'a'..=b'f')) { return Some(false); }
            }
            return Some(true);
        }
        let mut count = 0;
        for value in text.chars() {
            if count != 0 && count % 256 == 0 && cancelled() { return None; }
            if count == maximum || self.items.iter().any(|item| class_item_matches(*item, value)) == self.negated {
                return Some(false);
            }
            count += 1;
        }
        Some(count >= self.min)
    }
}

struct MatchInput<'a> {
    chars: &'a [char],
    cancelled: Option<&'a dyn Fn() -> bool>,
    steps: std::cell::Cell<u8>,
    stopped: std::cell::Cell<bool>,
}

impl MatchInput<'_> {
    fn active(&self) -> bool {
        let Some(cancelled) = self.cancelled else { return true; };
        if self.stopped.get() { return false; }
        let step = self.steps.get().wrapping_add(1);
        self.steps.set(step);
        if step == 0 && cancelled() { self.stopped.set(true); return false; }
        true
    }
}

struct PatternParser<'a> {
    chars: &'a [char],
    position: usize,
}

impl PatternParser<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn parse_alternate(&mut self) -> Result<PatternNode, String> {
        let mut branches = vec![self.parse_concat()?];
        while self.peek() == Some('|') {
            self.position += 1;
            branches.push(self.parse_concat()?);
        }
        Ok(if branches.len() == 1 { branches.remove(0) } else { PatternNode::Alternate(branches) })
    }

    fn parse_concat(&mut self) -> Result<PatternNode, String> {
        let mut nodes = Vec::new();
        while !matches!(self.peek(), None | Some('|') | Some(')')) {
            nodes.push(self.parse_quantified()?);
        }
        Ok(match nodes.len() {
            0 => PatternNode::Empty,
            1 => nodes.remove(0),
            _ => PatternNode::Concat(nodes),
        })
    }

    fn parse_quantified(&mut self) -> Result<PatternNode, String> {
        let node = self.parse_atom()?;
        let (min, max) = match self.peek() {
            Some('*') => {
                self.position += 1;
                (0, None)
            }
            Some('+') => {
                self.position += 1;
                (1, None)
            }
            Some('?') => {
                self.position += 1;
                (0, Some(1))
            }
            Some('{') => match self.parse_bounds()? {
                Some(bounds) => bounds,
                None => return Ok(node),
            },
            _ => return Ok(node),
        };
        if matches!(node, PatternNode::Boundary(_)) {
            return Err("word boundary cannot be quantified".to_string());
        }
        let greedy = if self.peek() == Some('?') {
            self.position += 1;
            false
        } else {
            true
        };
        Ok(PatternNode::Repeat(Box::new(Repeat { node, min, max, greedy })))
    }

    fn parse_bounds(&mut self) -> Result<Option<(usize, Option<usize>)>, String> {
        let open = self.position;
        let Some(close) = self.chars[open..].iter().position(|entry| *entry == '}').map(|offset| open + offset) else {
            return Ok(None);
        };
        let body: String = self.chars[open + 1..close].iter().collect();
        if body.is_empty() || !body.chars().all(|entry| entry.is_ascii_digit() || entry == ',') {
            return Ok(None);
        }
        let bounds = match body.split_once(',') {
            None => {
                let exact = body.parse::<usize>().map_err(|_| format!("invalid repeat bound `{body}`"))?;
                (exact, Some(exact))
            }
            Some((minimum, "")) => (minimum.parse::<usize>().map_err(|_| format!("invalid repeat bound `{body}`"))?, None),
            Some((minimum, maximum)) => (minimum.parse::<usize>().map_err(|_| format!("invalid repeat bound `{body}`"))?, Some(maximum.parse::<usize>().map_err(|_| format!("invalid repeat bound `{body}`"))?)),
        };
        if bounds.1.is_some_and(|maximum| maximum < bounds.0) {
            return Err(format!("descending repeat bound `{body}`"));
        }
        self.position = close + 1;
        Ok(Some(bounds))
    }

    fn parse_atom(&mut self) -> Result<PatternNode, String> {
        let Some(current) = self.peek() else { return Err("unexpected end of pattern".to_string()) };
        self.position += 1;
        match current {
            '^' => Ok(PatternNode::Start),
            '$' => Ok(PatternNode::End),
            '.' => Ok(PatternNode::Any),
            '(' => {
                let look = match (self.peek(), self.chars.get(self.position + 1)) {
                    (Some('?'), Some(':')) => {
                        self.position += 2;
                        None
                    }
                    (Some('?'), Some('=')) => {
                        self.position += 2;
                        Some(false)
                    }
                    (Some('?'), Some('!')) => {
                        self.position += 2;
                        Some(true)
                    }
                    (Some('?'), _) => return Err("lookbehind and named groups are outside the supported subset".to_string()),
                    _ => None,
                };
                let inner = self.parse_alternate()?;
                if self.peek() != Some(')') {
                    return Err("unclosed group".to_string());
                }
                self.position += 1;
                Ok(match look {
                    Some(negated) => PatternNode::Look { negated, node: Box::new(inner) },
                    None => inner,
                })
            }
            '[' => self.parse_class(),
            '\\' => self.parse_escape(false),
            ')' | ']' => Err(format!("unbalanced `{current}`")),
            '*' | '+' | '?' => Err(format!("quantifier `{current}` has nothing to repeat")),
            literal => Ok(PatternNode::Literal(literal as u32)),
        }
    }

    fn parse_class(&mut self) -> Result<PatternNode, String> {
        let negated = if self.peek() == Some('^') {
            self.position += 1;
            true
        } else {
            false
        };
        let mut items = Vec::new();
        loop {
            let Some(current) = self.peek() else { return Err("unclosed character class".to_string()) };
            self.position += 1;
            if current == ']' {
                break;
            }
            let item = if current == '\\' {
                match self.parse_escape(true)? {
                    PatternNode::Literal(literal) => ClassItem::Literal(literal),
                    PatternNode::Class { negated: shorthand_negated, items: shorthand } => {
                        if self.peek() == Some('-') && self.chars.get(self.position + 1).is_some_and(|next| *next != ']') {
                            return Err("unsupported escape as a class range bound".to_string());
                        }
                        items.extend(shorthand.into_iter().map(|item| match (item, shorthand_negated) {
                            (ClassItem::Digit(polarity), true) => ClassItem::Digit(!polarity),
                            (ClassItem::Word(polarity), true) => ClassItem::Word(!polarity),
                            (ClassItem::Space(polarity), true) => ClassItem::Space(!polarity),
                            (ClassItem::Property(property, polarity), true) => ClassItem::Property(property, !polarity),
                            (item, _) => item,
                        }));
                        continue;
                    }
                    _ => return Err("unsupported escape inside a character class".to_string()),
                }
            } else {
                ClassItem::Literal(current as u32)
            };
            let ClassItem::Literal(low) = item else {
                items.push(item);
                continue;
            };
            if self.peek() == Some('-') && self.chars.get(self.position + 1).is_some_and(|next| *next != ']') {
                self.position += 1;
                let Some(high) = self.peek() else { return Err("unclosed character class".to_string()) };
                self.position += 1;
                let high = if high == '\\' {
                    match self.parse_escape(true)? {
                        PatternNode::Literal(literal) => literal,
                        _ => return Err("unsupported escape as a class range bound".to_string()),
                    }
                } else {
                    high as u32
                };
                if high < low {
                    return Err(format!("descending class range `U+{low:X}-U+{high:X}`"));
                }
                items.push(ClassItem::Range(low, high));
                continue;
            }
            items.push(ClassItem::Literal(low));
        }
        Ok(PatternNode::Class { negated, items })
    }

    fn parse_escape(&mut self, in_class: bool) -> Result<PatternNode, String> {
        let Some(current) = self.peek() else { return Err("dangling escape".to_string()) };
        self.position += 1;
        let shorthand = |item: ClassItem| Ok(PatternNode::Class { negated: false, items: vec![item] });
        match current {
            'd' => shorthand(ClassItem::Digit(true)),
            'D' => shorthand(ClassItem::Digit(false)),
            'w' => shorthand(ClassItem::Word(true)),
            'W' => shorthand(ClassItem::Word(false)),
            's' => shorthand(ClassItem::Space(true)),
            'S' => shorthand(ClassItem::Space(false)),
            'p' | 'P' => shorthand(ClassItem::Property(self.parse_unicode_property()?, current == 'p')),
            'n' => Ok(PatternNode::Literal('\n' as u32)),
            'r' => Ok(PatternNode::Literal('\r' as u32)),
            't' => Ok(PatternNode::Literal('\t' as u32)),
            'f' => Ok(PatternNode::Literal('\u{c}' as u32)),
            'v' => Ok(PatternNode::Literal('\u{b}' as u32)),
            '0' => Ok(PatternNode::Literal('\0' as u32)),
            'x' => self.parse_code_point(2),
            'u' => self.parse_code_point(4),
            digit if digit.is_ascii_digit() => Err("backreferences are outside the supported subset".to_string()),
            'b' if in_class => Ok(PatternNode::Literal(8)),
            'b' => Ok(PatternNode::Boundary(true)),
            'B' if !in_class => Ok(PatternNode::Boundary(false)),
            'B' => Err("invalid character class escape".to_string()),
            literal => Ok(PatternNode::Literal(literal as u32)),
        }
    }

    fn parse_unicode_property(&mut self) -> Result<UnicodeProperty, String> {
        if self.peek() != Some('{') { return Err("Unicode property escape requires braces".to_string()); }
        self.position += 1;
        let start = self.position;
        while !matches!(self.peek(), None | Some('}')) { self.position += 1; }
        if self.peek().is_none() { return Err("unclosed Unicode property escape".to_string()); }
        let property: String = self.chars[start..self.position].iter().collect();
        self.position += 1;
        let category = property.strip_prefix("General_Category=").or_else(|| property.strip_prefix("gc="));
        match (property.as_str(), category) {
            ("Cc" | "Control" | "cntrl", _) | (_, Some("Cc" | "Control" | "cntrl")) => Ok(UnicodeProperty::Control),
            ("Extended_Pictographic" | "ExtPict", _) => Ok(UnicodeProperty::ExtendedPictographic),
            ("Emoji_Modifier" | "EMod", _) => Ok(UnicodeProperty::EmojiModifier),
            _ => Err(format!("unsupported Unicode property `{property}`")),
        }
    }

    fn parse_code_point(&mut self, width: usize) -> Result<PatternNode, String> {
        let end = self.position + width;
        if end > self.chars.len() {
            return Err("truncated code point escape".to_string());
        }
        let digits: String = self.chars[self.position..end].iter().collect();
        let code = u32::from_str_radix(&digits, 16).map_err(|_| format!("invalid code point escape `{digits}`"))?;
        self.position = end;
        if (0xD800..=0xDBFF).contains(&code) && self.chars.get(self.position) == Some(&'\\') && self.chars.get(self.position + 1) == Some(&'u') {
            if let Some(digits) = self.chars.get(self.position + 2..self.position + 6) {
                let digits: String = digits.iter().collect();
                if let Ok(low) = u32::from_str_radix(&digits, 16) {
                    if (0xDC00..=0xDFFF).contains(&low) {
                        self.position += 6;
                        return Ok(PatternNode::Literal(0x10000 + ((code - 0xD800) << 10) + low - 0xDC00));
                    }
                }
            }
        }
        Ok(PatternNode::Literal(code))
    }
}

fn is_word(value: &char) -> bool {
    value.is_ascii_alphanumeric() || *value == '_'
}

/// ␠️ ECMA-262 whitespace and line terminators used by pattern character classes.
/// @see <https://tc39.es/ecma262/#sec-runtime-semantics-compiletocharset>
fn is_space(value: char) -> bool {
    matches!(value, '\u{9}'..='\u{d}' | '\u{20}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn class_item_matches(item: ClassItem, value: char) -> bool {
    match item {
        ClassItem::Literal(literal) => literal == value as u32,
        ClassItem::Range(low, high) => low <= value as u32 && value as u32 <= high,
        ClassItem::Digit(polarity) => value.is_ascii_digit() == polarity,
        ClassItem::Word(polarity) => is_word(&value) == polarity,
        ClassItem::Space(polarity) => is_space(value) == polarity,
        ClassItem::Property(property, polarity) => property.contains(value) == polarity,
    }
}

fn consuming_width(node: &PatternNode) -> Option<usize> {
    match node {
        PatternNode::Literal(_) | PatternNode::Class { .. } | PatternNode::Any => Some(1),
        PatternNode::Concat(nodes) => nodes.iter().try_fold(0usize, |total, part| total.checked_add(consuming_width(part)?)),
        _ => None,
    }
}

fn match_fixed_repeat(repeat: &Repeat, width: usize, input: &MatchInput<'_>, start: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
    let limit = repeat.max.unwrap_or(usize::MAX).min((input.chars.len() - start) / width);
    let mut count = 0;
    loop {
        let position = start + count * width;
        if !repeat.greedy && count >= repeat.min && next(position) {
            return true;
        }
        if count == limit || !match_node(&repeat.node, input, position, &mut |_| true) {
            break;
        }
        count += 1;
    }
    repeat.greedy && (repeat.min..=count).rev().take_while(|_| input.active()).any(|offset| next(start + offset * width))
}

fn match_node(node: &PatternNode, input: &MatchInput<'_>, position: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
    if !input.active() { return false; }
    match node {
        PatternNode::Empty => next(position),
        PatternNode::Literal(literal) => input.chars.get(position).is_some_and(|value| *value as u32 == *literal) && next(position + 1),
        PatternNode::Any => input.chars.get(position).is_some_and(|value| !matches!(*value, '\n' | '\r' | '\u{2028}' | '\u{2029}')) && next(position + 1),
        PatternNode::Class { negated, items } => input.chars.get(position).is_some_and(|value| items.iter().any(|item| class_item_matches(*item, *value)) != *negated) && next(position + 1),
        PatternNode::Boundary(positive) => {
            let left = position.checked_sub(1).and_then(|index| input.chars.get(index)).is_some_and(is_word);
            let right = input.chars.get(position).is_some_and(is_word);
            (left != right) == *positive && next(position)
        }
        PatternNode::Start => position == 0 && next(position),
        PatternNode::End => position == input.chars.len() && next(position),
        PatternNode::Concat(nodes) => match_concat(nodes, input, position, next),
        PatternNode::Alternate(branches) => branches.iter().any(|branch| match_node(branch, input, position, next)),
        PatternNode::Repeat(repeat) => match consuming_width(&repeat.node) {
            Some(width) if width > 0 => match_fixed_repeat(repeat, width, input, position, next),
            _ => match_repeat(repeat, input, position, next),
        },
        PatternNode::Look { negated, node } => match_node(node, input, position, &mut |_| true) != *negated && next(position),
    }
}

fn match_concat(nodes: &[PatternNode], input: &MatchInput<'_>, position: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
    match nodes.split_first() {
        None => next(position),
        Some((head, rest)) => {
            let mut continuation = |resumed: usize| match_concat(rest, input, resumed, next);
            match_node(head, input, position, &mut continuation)
        }
    }
}

fn match_repeat(repeat: &Repeat, input: &MatchInput<'_>, start: usize, next: &mut dyn FnMut(usize) -> bool) -> bool {
    let mut pending = vec![(start, 0usize)];
    let mut seen = std::collections::HashSet::from([(start, 0usize)]);
    while let Some((position, count)) = pending.pop() {
        if !input.active() { return false; }
        if count >= repeat.min && next(position) {
            return true;
        }
        if repeat.max == Some(count) {
            continue;
        }
        let following = if repeat.max.is_none() && count >= repeat.min { count } else { count + 1 };
        let first = pending.len();
        match_node(&repeat.node, input, position, &mut |end| {
            if (end != position || count < repeat.min) && seen.insert((end, following)) {
                pending.push((end, following));
            }
            false
        });
        pending[first..].reverse();
    }
    false
}

//#endregion 🔤️Pattern
