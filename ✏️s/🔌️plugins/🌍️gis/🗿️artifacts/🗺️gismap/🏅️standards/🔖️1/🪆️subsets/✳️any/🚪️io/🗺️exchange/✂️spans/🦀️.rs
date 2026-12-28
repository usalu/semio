//! ✂️ Finds the single records of a large text file in bounded steps, so that each can be parsed on its own: the
//! `features` of a GeoJSON collection, the elements of an XML file, CSV records and WKT geometries.
use super::csv_in;
use std::ops::Range;

/// 🪆️ The deepest element or bracket nesting a scan follows.
pub const MAX_DEPTH: usize = 64;

/// 📄️ One found record; `srid` is the system in force for a WKT geometry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub range: Range<usize>,
    pub srid: Option<u32>,
}

/// 🧱️ What a scan looks for.
#[derive(Debug)]
pub enum Scan {
    Json(Json),
    Xml(Xml),
    Csv(Csv),
    Wkt(Wkt),
}

/// 🧾️ The elements of the top-level `features` array of one JSON object.
#[derive(Debug, Default)]
pub struct Json {
    depth: usize,
    string: Option<usize>,
    escaped: bool,
    last: Range<usize>,
    named: bool,
    inside: bool,
    element: Option<usize>,
    separated: bool,
    /// 📦️ Where the content of the `features` array lies once it was found and closed.
    pub array: Option<Range<usize>>,
    opened: usize,
}

/// 🌳️ The elements named `targets`, at any depth or only as children of the root.
#[derive(Debug)]
pub struct Xml {
    root: &'static str,
    targets: &'static [&'static str],
    children_only: bool,
    open: Vec<Range<usize>>,
    captured: Option<(usize, usize)>,
    closed: bool,
}

/// 📊️ The records of an RFC 4180 file, the header first, separated as [`csv_in::separator`] reads off that header.
#[derive(Debug, Default)]
pub struct Csv {
    start: usize,
    quoted: bool,
    field: usize,
    separator: u8,
}

/// 🔷️ The geometries of a WKT file.
#[derive(Debug, Default)]
pub struct Wkt {
    start: Option<usize>,
    depth: usize,
    srid: Option<u32>,
}

