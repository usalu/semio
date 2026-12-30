//! 🧵 Incremental canonical Part 21 byte production for the IFC projection.

use super::{Part21Document, V};
use std::fmt::{self, Write};

pub(super) const HEADER: &str = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('IFC4 catalogue type library'),'2;1');\nFILE_NAME('catalogue.ifc','1970-01-01T00:00:00',(''),(''),'','semio ISO 16757 catalogue','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n";
pub(super) const FOOTER: &str = "ENDSEC;\nEND-ISO-10303-21;\n";
const TEXT_BYTES: usize = 384;
const TASKS: usize = 8;

#[derive(semio_framework_value::RetireOwned)]
struct InlineText { bytes: [u8; TEXT_BYTES], len: usize }

impl InlineText {
    fn new() -> Self { Self { bytes: [0; TEXT_BYTES], len: 0 } }
}

impl Write for InlineText {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        let end = self.len.checked_add(value.len()).filter(|end| *end <= TEXT_BYTES).ok_or(fmt::Error)?;
        self.bytes[self.len..end].copy_from_slice(value.as_bytes());
        self.len = end;
        Ok(())
    }
}

#[derive(Clone, Copy)]
#[derive(semio_framework_value::RetireOwned)]
struct Path { indices: [usize; 4], len: usize }

impl Path {
    fn new() -> Self { Self { indices: [0; 4], len: 0 } }
    fn push(&mut self, index: usize) { self.indices[self.len] = index; self.len += 1; }
    fn slice(&self) -> &[usize] { &self.indices[..self.len] }
}


#[derive(Clone, Copy)]
#[derive(semio_framework_value::RetireOwned)]
enum Token { Header, Footer, RecordEnd, Left, Right, Comma, Quote, DoubleQuote, Dot, Dollar, Star, Apostrophe, Backslash, X2, X4, EscapeEnd, Scratch }

impl Token {
    fn bytes(self, scratch: &InlineText) -> &[u8] {
        match self {
            Self::Header => HEADER.as_bytes(), Self::Footer => FOOTER.as_bytes(), Self::RecordEnd => b");\n",
            Self::Left => b"(", Self::Right => b")", Self::Comma => b",", Self::Quote => b"'", Self::DoubleQuote => b"\"",
            Self::Dot => b".", Self::Dollar => b"$", Self::Star => b"*", Self::Apostrophe => b"''",
            Self::Backslash => br"\X2\005C\X0\", Self::X2 => br"\X2\", Self::X4 => br"\X4\", Self::EscapeEnd => br"\X0\",
            Self::Scratch => &scratch.bytes[..scratch.len],
        }
    }
}

#[derive(semio_framework_value::RetireOwned)]
enum RawKind { Binary, Enumeration, Typed }

#[derive(semio_framework_value::RetireOwned)]
enum Task {
    Text { token: Token, offset: usize },
    Raw { path: Path, offset: usize, kind: RawKind },
    Items { path: Path, next: usize },
    Value { path: Path },
    StringBody { path: Path, offset: usize },
    StringScan { path: Path, start: usize, offset: usize, wide: bool },
    StringRun { path: Path, offset: usize, end: usize, wide: bool },
}

/// 📄 Canonical byte cursor over the fixed-header, simple-entity IFC projection.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct IfcByteWriter {
    document: Part21Document,
    next_record: usize,
    instance: usize,
    scratch: InlineText,
    tasks: [Option<Task>; TASKS],
    task_count: usize,
}

impl IfcByteWriter {
    pub(super) fn new(document: Part21Document) -> Self {
        Self { document, next_record: 0, instance: 0, scratch: InlineText::new(), tasks: std::array::from_fn(|_| None), task_count: 0 }
    }

    pub(super) fn complete(&self) -> bool {
        self.next_record == self.document.instances.len() + 2 && self.task_count == 0
    }

    pub(super) fn records(&self) -> usize {
        if self.task_count == 0 { self.next_record } else { self.next_record.saturating_sub(1) }
    }

    fn push(&mut self, task: Task) {
        self.tasks[self.task_count] = Some(task);
        self.task_count += 1;
    }

    fn pop(&mut self) -> Option<Task> {
        if self.task_count == 0 { return None; }
        self.task_count -= 1;
        self.tasks[self.task_count].take()
    }

    fn text(&mut self, token: Token) { self.push(Task::Text { token, offset: 0 }); }

    fn formatted(&mut self, text: InlineText) { self.scratch = text; self.text(Token::Scratch); }

    fn items(&self, path: &[usize]) -> &[V] {
        let mut items = &self.document.instances[self.instance].entities[0].1[..];
        for &index in path {
            items = match &items[index] { V::List(items) | V::Typed { items, .. } => items, _ => unreachable!("IFC value path") };
        }
        items
    }

    fn value(&self, path: &[usize]) -> &V {
        let (last, parent) = path.split_last().expect("IFC value path");
        &self.items(parent)[*last]
    }

    fn string(&self, path: &[usize]) -> &str {
        match self.value(path) { V::Str(value) => value, _ => unreachable!("IFC string path") }
    }

