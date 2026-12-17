//! ⏳️ The canonical document encoder in bounded steps: one owned record is walked field by field and table row run by row run, so no step encodes the whole document and the finished bytes equal `encode_document` exactly.

use semio_framework_dsl_record::{FieldValue, RecordSpec, RecordValue};
use semio_framework_pack_error::PackRefusal;
use semio_framework_pack_record_schema::{schema_hash, table_spec_of};
use semio_framework_replication_codec::{write_varint_u64, ByteRange};
use std::collections::btree_map;
use super::canonical_forms::{check_depth, walk_table_rows_for_symbols, walk_value_for_symbols, EncCtx, IndexRun, OrderedTally, SymbolIndex};
use super::record_encode::{encoded_field_ids, encode_value};
use super::table_soa::{ColumnScan, encode_table_column_rows, encode_table_head, table_columns};
use super::EncodeOptions;
use semio_framework_pack_record_encode::{field_required_chunked, rows_required_chunked};
use semio_framework_replication_codec::DeflateStepper;

/// 🧮️ Frame bytes one work unit of a step covers: a deflate input byte, a stored byte written or a raw byte hashed.
pub const FRAME_BYTES_PER_UNIT: usize = 32;

/// 🧷️ Rows one work unit of a table column's presence scan covers: a scan visits a row in a few nanoseconds.
const HEAD_ROWS_PER_UNIT: usize = 8;

/// 🧭️ Where the document frame being written stands: compressed in bounded input runs, hashed into the footer digest, then framed to the sink in bounded runs.
enum FrameState {
    Idle,
    Deflating { stepper: DeflateStepper, from: usize, to: usize },
    Hashing { stored: Vec<u8>, from: usize, to: usize, hashed: usize },
    Emitting { stored: Vec<u8>, emitted: usize },
}

/// 🔖️ Where the symbols segment stands: deflated in bounded input runs, then framed to the sink in bounded runs.
enum SymbolSegment {
    Idle,
    Deflating(DeflateStepper),
    Emitting { stored: Vec<u8>, emitted: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Symbols,
    Index,
    Segment,
    Body,
    Unindex,
    Frames,
    Finish,
    Done,
}

struct TableRun {
    element: RecordSpec,
    columns: Vec<usize>,
    column: usize,
    row: usize,
    started: bool,
    headed: bool,
    scan: Option<ColumnScan>,
}

/// 🎟️ One bounded step's outcome: more steps remain, or the complete document bytes.
#[derive(Debug, PartialEq, Eq)]
pub enum ResumableDocumentStep {
    Pending,
    Complete(Vec<u8>),
}

/// ⏳️ Encodes one owned `RecordValue` document across bounded steps. Dropping it between steps abandons the encode without publishing anything.
pub struct ResumableDocumentEncoder {
    spec: RecordSpec,
    record: RecordValue,
    options: EncodeOptions,
    phase: Phase,
    ids: Vec<u16>,
    field: usize,
    table: Option<TableRun>,
    tally: OrderedTally,
    chunked: bool,
    symbol_run: Option<btree_map::IntoIter<String, (u64, bool)>>,
    payload: Vec<u8>,
    symbol_segment: SymbolSegment,
    symbol_base: u64,
    symbol_index: SymbolIndex,
    index_run: Option<IndexRun>,
    pending_symbol: Option<(String, usize)>,
    spent_units: usize,
    writer: Option<semio_framework_pack_format::PackWriter<Vec<u8>>>,
    symbol_count: u64,
    field_count: u64,
    body: Vec<u8>,
    frame: usize,
    frame_state: FrameState,
    handled_bytes: usize,
    document_start: u64,
    document_end: u64,
}

fn resolve<T>(future: impl std::future::Future<Output = T>) -> T {
    ::semio_framework_async::poll::resolve_ready(future)
}

impl ResumableDocumentEncoder {
    /// 🌱️ Starts an encode of `record` under `spec`; no byte is produced before the first step.
    pub fn new(spec: RecordSpec, record: RecordValue, options: EncodeOptions) -> Self {
        let mut ids: Vec<u16> = record.fields.iter().filter(|(_, value)| !matches!(value, FieldValue::Absent)).map(|(id, _)| *id).collect();
        ids.sort_unstable();
        let field_count = ids.len() as u64;
        Self {
            spec,
            record,
            options,
            phase: Phase::Symbols,
            ids,
            field: 0,
            table: None,
            tally: OrderedTally::default(),
            chunked: false,
            symbol_run: None,
            payload: Vec::new(),
            symbol_segment: SymbolSegment::Idle,
            symbol_base: 0,
            symbol_index: SymbolIndex::default(),
            index_run: None,
            pending_symbol: None,
            spent_units: 0,
            writer: None,
            symbol_count: 0,
            field_count,
            body: Vec::new(),
            frame: 0,
            frame_state: FrameState::Idle,
            handled_bytes: 0,
            document_start: 0,
            document_end: 0,
        }
    }

