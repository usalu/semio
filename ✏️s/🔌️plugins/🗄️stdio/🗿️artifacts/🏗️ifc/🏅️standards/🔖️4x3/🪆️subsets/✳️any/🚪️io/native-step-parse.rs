//! 🧱️ Funded list census and retained value frames construct actual IFC headers, complex rows and reference indexes.
use super::{
    IfcSnapshot, IfcValue, MAX_DEPTH, NativeStepPreflightCounts, Port, invalid,
    lex::{Lexer, StepSource, Token},
    limit,
};
use semio_framework_value::{RetireOwned, ValueError};
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcComplexType, IfcEntity, IfcHeader, IfcTypedValue};
use std::mem::{size_of, take};
#[derive(Default, Clone, Copy, RetireOwned)]
struct List {
    items: usize,
    words: usize,
}
#[derive(RetireOwned)]
struct Frame {
    items: Vec<IfcValue>,
    name: Option<String>,
    mode: u8,
}
#[derive(Default, RetireOwned)]
struct GrammarFrontier {
    lexer: Lexer,
    list: usize,
    look: Option<Token>,
}
#[derive(Default, RetireOwned)]
pub(super) struct Receiving {
    grammar: GrammarFrontier,
    pub snapshot: Option<IfcSnapshot>,
    pub error_text: String,
    pub(super) header_offsets: [usize; 3],
    lists: Vec<List>,
    frames: Vec<Frame>,
    pending: Option<IfcValue>,
    args: Vec<IfcValue>,
    entity: Option<IfcEntity>,
    component: Option<IfcComplexType>,
    text: String,
    ids: Vec<(u64, usize)>,
    refs: Vec<(u64, usize)>,
    identity_frontier: super::identities::IdentityFrontier,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, RetireOwned)]
pub(super) struct CensusCounter {
    pub entities: usize,
    pub references: usize,
    pub lists: usize,
    pub tokens: usize,
    previous: u8,
}
impl CensusCounter {
    pub(super) fn observe(&mut self, token: Token, port: &mut Port<'_, '_, '_>) -> Result<bool, ValueError> {
        let need = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: size_of::<Self>(), maximum_depth: 2, ..Default::default() };
        let grant = port.body.remaining_grant();
        if grant.maximum_items < need.maximum_items || grant.maximum_copy_bytes < need.maximum_copy_bytes || grant.maximum_depth < need.maximum_depth { return Ok(false); }
        let next = self.next(token)?;
        port.effect(size_of::<Self>(), || *self = next)?;
        Ok(true)
    }
    pub(super) fn next(&self, token: Token) -> Result<Self, ValueError> {
        let mut next = *self;
        next.tokens = next.tokens.checked_add(1).filter(|n| *n <= 8_000_000).ok_or_else(|| limit("STEP source exceeds token admission"))?;
        if token.kind == b'(' { next.lists = next.lists.checked_add(1).filter(|n| *n <= 2_000_000).ok_or_else(|| limit("STEP source exceeds list admission"))?; }
        if token.kind == b'R' { next.references += 1; }
        if token.kind == b'=' && next.previous == b'R' {
            next.entities += 1;
            if next.entities > 1_000_000 { return Err(limit("STEP source exceeds entity admission")); }
        }
        next.previous = token.kind;
        Ok(next)
    }
}
fn funded_count(counts: &mut CensusCounter, token: Token, port: &mut Port<'_, '_, '_>) -> Result<(), ValueError> {
    while !counts.observe(token, port)? {
        port.body.admit_frontier(semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: size_of::<CensusCounter>(), maximum_depth: 2, ..Default::default() })?;
    }
    Ok(())
}

pub(super) fn final_counts(counts: CensusCounter) -> Result<NativeStepPreflightCounts, ValueError> {
    let references = counts.references.checked_sub(counts.entities).ok_or_else(|| invalid("STEP identity census differs from references"))?;
    Ok(NativeStepPreflightCounts { entities: counts.entities, references, lists: counts.lists, tokens: counts.tokens })
}