    /// ⏭️ Performs one work unit, emitting at most one byte.
    pub(super) fn step(&mut self) -> Option<u8> {
        if self.task_count == 0 {
            let count = self.document.instances.len();
            if self.next_record == 0 {
                self.text(Token::Header);
            } else if self.next_record <= count {
                self.instance = self.next_record - 1;
                let instance = &self.document.instances[self.instance];
                assert_eq!(instance.entities.len(), 1, "IFC projection emits simple entities");
                let mut prefix = InlineText::new();
                write!(&mut prefix, "#{}={}(", instance.id, instance.entities[0].0).expect("fixed IFC entity prefix");
                self.text(Token::RecordEnd);
                self.push(Task::Items { path: Path::new(), next: 0 });
                self.formatted(prefix);
            } else if self.next_record == count + 1 {
                self.text(Token::Footer);
            } else { return None; }
            self.next_record += 1;
            return None;
        }
        match self.pop().expect("pending IFC task") {
            Task::Text { token, offset } => {
                let bytes = token.bytes(&self.scratch);
                let byte = bytes[offset];
                if offset + 1 < bytes.len() { self.push(Task::Text { token, offset: offset + 1 }); }
                Some(byte)
            }
            Task::Raw { path, offset, kind } => {
                let text = match (self.value(path.slice()), &kind) {
                    (V::Binary(value), RawKind::Binary) | (V::Enum(value), RawKind::Enumeration) => value.as_str(),
                    (V::Typed { name, .. }, RawKind::Typed) => name.as_str(),
                    _ => unreachable!("IFC raw value"),
                };
                if text.is_empty() { return None; }
                let byte = text.as_bytes()[offset];
                if offset + 1 < text.len() { self.push(Task::Raw { path, offset: offset + 1, kind }); }
                Some(byte)
            }
            Task::Items { mut path, next } => {
                if next < self.items(path.slice()).len() {
                    self.push(Task::Items { path: path, next: next + 1 });
                    path.push(next);
                    self.push(Task::Value { path });
                    if next != 0 { self.text(Token::Comma); }
                }
                None
            }
            Task::Value { path } => {
                match self.value(path.slice()) {
                    V::Ref(id) => { let mut text = InlineText::new(); write!(&mut text, "#{id}").expect("fixed IFC reference"); self.formatted(text); }
                    V::Int(value) => { let mut text = InlineText::new(); write!(&mut text, "{value}").expect("fixed IFC integer"); self.formatted(text); }
                    V::Real(value) => { let mut text = InlineText::new(); write!(&mut text, "{value}").expect("fixed IFC real"); self.formatted(text); }
                    V::Unset => self.text(Token::Dollar),
                    V::Derived => self.text(Token::Star),
                    V::Str(_) => { self.text(Token::Quote); self.push(Task::StringBody { path, offset: 0 }); self.text(Token::Quote); }
                    V::Binary(_) => { self.text(Token::DoubleQuote); self.push(Task::Raw { path, offset: 0, kind: RawKind::Binary }); self.text(Token::DoubleQuote); }
                    V::Enum(_) => { self.text(Token::Dot); self.push(Task::Raw { path, offset: 0, kind: RawKind::Enumeration }); self.text(Token::Dot); }
                    V::List(_) => { self.text(Token::Right); self.push(Task::Items { path, next: 0 }); self.text(Token::Left); }
                    V::Typed { .. } => { self.text(Token::Right); self.push(Task::Items { path: path, next: 0 }); self.text(Token::Left); self.push(Task::Raw { path, offset: 0, kind: RawKind::Typed }); }
                }
                None
            }
            Task::StringBody { path, offset } => {
                let text = self.string(path.slice());
                let Some(character) = text[offset..].chars().next() else { return None };
                let next = offset + character.len_utf8();
                if character == '\'' {
                    self.push(Task::StringBody { path, offset: next });
                    self.text(Token::Apostrophe);
                } else if character == '\\' {
                    self.push(Task::StringBody { path, offset: next });
                    self.text(Token::Backslash);
                } else if (' '..='~').contains(&character) {
                    self.push(Task::StringBody { path, offset: next });
                    return Some(character as u8);
                } else {
                    self.push(Task::StringScan { path, start: offset, offset: next, wide: (character as u32) > 0xffff });
                }
                None
            }
            Task::StringScan { path, start, offset, wide } => {
                let text = self.string(path.slice());
                if let Some(character) = text[offset..].chars().next() {
                    if character != '\'' && character != '\\' && !(' '..='~').contains(&character) {
                        self.push(Task::StringScan { path, start, offset: offset + character.len_utf8(), wide: wide || (character as u32) > 0xffff });
                        return None;
                    }
                }
                self.push(Task::StringBody { path: path, offset });
                self.push(Task::StringRun { path, offset: start, end: offset, wide });
                self.text(if wide { Token::X4 } else { Token::X2 });
                None
            }
            Task::StringRun { path, offset, end, wide } => {
                if offset == end { self.text(Token::EscapeEnd); return None; }
                let character = self.string(path.slice())[offset..].chars().next().expect("IFC escape character");
                self.push(Task::StringRun { path, offset: offset + character.len_utf8(), end, wide });
                let mut text = InlineText::new();
                if wide { write!(&mut text, "{:08X}", character as u32) } else { write!(&mut text, "{:04X}", character as u32) }.expect("fixed IFC escape");
                self.formatted(text);
                None
            }
        }
    }
}