    /// 🧮️ Advances by about `units` rows or fields, always at least one action, and keeps going while `more` allows. Every action spends at most the remaining units (a deflate match or a row may overshoot by a few), so a step's work never depends on the document: only the finish action and the opening of a segment are indivisible.
    pub fn step(&mut self, units: usize, more: &mut dyn FnMut() -> bool) -> Result<ResumableDocumentStep, PackRefusal> {
        let mut budget = units.max(1);
        self.handled_bytes = 0;
        self.spent_units = 0;
        loop {
            let spent = match self.phase {
                Phase::Symbols => self.symbols(budget)?,
                Phase::Index => self.index(budget),
                Phase::Segment => self.segment(budget)?,
                Phase::Body => self.body(budget)?,
                Phase::Unindex => self.unindex(budget),
                Phase::Frames => self.frames(budget)?,
                Phase::Finish => return self.finish().map(ResumableDocumentStep::Complete),
                Phase::Done => return Ok(ResumableDocumentStep::Pending),
            };
            self.spent_units += spent;
            budget = budget.saturating_sub(spent);
            if budget == 0 || !more() {
                return Ok(ResumableDocumentStep::Pending);
            }
        }
    }

    fn shape_of(&self, id: u16) -> Option<&semio_framework_dsl_record::Shape> {
        self.spec.fields.iter().find(|field| field.id == id).map(|field| &field.shape)
    }

    fn table_run(&self, id: u16) -> Option<TableRun> {
        let (Some(FieldValue::List(_)), Some(producer)) = (self.record.fields.get(&id), table_spec_of(self.shape_of(id))) else { return None };
        let element = (producer.ordinary)();
        let columns = table_columns(&element).into_iter().map(|column| element.fields.iter().position(|field| std::ptr::eq(field, column)).unwrap_or_default()).collect();
        Some(TableRun { element, columns, column: 0, row: 0, started: false, headed: false, scan: None })
    }

    /// 📏️ Work units the last [`Self::step`] spent across all its actions: at most its units plus one action's overshoot.
    pub fn spent_units(&self) -> usize {
        self.spent_units
    }

    /// 🏷️ The phase the next step starts in, for diagnostics.
    pub fn phase_name(&self) -> String {
        format!("{:?}", self.phase)
    }

    /// 🔢️ Distinct symbols the document interns: zero until the walk ends, then fixed.
    pub fn symbol_count(&self) -> u64 {
        self.symbol_count
    }

    /// 📏️ Symbol entries the encoder still holds in its counting, ordering and index structures: what [`Self::release`] has to free.
    pub fn held_symbols(&self) -> usize {
        self.tally.entries.len() + self.symbol_index.len() + self.symbol_run.as_ref().map_or(0, ExactSizeIterator::len) + self.index_run.as_ref().map_or(0, IndexRun::remaining)
    }

    fn symbols(&mut self, budget: usize) -> Result<usize, PackRefusal> {
        let Some(&id) = self.ids.get(self.field) else {
            let tally = std::mem::take(&mut self.tally);
            self.symbol_count = tally.qualified;
            self.symbol_index = SymbolIndex::with_capacity(tally.qualified as usize);
            write_varint_u64(&mut self.payload, tally.qualified);
            self.symbol_run = Some(tally.entries.into_iter());
            self.phase = Phase::Index;
            return Ok(budget);
        };
        if self.table.is_none() {
            self.table = self.table_run(id);
            if self.table.is_some() {
                self.chunked |= field_required_chunked(&FieldValue::List(Vec::new()), &self.options)?;
            }
        }
        let value = self.record.fields.get(&id).expect("id came from this record's own keys");
        match (&mut self.table, value) {
            (Some(run), FieldValue::List(rows)) => {
                let end = (run.row + budget).min(rows.len());
                walk_table_rows_for_symbols(&mut self.tally, &run.element, &rows[run.row..end]);
                self.chunked |= rows_required_chunked(&rows[run.row..end], &self.options)?;
                let spent = (end - run.row).max(1);
                run.row = end;
                if end >= rows.len() {
                    self.table = None;
                    self.field += 1;
                }
                Ok(spent)
            }
            _ => {
                let shape = self.spec.fields.iter().find(|field| field.id == id).map(|field| &field.shape);
                walk_value_for_symbols(&mut self.tally, shape, value);
                self.chunked |= field_required_chunked(value, &self.options)?;
                self.field += 1;
                Ok(1)
            }
        }
    }

