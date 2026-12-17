//! ⏳️ The canonical document encoder in bounded steps: one owned record is walked field by field and table row run by row run, so no step encodes the whole document and the finished bytes equal `encode_document` exactly.

use semio_framework_dsl_record::{FieldValue, RecordSpec, RecordValue};
use semio_framework_pack_error::PackRefusal;
use semio_framework_pack_record_schema::{schema_hash, table_spec_of};
use semio_framework_replication_codec::write_varint_u64;
use std::collections::{HashMap, HashSet};
use super::canonical_forms::{check_depth, sealed_symbols, walk_table_rows_for_symbols, walk_value_for_symbols, EncCtx};
use super::record_encode::{encoded_field_ids, encode_value};
use super::table_soa::{encode_table_column_head, encode_table_column_rows, encode_table_head, table_columns};
use super::EncodeOptions;
use semio_framework_replication_codec::DeflateStepper;

/// 🧮️ Frame bytes one work unit of a step covers: a deflate input byte, a stored byte written or a raw byte hashed.
pub const FRAME_BYTES_PER_UNIT: usize = 32;

/// 🧭️ Where the document frame being written stands: compressed in bounded input runs, hashed into the footer digest, then framed to the sink in bounded runs.
enum FrameState {
    Idle,
    Deflating { stepper: DeflateStepper, from: usize, to: usize },
    Hashing { stored: Vec<u8>, from: usize, to: usize, hashed: usize },
    Emitting { stored: Vec<u8>, emitted: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Symbols,
    Seal,
    Body,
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
    counts: HashMap<String, u64>,
    forced: HashSet<String>,
    symbol_index: HashMap<String, u64>,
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
            counts: HashMap::new(),
            forced: HashSet::new(),
            symbol_index: HashMap::new(),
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

    /// 🧮️ Advances by about `units` rows or fields, always at least one action, and keeps going while `more` allows. Seal, frame and finish actions are indivisible and end the step.
    pub fn step(&mut self, units: usize, more: &mut dyn FnMut() -> bool) -> Result<ResumableDocumentStep, PackRefusal> {
        let mut budget = units.max(1);
        self.handled_bytes = 0;
        loop {
            let spent = match self.phase {
                Phase::Symbols => self.symbols(budget),
                Phase::Seal => self.seal(budget)?,
                Phase::Body => self.body(budget)?,
                Phase::Frames => self.frames(budget)?,
                Phase::Finish => return self.finish().map(ResumableDocumentStep::Complete),
                Phase::Done => return Ok(ResumableDocumentStep::Pending),
            };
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
        Some(TableRun { element, columns, column: 0, row: 0, started: false, headed: false })
    }

    fn symbols(&mut self, budget: usize) -> usize {
        let Some(&id) = self.ids.get(self.field) else {
            self.phase = Phase::Seal;
            return budget;
        };
        if self.table.is_none() {
            self.table = self.table_run(id);
        }
        let value = self.record.fields.get(&id).expect("id came from this record's own keys");
        match (&mut self.table, value) {
            (Some(run), FieldValue::List(rows)) => {
                let end = (run.row + budget).min(rows.len());
                walk_table_rows_for_symbols(&mut self.counts, &mut self.forced, &run.element, &rows[run.row..end]);
                let spent = (end - run.row).max(1);
                run.row = end;
                if end >= rows.len() {
                    self.table = None;
                    self.field += 1;
                }
                spent
            }
            _ => {
                let shape = self.spec.fields.iter().find(|field| field.id == id).map(|field| &field.shape);
                walk_value_for_symbols(&mut self.counts, &mut self.forced, shape, value);
                self.field += 1;
                1
            }
        }
    }

    fn seal(&mut self, budget: usize) -> Result<usize, PackRefusal> {
        let symbols = sealed_symbols(&self.counts, std::mem::take(&mut self.forced));
        self.counts = HashMap::new();
        self.symbol_index = symbols.iter().enumerate().map(|(index, symbol)| (symbol.clone(), index as u64)).collect();
        let chunked = semio_framework_pack_record_encode::record_required_chunked(&self.record, &self.options)?;
        let write_options = semio_framework_pack_format::WriteOptions { required_flags: if chunked { semio_framework_pack_format::REQUIRED_CHUNKED } else { 0 }, optional_flags: if self.options.canonical { semio_framework_pack_format::OPTIONAL_CANONICAL } else { 0 }, codec: self.options.codec };
        let mut writer = resolve(semio_framework_pack_format::PackWriter::begin(Vec::new(), &write_options))?;
        let payload = resolve(semio_framework_pack_format::encode_symbols(&symbols));
        resolve(writer.write_segment(semio_framework_replication_codec::KIND_SYMBOLS, &payload))?;
        self.symbol_count = symbols.len() as u64;
        self.writer = Some(writer);
        self.ids = encoded_field_ids(&self.options, Some(&self.spec), &self.record);
        write_varint_u64(&mut self.body, self.ids.len() as u64);
        self.field = 0;
        self.phase = Phase::Body;
        Ok(budget)
    }

    fn body(&mut self, budget: usize) -> Result<usize, PackRefusal> {
        let Some(&id) = self.ids.get(self.field) else {
            self.phase = Phase::Frames;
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
            encode_table_column_head(column, rows, body);
            run.headed = true;
            return Ok((1, false));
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
            doc_span: semio_framework_replication_codec::ByteRange { offset: self.document_start, len: self.document_end - self.document_start },
            doc_frame_count: self.frame as u64,
            symbols_span: semio_framework_replication_codec::ByteRange { offset: 0, len: 0 },
            chunk_table_span: semio_framework_replication_codec::ByteRange { offset: 0, len: 0 },
            field_index_span: semio_framework_replication_codec::ByteRange { offset: 0, len: 0 },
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

