//! 📖️ The Markdown subset of the text card: headings, paragraphs, emphasis, inline code, lists, quotes and links as text.
//!
//! @see 📜️ <https://spec.commonmark.org/> whose rules the subset follows.

/// 🔤️ One run of equally styled text; `\n` is a hard line break.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
}

/// 🏷️ What a block is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Paragraph,
    Heading(u8),
    Bullet,
    Number(u64),
}

/// 🧱️ One block with its quote depth and list level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub quote: u8,
    pub level: u8,
    pub kind: Kind,
    pub spans: Vec<Span>,
}

struct Item {
    indent: usize,
    content: usize,
    ordered: bool,
    number: u64,
}

struct Open {
    quote: u8,
    level: u8,
    kind: Kind,
    text: String,
}

const MAXIMUM_DEPTH: usize = 8;

/// 📖️ Reads `source` into blocks in reading order.
pub fn parse(source: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut open: Option<Open> = None;
    let mut list: Vec<Item> = Vec::new();
    let mut quoted = 0;
    for line in source.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line).replace('\t', "    ");
        let mut rest = line.as_str();
        let mut quote = 0usize;
        while let Some(after) = rest.trim_start_matches(' ').strip_prefix('>').filter(|_| rest.len() - rest.trim_start_matches(' ').len() < 4) {
            rest = after.strip_prefix(' ').unwrap_or(after);
            quote += 1;
        }
        let quote = quote.min(MAXIMUM_DEPTH) as u8;
        let indent = rest.len() - rest.trim_start_matches(' ').len();
        let body = &rest[indent..];
        if body.is_empty() {
            close(&mut open, &mut blocks);
            if quote != quoted {
                list.clear();
            }
            quoted = quote;
            continue;
        }
        let heading = heading(body);
        let interrupts = open.as_ref().is_some_and(|open| open.level == 0 && open.quote >= quote);
        let marker = marker(body).filter(|marker| !interrupts || (!body[marker.width..].trim().is_empty() && marker.number.is_none_or(|number| number == 1)));
        if heading.is_none() && marker.is_none() {
            if let Some(open) = open.as_mut().filter(|open| quote <= open.quote) {
                open.text.push('\n');
                open.text.push_str(body);
                continue;
            }
        }
        close(&mut open, &mut blocks);
        if quote != quoted {
            list.clear();
            quoted = quote;
        }
        if let Some((level, text)) = heading {
            list.clear();
            blocks.push(Block { quote, level: 0, kind: Kind::Heading(level), spans: inline(text) });
        } else if let Some(marker) = marker {
            let mut previous = None;
            while list.last().is_some_and(|item| indent < item.content) {
                previous = list.pop();
            }
            let ordered = marker.number.is_some();
            let number = match (marker.number, previous) {
                (Some(_), Some(item)) if item.ordered && indent >= item.indent => item.number + 1,
                (number, _) => number.unwrap_or(0),
            };
            list.push(Item { indent, content: indent + marker.width, ordered, number });
            let level = list.len().min(MAXIMUM_DEPTH) as u8;
            let kind = if ordered { Kind::Number(number) } else { Kind::Bullet };
            open = Some(Open { quote, level, kind, text: body[marker.width.min(body.len())..].trim_start().to_string() });
        } else {
            while list.last().is_some_and(|item| indent < item.content) {
                list.pop();
            }
            open = Some(Open { quote, level: list.len().min(MAXIMUM_DEPTH) as u8, kind: Kind::Paragraph, text: body.to_string() });
        }
    }
    close(&mut open, &mut blocks);
    blocks
}

fn close(open: &mut Option<Open>, blocks: &mut Vec<Block>) {
    if let Some(open) = open.take() {
        blocks.push(Block { quote: open.quote, level: open.level, kind: open.kind, spans: inline(open.text.trim_end()) });
    }
}

fn heading(body: &str) -> Option<(u8, &str)> {
    let level = body.len() - body.trim_start_matches('#').len();
    let rest = &body[level..];
    if !(1..=6).contains(&level) || !(rest.is_empty() || rest.starts_with(' ')) {
        return None;
    }
    let text = rest.trim();
    let bare = text.trim_end_matches('#');
    let text = if bare.is_empty() || bare.ends_with(' ') { bare.trim_end() } else { text };
    Some((level as u8, text))
}

struct Marker {
    width: usize,
    number: Option<u64>,
}

fn marker(body: &str) -> Option<Marker> {
    let digits = body.len() - body.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let (sign, number) = if digits == 0 {
        (body.starts_with(['-', '*', '+']).then_some(1)?, None)
    } else if digits <= 9 && body[digits..].starts_with(['.', ')']) {
        (digits + 1, body[..digits].parse().ok())
    } else {
        return None;
    };
    let after = &body[sign..];
    let spaces = after.len() - after.trim_start_matches(' ').len();
    let separated = after.is_empty() || spaces > 0;
    let rule = digits == 0 && !after.trim().is_empty() && after.chars().all(|c| c == ' ' || body.starts_with(c));
    (separated && !rule).then_some(Marker { width: sign + if (1..=4).contains(&spaces) && spaces < after.len() { spaces } else { 1 }, number })
}