impl Scan {
    pub fn xml(root: &'static str, targets: &'static [&'static str], children_only: bool) -> Self {
        Self::Xml(Xml { root, targets, children_only, open: Vec::new(), captured: None, closed: false })
    }

    /// ▶️ Scans from `at` for about `budget` bytes, appending what closes; `true` once the whole file is scanned.
    pub fn step(&mut self, bytes: &[u8], at: &mut usize, budget: usize, found: &mut Vec<Span>) -> Result<bool, String> {
        let limit = at.saturating_add(budget);
        while *at < bytes.len() && *at < limit {
            match self {
                Self::Json(scan) => scan.byte(bytes, at, found)?,
                Self::Xml(scan) => scan.markup(bytes, at, found)?,
                Self::Csv(scan) => scan.byte(bytes, at, found),
                Self::Wkt(scan) => scan.byte(bytes, at, found)?,
            }
        }
        if *at < bytes.len() {
            return Ok(false);
        }
        match self {
            Self::Json(scan) if scan.inside || scan.string.is_some() || scan.depth != 0 => return Err("the JSON text ends early".into()),
            Self::Xml(scan) if !scan.closed => return Err("the XML ends inside an element".into()),
            Self::Csv(scan) if scan.start < bytes.len() => found.push(Span { range: scan.start..bytes.len(), srid: None }),
            Self::Wkt(scan) => found.extend(scan.start.take().map(|start| Span { range: start..bytes.len(), srid: scan.srid })),
            _ => {}
        }
        Ok(true)
    }
}

impl Json {
    fn byte(&mut self, bytes: &[u8], at: &mut usize, found: &mut Vec<Span>) -> Result<(), String> {
        let (index, byte) = (*at, bytes[*at]);
        *at += 1;
        if let Some(start) = self.string {
            if self.escaped {
                self.escaped = false;
            } else if byte == b'\\' {
                self.escaped = true;
            } else if byte == b'"' {
                self.string = None;
                self.last = start..index;
                if self.inside && self.depth == 2 {
                    self.finish(index + 1, found);
                }
            }
            return Ok(());
        }
        let between = self.inside && self.depth == 2;
        if between && !byte.is_ascii_whitespace() && !matches!(byte, b',' | b']') && self.element.is_none() {
            if !self.separated {
                return Err("the features are not separated by commas".into());
            }
            (self.element, self.separated) = (Some(index), false);
        }
        match byte {
            b'"' => self.string = Some(index + 1),
            b':' if self.depth == 1 => self.named = bytes.get(self.last.clone()) == Some(&b"features"[..]),
            b'{' | b'[' => {
                if byte == b'[' && self.depth == 1 && self.named && self.array.is_none() {
                    (self.inside, self.separated, self.opened) = (true, true, index + 1);
                }
                self.named = false;
                self.depth += 1;
                if self.depth > MAX_DEPTH {
                    return Err(format!("elements nest deeper than {MAX_DEPTH}"));
                }
            }
            b'}' | b']' => {
                if between && byte == b']' {
                    if self.element.is_some() {
                        self.finish(index, found);
                    }
                    self.inside = false;
                    self.array = Some(self.opened..index);
                }
                self.depth = self.depth.checked_sub(1).ok_or("the JSON text closes more than it opens")?;
                if self.inside && self.depth == 2 {
                    self.finish(index + 1, found);
                }
            }
            b',' if between => {
                if self.element.is_some() {
                    self.finish(index, found);
                } else if self.separated {
                    return Err("the features hold an empty place".into());
                }
                self.separated = true;
            }
            b',' => self.named = false,
            _ => {}
        }
        Ok(())
    }