    fn weight(symbol: &str) -> usize {
        1 + symbol.len() / FRAME_BYTES_PER_UNIT
    }

    fn index(&mut self, budget: usize) -> usize {
        let mut spent = 0;
        while spent < budget {
            let (symbol, copied) = match self.pending_symbol.take() {
                Some(pending) => pending,
                None => {
                    let Some((symbol, (count, forced))) = self.symbol_run.as_mut().and_then(Iterator::next) else {
                        self.symbol_run = None;
                        self.phase = Phase::Segment;
                        return spent;
                    };
                    if !(forced || symbol.len() <= 128 || count >= 2) {
                        spent += Self::weight(&symbol);
                        continue;
                    }
                    write_varint_u64(&mut self.payload, symbol.len() as u64);
                    spent += 1;
                    (symbol, 0)
                }
            };
            let end = symbol.len().min(copied + (budget - spent.min(budget)).max(1) * FRAME_BYTES_PER_UNIT);
            self.payload.extend_from_slice(&symbol.as_bytes()[copied..end]);
            self.handled_bytes += end - copied;
            spent += (end - copied).div_ceil(FRAME_BYTES_PER_UNIT);
            if end < symbol.len() {
                self.pending_symbol = Some((symbol, end));
                continue;
            }
            let position = self.symbol_index.len() as u64;
            self.symbol_index.insert(symbol, position);
        }
        spent
    }

    fn segment(&mut self, budget: usize) -> Result<usize, PackRefusal> {
        let bytes = budget.saturating_mul(FRAME_BYTES_PER_UNIT);
        let kind = semio_framework_replication_codec::KIND_SYMBOLS;
        if self.writer.is_none() {
            let write_options = semio_framework_pack_format::WriteOptions { required_flags: if self.chunked { semio_framework_pack_format::REQUIRED_CHUNKED } else { 0 }, optional_flags: if self.options.canonical { semio_framework_pack_format::OPTIONAL_CANONICAL } else { 0 }, codec: self.options.codec };
            let mut writer = resolve(semio_framework_pack_format::PackWriter::begin(Vec::new(), &write_options))?;
            self.symbol_base = resolve(writer.position());
            match self.options.codec.0 {
                1 => self.symbol_segment = SymbolSegment::Deflating(DeflateStepper::new()),
                0 => {
                    resolve(writer.begin_stored_segment(kind, self.payload.len(), self.payload.len()))?;
                    self.symbol_segment = SymbolSegment::Emitting { stored: std::mem::take(&mut self.payload), emitted: 0 };
                }
                _ => {
                    resolve(writer.write_segment(kind, &self.payload))?;
                    self.payload = Vec::new();
                    self.writer = Some(writer);
                    return Ok(self.open_body(budget));
                }
            }
            self.writer = Some(writer);
            return Ok(1);
        }
        let writer = self.writer.as_mut().expect("opened above");
        match std::mem::replace(&mut self.symbol_segment, SymbolSegment::Idle) {
            SymbolSegment::Idle => Ok(self.open_body(budget)),
            SymbolSegment::Deflating(mut stepper) => {
                let before = stepper.position();
                let done = stepper.step(&self.payload, bytes);
                let consumed = stepper.position() - before;
                self.handled_bytes += consumed;
                if done {
                    let stored = stepper.finish(&self.payload);
                    resolve(writer.begin_stored_segment(kind, stored.len(), self.payload.len()))?;
                    self.payload = Vec::new();
                    self.symbol_segment = SymbolSegment::Emitting { stored, emitted: 0 };
                } else {
                    self.symbol_segment = SymbolSegment::Deflating(stepper);
                }
                Ok(consumed.div_ceil(FRAME_BYTES_PER_UNIT).max(1))
            }
            SymbolSegment::Emitting { stored, emitted } => {
                let end = emitted.saturating_add(bytes).min(stored.len());
                resolve(writer.write_stored_fragment(&stored[emitted..end]))?;
                self.handled_bytes += end - emitted;
                if end >= stored.len() {
                    resolve(writer.finish_stored_segment())?;
                    let length = resolve(writer.position()) - self.symbol_base;
                    writer.remember_symbols(self.symbol_count, ByteRange { offset: self.symbol_base, len: length });
                    return Ok(self.open_body(budget));
                }
                self.symbol_segment = SymbolSegment::Emitting { stored, emitted: end };
                Ok((end - emitted).div_ceil(FRAME_BYTES_PER_UNIT).max(1))
            }
        }
    }