fn census(source: &dyn StepSource, state: &mut Receiving, port: &mut Port<'_, '_, '_>, preflight: Option<NativeStepPreflightCounts>) -> Result<(usize, usize), ValueError> {
    let mut actual = CensusCounter::default();
    let counts = match preflight {
        Some(counts) => counts,
        None => {
            let mut lexer = Lexer::default();
            loop {
                let token = lexer.token(source, port)?;
                if token.kind == 0 { break; }
                funded_count(&mut actual, token, port)?;
            }
            final_counts(actual)?
        },
    };
    port.vector(counts.lists, &mut state.lists)?;
    let mut lexer = Lexer::default();
    let mut stack = [0usize; MAX_DEPTH + 3];
    let mut depth = 0;
    loop {
        let t = lexer.token(source, port)?;
        if t.kind == 0 {
            break;
        }
        if preflight.is_some() { funded_count(&mut actual, t, port)?; }
        if t.kind == b')' {
            if depth == 0 {
                return Err(invalid("unbalanced STEP closing list"));
            }
            depth -= 1;
            continue;
        }
        if depth > 0 {
            let entry = &mut state.lists[stack[depth - 1]];
            if entry.items == 0 {
                port.effect(size_of::<usize>(), || entry.items = 1)?;
            }
            if t.kind == b',' {
                port.effect(size_of::<usize>(), || entry.items += 1)?;
            }
            if t.kind == b'K' {
                port.effect(size_of::<usize>(), || entry.words += 1)?;
            }
        }
        if t.kind == b'(' {
            if depth == stack.len() {
                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "STEP source exceeds nesting admission"));
            }
            if state.lists.len() >= counts.lists { return Err(invalid("STEP list census differs from source")); }
            stack[depth] = state.lists.len();
            depth += 1;
            port.effect(size_of::<List>(), || state.lists.push(List::default()))?;
        }
    }
    if depth != 0 {
        return Err(invalid("unclosed STEP source list"));
    }
    if state.lists.len() != counts.lists || preflight.is_some() && final_counts(actual)? != counts {
        return Err(invalid("STEP preflight census differs from source"));
    }
    Ok((counts.entities, counts.references))
}
struct Parser<'a, 'b, 'c, 'd, 'e, 'f> {
    source: &'a dyn StepSource,
    state: &'b mut Receiving,
    port: &'c mut Port<'d, 'e, 'f>,
    table: Option<&'a super::NativeStepListTable>,
}
impl Parser<'_, '_, '_, '_, '_, '_> {
    fn next(&mut self) -> Result<Token, ValueError> {
        match self.state.grammar.look.take() {
            Some(t) => {
                self.port.at(t.start.offset);
                Ok(t)
            }
            None => self.state.grammar.lexer.token(self.source, self.port),
        }
    }
    fn expected(&mut self, kind: u8) -> Result<Token, ValueError> {
        let t = self.next()?;
        if t.kind != kind {
            return Err(invalid("unexpected STEP token for declared grammar"));
        }
        Ok(t)
    }
    fn word(&mut self, word: &str) -> Result<(), ValueError> {
        let t = self.next()?;
        if !t.is(word) {
            return Err(invalid("mandatory STEP record is missing or out of order"));
        }
        Ok(())
    }
    fn command(&mut self, word: &str) -> Result<(), ValueError> {
        self.word(word)?;
        self.expected(b';')?;
        Ok(())
    }
    fn open(&mut self) -> Result<List, ValueError> {
        let t = self.expected(b'(')?;
        self.port.at(t.start.offset);
        let entry = match self.table {
            Some(table) => {
                let extent = table.parser_extent(self.state.grammar.list, self.port)?;
                if extent.opening != t.start.offset { return Err(invalid("STEP list table differs from grammar")); }
                List { items: extent.items, words: extent.keywords }
            },
            None => self.state.lists.get(self.state.grammar.list).copied().ok_or_else(|| invalid("STEP list census differs from grammar"))?,
        };
        self.port.effect(size_of::<usize>(), || self.state.grammar.list += 1)?;
        Ok(entry)
    }
    fn text(&mut self, token: Token) -> Result<(), ValueError> {
        self.state.grammar.lexer.decode(self.source, token, &mut self.state.text, self.port)
    }
    fn frame(&mut self, typed: bool) -> Result<(), ValueError> {
        let entry = self.open()?;
        if self.state.frames.len() > MAX_DEPTH {
            return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "STEP value exceeds nesting admission"));
        }
        self.port.effect(size_of::<Frame>(), || self.state.frames.push(Frame { items: Vec::new(), name: None, mode: 0 }))?;
        let frame = self.state.frames.last_mut().unwrap();
        self.port.vector(entry.items, &mut frame.items)?;
        if typed {
            self.port.effect(size_of::<String>(), || frame.name = Some(take(&mut self.state.text)))?;
        }
        Ok(())
    }
    fn list(&mut self) -> Result<(), ValueError> {
        self.frame(false)?;
        while !self.advance_list()? {}
        Ok(())
    }

    /// 🪆️ Advances one admitted argument transition and reports when the outer list closes.
    fn advance_list(&mut self) -> Result<bool, ValueError> {
        if self.state.pending.is_some() {
            let frame = self.state.frames.last_mut().unwrap();
            if frame.items.len() == frame.items.capacity() {
                return Err(invalid("STEP argument count differs from its admitted list"));
            }
            self.port.effect(size_of::<IfcValue>(), || {
                frame.items.push(self.state.pending.take().unwrap());
                frame.mode = 1;
            })?;
        }
        let t = self.next()?;
        let mode = self.state.frames.last().unwrap().mode;
        if t.kind == b')' {
            if mode == 2 {
                return Err(invalid("STEP list ends after a comma"));
            }
            let outer = self.state.frames.len() == 1;
            let output_bytes = if outer { size_of::<Vec<IfcValue>>() } else { size_of::<IfcValue>() };
            self.port.effect(size_of::<Frame>() + output_bytes, || {
                let Frame { name, items, .. } = self.state.frames.pop().unwrap();
                if outer {
                    debug_assert!(name.is_none());
                    self.state.args = items;
                } else {
                    self.state.pending = Some(match name {
                        Some(name) => IfcValue::TypedValue(IfcTypedValue { name, items }),
                        None => IfcValue::Aggregate(items),
                    });
                }
            })?;
            return Ok(outer);
        }
        if mode == 1 {
            if t.kind != b',' {
                return Err(invalid("STEP arguments require comma separators"));
            }
            self.port.effect(1, || self.state.frames.last_mut().unwrap().mode = 2)?;
            return Ok(false);
        }
        match t.kind {
            b'(' => {
                self.state.grammar.look = Some(t);
                self.frame(false)?;
            }
            b'K' => {
                if !t.name {
                    return Err(invalid("invalid STEP typed value name"));
                }
                self.text(t)?;
                self.frame(true)?;
            }
            b'$' | b'*' => self.port.effect(size_of::<IfcValue>(), || self.state.pending = Some(if t.kind == b'$' { IfcValue::Unset } else { IfcValue::Derived }))?,
            b'R' => {
                if t.id == 0 {
                    return Err(invalid("STEP references must be positive"));
                }
                if self.state.refs.len() == self.state.refs.capacity() {
                    return Err(invalid("STEP reference census differs from grammar"));
                }
                self.port.effect(size_of::<(u64, usize)>() + size_of::<IfcValue>(), || {
                    self.state.refs.push((t.id, t.start.offset));
                    self.state.pending = Some(IfcValue::Reference(t.id));
                })?;
            }
            b'S' | b'B' | b'E' => {
                self.text(t)?;
                self.port.effect(size_of::<IfcValue>(), || {
                    self.state.pending = Some(match t.kind {
                        b'S' => IfcValue::String(take(&mut self.state.text)),
                        b'B' => IfcValue::Binary(take(&mut self.state.text)),
                        _ => IfcValue::Enum(take(&mut self.state.text)),
                    })
                })?;
            }
            b'N' => {
                if t.real {
                    let number = self.state.grammar.lexer.real_number(self.source, t, &mut self.state.text, self.port)?;
                    self.port.effect(size_of::<IfcValue>(), || self.state.pending = Some(IfcValue::Real(number)))?;
                } else {
                    self.port.effect(size_of::<i64>() + size_of::<IfcValue>(), || {
                        t.integer().map(|number| self.state.pending = Some(IfcValue::Integer(number)))
                    })?.ok_or_else(|| invalid("STEP integer exceeds signed64"))?;
                }
            }
            _ => return Err(invalid("STEP argument requires a value")),
        }
        Ok(false)
    }
    fn header(&mut self, index: usize, word: &str) -> Result<(), ValueError> {
        let token = self.next()?;
        if !token.is(word) {
            return Err(invalid("mandatory STEP HEADER record is missing or out of order"));
        }
        self.port.effect(size_of::<usize>(), || self.state.header_offsets[index] = token.start.offset)?;
        self.list()?;
        self.expected(b';')?;
        let header = &mut self.state.snapshot.as_mut().unwrap().header;
        let destination = match index {
            0 => &mut header.file_description,
            1 => &mut header.file_name,
            _ => &mut header.file_schema,
        };
        self.port.effect(size_of::<Vec<IfcValue>>(), || *destination = take(&mut self.state.args))?;
        Ok(())
    }
    /// 🚪️ Receives the next DATA record or consumes the section terminator.
    fn advance_data(&mut self) -> Result<bool, ValueError> {
        let token = self.next()?;
        if token.is("ENDSEC") {
            self.expected(b';')?;
            return Ok(true);
        }
        if token.kind != b'R' {
            return Err(invalid("STEP DATA requires an instance or ENDSEC"));
        }
        self.entity(token)?;
        Ok(false)
    }

    fn entity(&mut self, token: Token) -> Result<(), ValueError> {
        if token.id == 0 {
            return Err(invalid("STEP instance identifiers must be positive"));
        }
        if self.state.ids.len() == self.state.ids.capacity() {
            return Err(invalid("STEP instance count differs from admission"));
        }
        self.port.effect(size_of::<(u64, usize)>(), || self.state.ids.push((token.id, token.start.offset)))?;
        self.expected(b'=')?;
        self.port.effect(size_of::<IfcEntity>(), || self.state.entity = Some(IfcEntity { id: token.id, name: String::new(), args: Vec::new(), complex: Vec::new() }))?;
        let t = self.next()?;
        if t.kind == b'(' {
            self.state.grammar.look = Some(t);
            let entry = self.open()?;
            self.port.vector(entry.words.saturating_sub(1), &mut self.state.entity.as_mut().unwrap().complex)?;
            if entry.words == 0 {
                return Err(invalid("STEP complex instance requires components"));
            }
            loop {
                let name = self.next()?;
                if name.kind == b')' {
                    break;
                }
                if name.kind != b'K' || !name.name {
                    return Err(invalid("STEP complex component requires a valid name"));
                }
                self.text(name)?;
                self.port.effect(size_of::<IfcComplexType>(), || self.state.component = Some(IfcComplexType { name: take(&mut self.state.text), args: Vec::new() }))?;
                self.list()?;
                self.port.effect(size_of::<Vec<IfcValue>>(), || self.state.component.as_mut().unwrap().args = take(&mut self.state.args))?;
                let entity = self.state.entity.as_mut().unwrap();
                if entity.name.is_empty() {
                    self.port.effect(size_of::<IfcComplexType>(), || {
                        let component = self.state.component.as_mut().unwrap();
                        entity.name = take(&mut component.name);
                        entity.args = take(&mut component.args);
                        self.state.component = None;
                    })?;
                    continue;
                }
                if entity.complex.len() == entity.complex.capacity() {
                    return Err(invalid("STEP complex component count exceeds admission"));
                }
                self.port.effect(size_of::<IfcComplexType>(), || entity.complex.push(self.state.component.take().unwrap()))?;
            }
        } else {
            if t.kind != b'K' || !t.name {
                return Err(invalid("STEP entity requires a valid name"));
            }
            self.text(t)?;
            self.port.effect(size_of::<String>(), || self.state.entity.as_mut().unwrap().name = take(&mut self.state.text))?;
            self.list()?;
            self.port.effect(size_of::<Vec<IfcValue>>(), || self.state.entity.as_mut().unwrap().args = take(&mut self.state.args))?;
        }
        self.expected(b';')?;
        self.port.effect(size_of::<IfcEntity>(), || self.state.snapshot.as_mut().unwrap().entities.push(self.state.entity.take().unwrap()))?;
        Ok(())
    }
}
fn strings(values: &[IfcValue], port: &mut Port<'_, '_, '_>) -> Result<(), ValueError> {
    if values.is_empty() {
        return Err(invalid("STEP header string lists must be nonempty"));
    }
    for value in values {
        if !port.effect(size_of::<IfcValue>(), || matches!(value, IfcValue::String(_)))? {
            return Err(invalid("STEP header list must contain only strings"));
        }
    }
    Ok(())
}
fn header(source: &IfcHeader, origins: &[usize; 3], description_checked: bool, port: &mut Port<'_, '_, '_>) -> Result<(), ValueError> {
    if !description_checked {
        port.at(origins[0]);
        match source.file_description.as_slice() {
            [IfcValue::Aggregate(values), IfcValue::String(_)] => strings(values, port)?,
            _ => return Err(invalid("FILE_DESCRIPTION requires its two typed attributes")),
        }
    }
    port.at(origins[1]);
    match source.file_name.as_slice() {
        [IfcValue::String(_), IfcValue::String(_), IfcValue::Aggregate(a), IfcValue::Aggregate(b), IfcValue::String(_), IfcValue::String(_), IfcValue::String(_)] => {
            strings(a, port)?;
            strings(b, port)?;
        }
        _ => return Err(invalid("FILE_NAME requires its seven typed attributes")),
    }
    port.at(origins[2]);
    if !port.effect(size_of::<IfcValue>(), || matches!(source.file_schema.as_slice(),[IfcValue::Aggregate(v)]if matches!(v.as_slice(),[IfcValue::String(name)]if name==super::super::IFC4X3_STEP_SCHEMA)))? {
        return Err(invalid("FILE_SCHEMA must contain exactly IFC4X3_ADD2"));
    }
    Ok(())
}
pub(super) fn receive(source: &dyn StepSource, state: &mut Receiving, port: &mut Port<'_, '_, '_>, preparation: super::Preparation<'_>, description_checked: bool) -> Result<(), ValueError> {
    use super::Preparation;
    let (entities, references, table, after_header) = match preparation {
        Preparation::Lists { table, counts, after_header } => (counts.entities, counts.references, Some((table, counts.lists)), Some(after_header)),
        Preparation::Census(counts) => {
            let (entities, references) = census(source, state, port, Some(counts))?;
            (entities, references, None, None)
        },
        Preparation::Unprepared => {
            let (entities, references) = census(source, state, port, None)?;
            (entities, references, None, None)
        },
    };
    port.vector(MAX_DEPTH + 1, &mut state.frames)?;
    port.vector(entities, &mut state.ids)?;
    port.vector(references, &mut state.refs)?;
    port.effect(size_of::<IfcSnapshot>(), || state.snapshot = Some(IfcSnapshot { schema: String::new(), header: IfcHeader { file_description: Vec::new(), file_name: Vec::new(), file_schema: Vec::new() }, entities: Vec::new() }))?;
    let graph = state.snapshot.as_mut().unwrap();
    port.text("stdio.ifc".len(), &mut graph.schema)?;
    port.effect("stdio.ifc".len(), || graph.schema.push_str("stdio.ifc"))?;
    port.vector(entities, &mut graph.entities)?;
    if let Some(offset) = after_header {
        port.effect(size_of::<Lexer>(), || state.grammar.lexer = Lexer::after_command(offset))?;
    }
    let mut parser = Parser { source, state, port, table: table.map(|(table, _)| table) };
    if after_header.is_none() {
        for command in super::exchange_start::OPENING_COMMANDS { parser.command(command)?; }
    }
    if description_checked {
        parser.port.effect(size_of::<usize>(), || parser.state.grammar.list = 2)?;
    } else {
        parser.header(0, "FILE_DESCRIPTION")?;
    }
    parser.header(1, "FILE_NAME")?;
    parser.header(2, "FILE_SCHEMA")?;
    header(&parser.state.snapshot.as_ref().unwrap().header, &parser.state.header_offsets, description_checked, parser.port)?;
    parser.command("ENDSEC")?;
    parser.command("DATA")?;
    while !parser.advance_data()? {}
    parser.command("END-ISO-10303-21")?;
    if parser.next()?.kind != 0 {
        return Err(invalid("unexpected source after STEP exchange structure"));
    }
    if parser.state.grammar.list != table.map_or(parser.state.lists.len(), |(_, count)| count) {
        return Err(invalid("STEP list census was not consumed"));
    }
    while !parser.state.identity_frontier.complete() {
        super::identities::advance_native(&mut parser.state.identity_frontier, &mut parser.state.ids, &parser.state.refs, parser.port)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "native-step-grammar-tests.rs"]
mod tests;