enum Token {
    Text(String),
    Delimiter { sign: char, count: usize, length: usize, open: bool, close: bool },
    Code(String),
    Link(Vec<Span>),
}

fn inline(text: &str) -> Vec<Span> {
    let chars: Vec<char> = text.chars().collect();
    styled(&chars, 0)
}

fn styled(chars: &[char], depth: usize) -> Vec<Span> {
    let tokens = tokens(chars, depth);
    let mut flags = vec![(0u32, 0u32); tokens.len()];
    let mut left: Vec<usize> = tokens.iter().map(|token| if let Token::Delimiter { count, .. } = token { *count } else { 0 }).collect();
    let mut openers: Vec<usize> = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let &Token::Delimiter { sign, length, open, close, .. } = token else { continue };
        while close && left[at] > 0 {
            let found = openers.iter().rposition(|&from| {
                matches!(tokens[from], Token::Delimiter { sign: other, length: first, close: both, .. }
                    if other == sign && !((both || open) && (first + length) % 3 == 0 && !(first % 3 == 0 && length % 3 == 0)))
            });
            let Some(found) = found else { break };
            let from = openers[found];
            let used = if left[from] >= 2 && left[at] >= 2 { 2 } else { 1 };
            left[from] -= used;
            left[at] -= used;
            for flag in &mut flags[from + 1..at] {
                if used == 2 {
                    flag.0 += 1;
                } else {
                    flag.1 += 1;
                }
            }
            openers.truncate(found + usize::from(left[from] > 0));
        }
        if open && left[at] > 0 {
            openers.push(at);
        }
    }
    let mut spans = Vec::new();
    for (at, token) in tokens.into_iter().enumerate() {
        let (bold, italic) = (flags[at].0 > 0, flags[at].1 > 0);
        match token {
            Token::Text(text) => push(&mut spans, &text, bold, italic, false),
            Token::Code(text) => push(&mut spans, &text, bold, italic, true),
            Token::Delimiter { sign, .. } => push(&mut spans, &sign.to_string().repeat(left[at]), bold, italic, false),
            Token::Link(inner) => inner.iter().for_each(|span| push(&mut spans, &span.text, bold || span.bold, italic || span.italic, span.code)),
        }
    }
    spans
}

fn push(spans: &mut Vec<Span>, text: &str, bold: bool, italic: bool, code: bool) {
    if text.is_empty() {
        return;
    }
    match spans.last_mut() {
        Some(last) if (last.bold, last.italic, last.code) == (bold, italic, code) => last.text.push_str(text),
        _ => spans.push(Span { text: text.into(), bold, italic, code }),
    }
}

fn tokens(chars: &[char], depth: usize) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut plain = String::new();
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        match c {
            '\\' if chars.get(at + 1).is_some_and(|next| next.is_ascii_punctuation()) => {
                plain.push(chars[at + 1]);
                at += 2;
                continue;
            }
            '\n' | '\\' if c == '\n' || chars.get(at + 1) == Some(&'\n') => {
                let spaces = plain.len() - plain.trim_end_matches(' ').len();
                let hard = c == '\\' || spaces >= 2;
                plain.truncate(plain.len() - spaces);
                plain.push(if hard { '\n' } else { ' ' });
                at += if c == '\\' { 2 } else { 1 };
                continue;
            }
            '`' => {
                let ticks = run_of(chars, at);
                if let Some(end) = code_end(chars, at + ticks, ticks) {
                    let mut code: String = chars[at + ticks..end].iter().map(|&c| if c == '\n' { ' ' } else { c }).collect();
                    if code.len() >= 2 && code.starts_with(' ') && code.ends_with(' ') && code.chars().any(|c| c != ' ') {
                        code = code[1..code.len() - 1].to_string();
                    }
                    flush(&mut tokens, &mut plain);
                    tokens.push(Token::Code(code));
                    at = end + ticks;
                } else {
                    plain.extend(&chars[at..at + ticks]);
                    at += ticks;
                }
                continue;
            }
            '*' | '_' => {
                let count = run_of(chars, at);
                let before = at.checked_sub(1).map_or(' ', |at| chars[at]);
                let after = chars.get(at + count).copied().unwrap_or(' ');
                let punctuation = |c: char| !c.is_alphanumeric() && !c.is_whitespace();
                let left = !after.is_whitespace() && (!punctuation(after) || before.is_whitespace() || punctuation(before));
                let right = !before.is_whitespace() && (!punctuation(before) || after.is_whitespace() || punctuation(after));
                let (open, close) = if c == '*' { (left, right) } else { (left && (!right || punctuation(before)), right && (!left || punctuation(after))) };
                flush(&mut tokens, &mut plain);
                tokens.push(Token::Delimiter { sign: c, count, length: count, open, close });
                at += count;
                continue;
            }
            '[' | '!' if depth < MAXIMUM_DEPTH => {
                let start = at + usize::from(c == '!');
                if let Some((label, end)) = link(chars, start) {
                    flush(&mut tokens, &mut plain);
                    tokens.push(Token::Link(styled(label, depth + 1)));
                    at = end;
                    continue;
                }
            }
            '<' => {
                if let Some((address, end)) = autolink(chars, at) {
                    plain.extend(address);
                    at = end;
                    continue;
                }
            }
            '&' => {
                if let Some((decoded, end)) = entity(chars, at) {
                    plain.push(decoded);
                    at = end;
                    continue;
                }
            }
            _ => {}
        }
        plain.push(c);
        at += 1;
    }
    flush(&mut tokens, &mut plain);
    tokens
}