    fn open_body(&mut self, budget: usize) -> usize {
        self.ids = encoded_field_ids(&self.options, Some(&self.spec), &self.record);
        write_varint_u64(&mut self.body, self.ids.len() as u64);
        self.field = 0;
        self.phase = Phase::Body;
        budget.min(1)
    }

    fn unindex(&mut self, budget: usize) -> usize {
        let run = self.index_run.get_or_insert_with(|| std::mem::take(&mut self.symbol_index).into_run());
        let mut left = budget;
        if Self::drain(run, &mut left, |(symbol, _)| Self::weight(symbol)) {
            self.index_run = None;
            self.phase = Phase::Frames;
        }
        budget - left
    }

    fn drain<I: Iterator>(run: &mut I, left: &mut usize, weight: impl Fn(&I::Item) -> usize) -> bool {
        while *left > 0 {
            let Some(item) = run.next() else { return true };
            *left = left.saturating_sub(weight(&item));
        }
        false
    }

    /// 🧹️ Frees everything the encoder still holds that grows with the symbols, `units` entries at a time, and returns whether all is freed: the way to abandon an encode (cancel) without one step that drops every symbol. The encoder is spent afterwards.
    pub fn release(&mut self, units: usize) -> bool {
        let mut left = units.max(1);
        let entries = Self::drain(self.symbol_run.get_or_insert_with(|| std::mem::take(&mut self.tally).entries.into_iter()), &mut left, |(symbol, _)| Self::weight(symbol));
        let index = Self::drain(self.index_run.get_or_insert_with(|| std::mem::take(&mut self.symbol_index).into_run()), &mut left, |(symbol, _)| Self::weight(symbol));
        self.pending_symbol = None;
        let freed = entries && index;
        if freed {
            self.payload = Vec::new();
            self.symbol_segment = SymbolSegment::Idle;
            self.phase = Phase::Done;
        }
        freed
    }

    fn body(&mut self, budget: usize) -> Result<usize, PackRefusal> {
        let Some(&id) = self.ids.get(self.field) else {
            self.phase = Phase::Unindex;
            return Ok(budget);
        };
        if self.table.is_none() {
            self.table = self.table_run(id);
        }
        let Self { spec, record, options, symbol_index, writer, table, body, field, .. } = self;
        let mut context = EncCtx { symbol_index: std::mem::take(symbol_index), writer: writer.as_mut().expect("sealed before its body"), options };
        let value = record.fields.get(&id).expect("id came from this record's own keys");
        let shape = spec.fields.iter().find(|field| field.id == id).map(|field| &field.shape);
        let outcome = Self::body_field(&mut context, table, id, value, shape, budget, body);
        *symbol_index = context.symbol_index;
        let (spent, done) = outcome?;
        if done {
            *table = None;
            *field += 1;
        }
        Ok(spent)
    }

    fn body_field(context: &mut EncCtx<'_>, table: &mut Option<TableRun>, id: u16, value: &FieldValue, shape: Option<&semio_framework_dsl_record::Shape>, budget: usize, body: &mut Vec<u8>) -> Result<(usize, bool), PackRefusal> {
        if let (Some(run), FieldValue::List(rows)) = (table, value) {
            return Self::table_units(context, run, rows, id, budget, body);
        }
        write_varint_u64(body, id as u64);
        encode_value(context, shape, value, 1, body)?;
        Ok((1, true))
    }

    fn table_units(context: &mut EncCtx<'_>, run: &mut TableRun, rows: &[FieldValue], id: u16, budget: usize, body: &mut Vec<u8>) -> Result<(usize, bool), PackRefusal> {
        if !run.started {
            check_depth(context.options.limits.max_depth, 1)?;
            write_varint_u64(body, id as u64);
            encode_table_head(rows.len(), run.columns.len(), body);
            run.started = true;
            return Ok((1, run.columns.is_empty()));
        }
        let column = &run.element.fields[run.columns[run.column]];
        if !run.headed {
            let scan = run.scan.get_or_insert_with(ColumnScan::new);
            let before = scan.scanned();
            scan.scan(column.id, rows, budget.max(1) * HEAD_ROWS_PER_UNIT);
            let spent = (scan.scanned() - before).div_ceil(HEAD_ROWS_PER_UNIT).max(1);
            if scan.scanned() >= rows.len() {
                run.scan.take().expect("scanning").finish(column, body);
                run.headed = true;
            }
            return Ok((spent, false));
        }
        let run_rows = budget.div_ceil(8) * 8;
        let end = (run.row + run_rows).min(rows.len());
        encode_table_column_rows(context, column, &rows[run.row..end], 1, body)?;
        let spent = (end - run.row).max(1);
        run.row = end;
        if end >= rows.len() {
            run.row = 0;
            run.headed = false;
            run.column += 1;
        }
        Ok((spent, run.column >= run.columns.len()))
    }

