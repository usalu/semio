//! 🔤️ Extracts the version a tool prints with the authored probe pattern of the tool registry: literals, `^` and `$` per line, classes, `\d`, groups, `?`, `*` and `+`; the first group (else the whole match) is the answer.
//! @see ../../🧰️tool-registry

#[derive(Debug)]
enum Node { Char(char), Any, Class(Vec<(char, char)>, bool), Start, End, Group(Vec<Node>, Option<usize>), Repeat(Box<Node>, usize, usize) }

struct Parser<'a> { chars: &'a [char], at: usize, groups: usize }

impl Parser<'_> {
    fn sequence(&mut self) -> Result<Vec<Node>, String> {
        let mut nodes = Vec::new();
        while self.at < self.chars.len() && self.chars[self.at] != ')' {
            let atom = self.atom()?;
            let (low, high) = match self.chars.get(self.at) { Some('?') => (0, 1), Some('*') => (0, usize::MAX), Some('+') => (1, usize::MAX), _ => { nodes.push(atom); continue; } };
            self.at += 1;
            nodes.push(Node::Repeat(Box::new(atom), low, high));
        }
        Ok(nodes)
    }

    fn escape(&mut self) -> Result<Node, String> {
        let character = *self.chars.get(self.at).ok_or("dangling escape")?;
        self.at += 1;
        Ok(match character { 'd' => Node::Class(vec![('0', '9')], false), 's' => Node::Class(vec![(' ', ' '), ('\t', '\r')], false), 'w' => Node::Class(vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], false), other => Node::Char(other) })
    }

    fn atom(&mut self) -> Result<Node, String> {
        let character = self.chars[self.at];
        self.at += 1;
        Ok(match character {
            '^' => Node::Start,
            '$' => Node::End,
            '.' => Node::Any,
            '\\' => self.escape()?,
            '(' => {
                let capture = if self.chars[self.at..].starts_with(&['?', ':']) { self.at += 2; None } else { self.groups += 1; Some(self.groups) };
                let inner = self.sequence()?;
                if self.chars.get(self.at) != Some(&')') { return Err("unclosed group".into()); }
                self.at += 1;
                Node::Group(inner, capture)
            }
            '[' => {
                let negated = self.chars.get(self.at) == Some(&'^');
                if negated { self.at += 1; }
                let mut ranges = Vec::new();
                while self.chars.get(self.at).is_some_and(|c| *c != ']') {
                    let low = if self.chars[self.at] == '\\' { self.at += 1; match self.escape()? { Node::Char(c) => c, Node::Class(rows, _) => { ranges.extend(rows); continue; } _ => unreachable!() } } else { self.at += 1; self.chars[self.at - 1] };
                    if self.chars.get(self.at) == Some(&'-') && self.chars.get(self.at + 1).is_some_and(|c| *c != ']') { ranges.push((low, self.chars[self.at + 1])); self.at += 2; } else { ranges.push((low, low)); }
                }
                self.at += 1;
                Node::Class(ranges, negated)
            }
            other => Node::Char(other),
        })
    }
}

type Captures = Vec<Option<(usize, usize)>>;

fn matches(nodes: &[Node], text: &[char], at: usize, captures: &mut Captures, next: &mut dyn FnMut(usize, &mut Captures) -> bool) -> bool {
    let Some((node, rest)) = nodes.split_first() else { return next(at, captures) };
    match node {
        Node::Char(c) => text.get(at) == Some(c) && matches(rest, text, at + 1, captures, next),
        Node::Any => text.get(at).is_some_and(|c| *c != '\n') && matches(rest, text, at + 1, captures, next),
        Node::Class(ranges, negated) => text.get(at).is_some_and(|c| ranges.iter().any(|(low, high)| low <= c && c <= high) != *negated) && matches(rest, text, at + 1, captures, next),
        Node::Start => (at == 0 || text[at - 1] == '\n') && matches(rest, text, at, captures, next),
        Node::End => (at == text.len() || text[at] == '\n') && matches(rest, text, at, captures, next),
        Node::Group(inner, capture) => {
            let capture = *capture;
            matches(inner, text, at, captures, &mut |end, caps: &mut Captures| {
                let old = capture.map(|index| caps[index]);
                if let Some(index) = capture { caps[index] = Some((at, end)); }
                let found = matches(rest, text, end, caps, next);
                if !found { if let (Some(index), Some(old)) = (capture, old) { caps[index] = old; } }
                found
            })
        }
        Node::Repeat(inner, low, high) => repeat(inner, *low, *high, 0, rest, text, at, captures, next),
    }
}

#[allow(clippy::too_many_arguments)]
fn repeat(inner: &Node, low: usize, high: usize, count: usize, rest: &[Node], text: &[char], at: usize, captures: &mut Captures, next: &mut dyn FnMut(usize, &mut Captures) -> bool) -> bool {
    if count < high && matches(std::slice::from_ref(inner), text, at, captures, &mut |end, caps: &mut Captures| end > at && repeat(inner, low, high, count + 1, rest, text, end, caps, next)) { return true; }
    count >= low && matches(rest, text, at, captures, next)
}

/// 🔎️ The first group (else the whole match) of the first match of `pattern` in `text`; `None` when nothing matches or the pattern is outside the supported subset.
pub fn capture(pattern: &str, text: &str) -> Option<String> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut parser = Parser { chars: &chars, at: 0, groups: 0 };
    let nodes = parser.sequence().ok().filter(|_| parser.at == chars.len())?;
    let text: Vec<char> = text.chars().collect();
    for start in 0..=text.len() {
        let mut captures: Captures = vec![None; parser.groups + 1];
        let mut end = None;
        if matches(&nodes, &text, start, &mut captures, &mut |at, _| { end = Some(at); true }) {
            let (from, to) = captures.get(1).copied().flatten().unwrap_or((start, end?));
            return Some(text[from..to].iter().collect());
        }
    }
    None
}