fn flush(tokens: &mut Vec<Token>, plain: &mut String) {
    if !plain.is_empty() {
        tokens.push(Token::Text(std::mem::take(plain)));
    }
}

fn run_of(chars: &[char], at: usize) -> usize {
    chars[at..].iter().take_while(|&&c| c == chars[at]).count()
}

fn code_end(chars: &[char], mut at: usize, ticks: usize) -> Option<usize> {
    while at < chars.len() {
        if chars[at] == '`' {
            let run = run_of(chars, at);
            if run == ticks {
                return Some(at);
            }
            at += run;
        } else {
            at += 1;
        }
    }
    None
}

fn link(chars: &[char], at: usize) -> Option<(&[char], usize)> {
    if chars.get(at) != Some(&'[') {
        return None;
    }
    let mut end = at + 1;
    let mut nested = 0;
    loop {
        match *chars.get(end)? {
            '\\' => end += 1,
            '`' => {
                let ticks = run_of(chars, end);
                end = code_end(chars, end + ticks, ticks).unwrap_or(end) + ticks - 1;
            }
            '[' => nested += 1,
            ']' if nested == 0 => break,
            ']' => nested -= 1,
            _ => {}
        }
        end += 1;
    }
    let label = &chars[at + 1..end];
    if chars.get(end + 1) != Some(&'(') {
        return None;
    }
    let mut close = end + 2;
    let mut nested = 0;
    let mut spaced = false;
    let mut title = None;
    loop {
        let c = *chars.get(close)?;
        match title {
            Some(quote) => {
                if c == quote {
                    title = None;
                }
            }
            None => match c {
                '\\' => close += 1,
                '"' | '\'' if spaced => title = Some(c),
                '(' => nested += 1,
                ')' if nested == 0 => return Some((label, close + 1)),
                ')' => nested -= 1,
                c if c.is_whitespace() => spaced = true,
                _ if spaced => return None,
                _ => {}
            },
        }
        close += 1;
    }
}

fn autolink(chars: &[char], at: usize) -> Option<(&[char], usize)> {
    let end = at + chars[at..].iter().position(|&c| c == '>')?;
    let address = &chars[at + 1..end];
    let colon = address.iter().position(|&c| c == ':')?;
    let scheme = (2..=32).contains(&colon) && address[0].is_ascii_alphabetic() && address[..colon].iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'));
    (scheme && address.iter().all(|&c| !c.is_whitespace() && c != '<')).then_some((address, end + 1))
}

fn entity(chars: &[char], at: usize) -> Option<(char, usize)> {
    let end = at + 1 + chars[at + 1..].iter().take(10).position(|&c| c == ';')?;
    let name: String = chars[at + 1..end].iter().collect();
    let decoded = match name.as_str() {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        "shy" => '\u{ad}',
        "copy" => '©',
        "ndash" => '–',
        "mdash" => '—',
        "hellip" => '…',
        _ => {
            let number = name.strip_prefix('#')?;
            let code = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(code).filter(|&c| c != '\0').unwrap_or('\u{fffd}')
        }
    };
    Some((decoded, end + 1))
}

/// 🧾️ The language-neutral spelling of parsed blocks that fixtures and third-party comparisons share.
pub fn dump(blocks: &[Block]) -> String {
    let line = |block: &Block| {
        let kind = match block.kind {
            Kind::Paragraph => "p".to_string(),
            Kind::Heading(level) => format!("h{level}"),
            Kind::Bullet => "-".to_string(),
            Kind::Number(number) => format!("{number}."),
        };
        let runs: Vec<String> = block
            .spans
            .iter()
            .map(|span| {
                let flags: String = [(span.bold, 'b'), (span.italic, 'i'), (span.code, 'c')].iter().filter(|flag| flag.0).map(|flag| flag.1).collect();
                format!("{flags}:{}", span.text.replace('\n', "⏎"))
            })
            .collect();
        format!("q{} l{} {kind} {}", block.quote, block.level, runs.join("‖"))
    };
    blocks.iter().map(line).collect::<Vec<_>>().join("\n")
}