    /// 📏️ Frame bytes the last [`Self::step`] handled (deflate input, stored bytes written, raw bytes hashed): at most its units times [`FRAME_BYTES_PER_UNIT`] plus one deflate match, whatever the frame size.
    pub fn handled_bytes(&self) -> usize {
        self.handled_bytes
    }

    fn frames(&mut self, budget: usize) -> Result<usize, PackRefusal> {
        let size = self.options.frame_size.max(1) as usize;
        let writer = self.writer.as_mut().expect("sealed before its frames");
        let bytes = budget.saturating_mul(FRAME_BYTES_PER_UNIT);
        match std::mem::replace(&mut self.frame_state, FrameState::Idle) {
            FrameState::Idle => {
                if self.frame == 0 {
                    self.document_start = resolve(writer.position());
                }
                let from = self.frame.saturating_mul(size);
                if from >= self.body.len() {
                    self.document_end = resolve(writer.position());
                    self.phase = Phase::Finish;
                    return Ok(budget);
                }
                let to = from.saturating_add(size).min(self.body.len());
                if self.options.codec.0 != 1 {
                    resolve(writer.write_segment(semio_framework_replication_codec::KIND_DOCUMENT, &self.body[from..to]))?;
                    self.frame += 1;
                    return Ok(budget);
                }
                self.frame_state = FrameState::Deflating { stepper: DeflateStepper::new(), from, to };
                Ok(1)
            }
            FrameState::Deflating { mut stepper, from, to } => {
                let raw = &self.body[from..to];
                let before = stepper.position();
                let done = stepper.step(raw, bytes);
                let consumed = stepper.position() - before;
                self.handled_bytes += consumed;
                if done {
                    let stored = stepper.finish(raw);
                    resolve(writer.begin_stored_segment(semio_framework_replication_codec::KIND_DOCUMENT, stored.len(), raw.len()))?;
                    self.frame_state = FrameState::Hashing { stored, from, to, hashed: 0 };
                } else {
                    self.frame_state = FrameState::Deflating { stepper, from, to };
                }
                Ok(consumed.div_ceil(FRAME_BYTES_PER_UNIT).max(1))
            }
            FrameState::Hashing { stored, from, to, hashed } => {
                let end = hashed.saturating_add(bytes).min(to - from);
                writer.update_document_hash(&self.body[from + hashed..from + end]);
                self.handled_bytes += end - hashed;
                self.frame_state = if end >= to - from { FrameState::Emitting { stored, emitted: 0 } } else { FrameState::Hashing { stored, from, to, hashed: end } };
                Ok((end - hashed).div_ceil(FRAME_BYTES_PER_UNIT).max(1))
            }
            FrameState::Emitting { stored, emitted } => {
                let end = emitted.saturating_add(bytes).min(stored.len());
                resolve(writer.write_stored_fragment(&stored[emitted..end]))?;
                self.handled_bytes += end - emitted;
                if end >= stored.len() {
                    resolve(writer.finish_stored_segment())?;
                    self.frame += 1;
                } else {
                    self.frame_state = FrameState::Emitting { stored, emitted: end };
                }
                Ok((end - emitted).div_ceil(FRAME_BYTES_PER_UNIT).max(1))
            }
        }
    }

    fn finish(&mut self) -> Result<Vec<u8>, PackRefusal> {
        let writer = self.writer.take().expect("sealed before its finish");
        let manifest = semio_framework_pack_format::Manifest {
            schema_name: String::new(),
            schema_hash: schema_hash(&self.spec),
            doc_span: ByteRange { offset: self.document_start, len: self.document_end - self.document_start },
            doc_frame_count: self.frame as u64,
            symbols_span: ByteRange { offset: 0, len: 0 },
            chunk_table_span: ByteRange { offset: 0, len: 0 },
            field_index_span: ByteRange { offset: 0, len: 0 },
            uncompressed_body_len: self.body.len() as u64,
            field_count: self.field_count,
            chunk_count: 0,
            symbol_count: self.symbol_count,
        };
        let bytes = resolve(writer.finish(&manifest))?;
        self.phase = Phase::Done;
        Ok(bytes)
    }
}