    fn finish(&mut self, end: usize, found: &mut Vec<Span>) {
        found.extend(self.element.take().map(|start| Span { range: start..end, srid: None }));
    }
}

fn past(bytes: &[u8], from: usize, mark: &[u8]) -> Result<usize, String> {
    bytes.get(from..).and_then(|rest| rest.windows(mark.len()).position(|window| window == mark)).map(|found| from + found + mark.len()).ok_or_else(|| "the XML ends inside an element".into())
}

impl Xml {
    fn markup(&mut self, bytes: &[u8], at: &mut usize, found: &mut Vec<Span>) -> Result<(), String> {
        let start = *at;
        if bytes[start] != b'<' {
            let next = bytes[start..].iter().position(|byte| *byte == b'<').map_or(bytes.len(), |length| start + length);
            if self.open.is_empty() && !bytes[start..next].iter().all(|byte| byte.is_ascii_whitespace() || !byte.is_ascii()) {
                return Err("text stands outside the root element".into());
            }
            *at = next;
            return Ok(());
        }
        let rest = &bytes[start..];
        for (opening, closing) in [(&b"<!--"[..], &b"-->"[..]), (b"<![CDATA[", b"]]>"), (b"<?", b"?>")] {
            if rest.starts_with(opening) {
                *at = past(bytes, start + opening.len(), closing)?;
                return Ok(());
            }
        }
        if rest.starts_with(b"<!") {
            let end = past(bytes, start, b">")?;
            *at = if bytes[start..end].contains(&b'[') { past(bytes, past(bytes, start, b"]")?, b">")? } else { end };
            return Ok(());
        }
        let (mut end, mut quote) = (start + 1, None);
        loop {
            let byte = *bytes.get(end).ok_or("the XML ends inside an element")?;
            match quote {
                Some(open) if byte == open => quote = None,
                Some(_) => {}
                None if byte == b'"' || byte == b'\'' => quote = Some(byte),
                None if byte == b'>' => break,
                None => {}
            }
            end += 1;
        }
        *at = end + 1;
        let closing = bytes[start + 1] == b'/';
        let from = start + 1 + usize::from(closing);
        let name_end = bytes[from..end].iter().position(|byte| byte.is_ascii_whitespace() || *byte == b'/').map_or(end, |length| from + length);
        let local = from + bytes[from..name_end].iter().rposition(|byte| *byte == b':').map_or(0, |colon| colon + 1);
        if closing {
            let opened = self.open.pop().filter(|opened| bytes[opened.clone()] == bytes[from..name_end]);
            if opened.is_none() {
                return Err("an element closes that is not open".into());
            }
            if let Some((_, element)) = self.captured.filter(|(depth, _)| *depth == self.open.len()) {
                found.push(Span { range: element..end + 1, srid: None });
                self.captured = None;
            }
        } else {
            if self.closed {
                return Err("trailing content after the root element".into());
            }
            if self.open.is_empty() && &bytes[local..name_end] != self.root.as_bytes() {
                return Err(format!("the root element is not <{}>", self.root));
            }
            let target = self.captured.is_none() && self.targets.iter().any(|target| &bytes[local..name_end] == target.as_bytes()) && (!self.children_only || self.open.len() == 1);
            if bytes[end - 1] == b'/' {
                if target {
                    found.push(Span { range: start..end + 1, srid: None });
                }
            } else {
                if target {
                    self.captured = Some((self.open.len(), start));
                }
                self.open.push(from..name_end);
                if self.open.len() > MAX_DEPTH {
                    return Err(format!("elements nest deeper than {MAX_DEPTH}"));
                }
            }
        }
        self.closed = self.open.is_empty();
        Ok(())
    }
}

impl Csv {
    fn byte(&mut self, bytes: &[u8], at: &mut usize, found: &mut Vec<Span>) {
        let (index, byte) = (*at, bytes[*at]);
        *at += 1;
        if index == 0 {
            self.separator = csv_in::separator(bytes);
        }
        if self.quoted {
            if byte == b'"' {
                if bytes.get(*at) == Some(&b'"') {
                    *at += 1;
                } else {
                    self.quoted = false;
                }
            }
            return;
        }
        match byte {
            b'"' if index == self.start || index == self.field => self.quoted = true,
            other if other == self.separator => self.field = *at,
            b'\r' | b'\n' => {
                if byte == b'\r' && bytes.get(*at) == Some(&b'\n') {
                    *at += 1;
                }
                found.push(Span { range: self.start..index, srid: None });
                (self.start, self.field) = (*at, *at);
            }
            _ => {}
        }
    }
}

impl Wkt {
    fn byte(&mut self, bytes: &[u8], at: &mut usize, found: &mut Vec<Span>) -> Result<(), String> {
        let (index, byte) = (*at, bytes[*at]);
        *at += 1;
        if self.start.is_none() {
            if byte.is_ascii_whitespace() || matches!(byte, b';' | b',') {
                return Ok(());
            }
            if bytes.get(index..index + 5).is_some_and(|head| head.eq_ignore_ascii_case(b"SRID=")) {
                let end = index + bytes[index..].iter().take(32).position(|byte| *byte == b';').ok_or("an SRID without its semicolon")?;
                let code = String::from_utf8_lossy(&bytes[index + 5..end]).trim().to_string();
                self.srid = Some(code.parse().map_err(|_| format!("\"{code}\" is not a number"))?);
                *at = end + 1;
                return Ok(());
            }
            self.start = Some(index);
        }
        match byte {
            b'(' => self.depth += 1,
            b')' => self.depth = self.depth.saturating_sub(1),
            _ => {}
        }
        let empty = self.depth == 0 && byte.eq_ignore_ascii_case(&b'Y') && bytes.get(index.saturating_sub(4)..=index).is_some_and(|word| word.eq_ignore_ascii_case(b"EMPTY"));
        if self.depth == 0 && (byte == b')' || empty) {
            found.extend(self.start.take().map(|start| Span { range: start..*at, srid: self.srid }));
        }
        Ok(())
    }
}
