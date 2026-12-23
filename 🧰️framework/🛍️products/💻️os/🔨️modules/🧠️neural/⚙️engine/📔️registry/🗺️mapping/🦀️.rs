//! 🗺️ Lists over single inputs: one operator run per item, in one call or step by step under physical grants.

use super::{OperatorPlanCursor, OperatorPlanStep, OperatorRecord, Registry, RegistryLeaseRetirement, SharedRegistry};
use super::output::OperatorFinishCursor;
use semio_framework_job::StepContext;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::retained_clone::admit_retained_clone_close;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind};
use semio_framework_value_ordered::ordered::{SharedOwner, UpdateCursor};
use semio_os_kernel_neural_engine_model::{Atom, ColdDictionaryBuilder, ColdOwner, Dictionary, EvalError, OperatorInfo, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, SCHEMA_KEY, Value, broadcast_item, broadcast_rows};

/// 🔢️ The most operator runs one node may map.
pub const MAXIMUM_MAPPED_ITEMS: usize = 65_536;
/// 🪜️ The most levels of nested lists one node maps.
pub const MAXIMUM_MAPPED_DEPTH: usize = 8;

const LIST: &str = "list";
const TOO_MANY: &str = "a node maps at most 65536 items";
const TOO_DEEP: &str = "lists are mapped at most 8 levels deep";

fn list_of(value: &Value) -> Option<&Dictionary> {
    value.as_dictionary().filter(|dictionary| dictionary.schema() == Some(LIST))
}

/// 🎯️ One bit per input of this node that receives a list and runs item by item.
pub(super) fn mapped_channels(record: &OperatorRecord, input: &Dictionary) -> u128 {
    let slot = record.info.variadic_input.as_ref().map(|spec| spec.slot_key.as_str());
    let mut mask = 0u128;
    for (index, channel) in record.info.inputs.iter().take(u128::BITS as usize).enumerate() {
        if channel.maps_lists() && slot != Some(channel.name.as_str()) && input.get(&channel.name).and_then(list_of).is_some() {
            mask |= 1 << index;
        }
    }
    if mask != 0 && record.implementations.iter().any(|implementation| implementation.operator.receives_lists_whole()) {
        return 0;
    }
    mask
}

fn mapped_from(mask: u128, from: usize) -> Option<usize> {
    (from..u128::BITS as usize).find(|index| mask & (1 << index) != 0)
}

fn item_count(list: &Dictionary) -> usize {
    list.len().saturating_sub(1)
}

fn too_many() -> EvalError {
    EvalError::InvalidInput(TOO_MANY.into())
}

fn row_count(info: &OperatorInfo, input: &Dictionary, mask: u128) -> Result<usize, EvalError> {
    let rows = broadcast_rows(info.inputs.iter().enumerate().take(u128::BITS as usize).filter(|(index, _)| mask & (1 << index) != 0).map(|(_, channel)| input.get(&channel.name).and_then(list_of).map_or(0, item_count)));
    if rows > MAXIMUM_MAPPED_ITEMS { Err(too_many()) } else { Ok(rows) }
}

fn missing_item(channel: &str, index: usize) -> EvalError {
    EvalError::InvalidInput(format!("the list on {channel} has no item {index}"))
}

fn at_item(row: usize, error: EvalError) -> EvalError {
    let detail = match error {
        EvalError::InvalidInput(message) if message == TOO_MANY => return EvalError::InvalidInput(message),
        EvalError::InvalidInput(message) => message,
        EvalError::Retained(error) if error.kind != ValueRefusalKind::InvalidValue => return EvalError::Retained(error),
        error @ EvalError::PendingExtension { .. } => return error,
        error => error.to_string(),
    };
    EvalError::InvalidInput(format!("item {row}: {detail}"))
}

fn declared_outputs(info: &OperatorInfo) -> impl Iterator<Item = &str> {
    info.outputs.iter().map(|channel| channel.name.as_str()).filter(|name| *name != "*")
}

//#region 🧊️OneCall
impl Registry {
    /// 🧊️ Runs a mapped node in one call.
    pub(super) fn dispatch_mapped(operator_id: &str, record: &OperatorRecord, input: &Dictionary, mask: u128, depth: usize, runs: &mut usize) -> Result<Dictionary, EvalError> {
        let rows = row_count(&record.info, input, mask)?;
        let mut columns: Vec<(String, ColdDictionaryBuilder, usize)> = declared_outputs(&record.info).map(|name| (name.to_string(), ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema(LIST)), 0)).collect();
        for row in 0..rows {
            let output = Self::dispatch_row(operator_id, record, input, mask, row, depth, runs).map_err(|error| at_item(row, error))?;
            for (name, value) in output.iter().filter(|(name, _)| name.as_str() != SCHEMA_KEY) {
                let index = columns.iter().position(|(column, _, _)| column == name).unwrap_or_else(|| {
                    columns.push((name.clone(), ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema(LIST)), 0));
                    columns.len() - 1
                });
                let (_, list, filled) = &mut columns[index];
                while *filled < row {
                    list.insert(filled.to_string(), Value::null());
                    *filled += 1;
                }
                list.insert(row.to_string(), value.clone());
                *filled += 1;
            }
        }
        let mut result = ColdDictionaryBuilder::new();
        for (name, mut list, mut filled) in columns {
            while filled < rows {
                list.insert(filled.to_string(), Value::null());
                filled += 1;
            }
            result.insert(name, Value::Dictionary(list.finish()));
        }
        Ok(result.finish())
    }

    fn dispatch_row(operator_id: &str, record: &OperatorRecord, input: &Dictionary, mask: u128, row: usize, depth: usize, runs: &mut usize) -> Result<ColdOwner<Dictionary>, EvalError> {
        let mut item = ColdDictionaryBuilder::from_dictionary(input.clone());
        let mut from = 0;
        while let Some(channel) = mapped_from(mask, from) {
            let name = &record.info.inputs[channel].name;
            let list = input.get(name).and_then(list_of).ok_or_else(|| missing_item(name, row))?;
            let index = broadcast_item(item_count(list), row);
            item.insert(name.clone(), list.get(&index.to_string()).ok_or_else(|| missing_item(name, index))?.clone());
            from = channel + 1;
        }
        let item = ColdOwner::new(item.finish());
        match mapped_channels(record, &item) {
            0 if *runs == MAXIMUM_MAPPED_ITEMS => Err(too_many()),
            0 => {
                *runs += 1;
                Self::dispatch_item(operator_id, record, &item).map(ColdOwner::new)
            }
            _ if depth == MAXIMUM_MAPPED_DEPTH => Err(EvalError::InvalidInput(TOO_DEEP.into())),
            child => Self::dispatch_mapped(operator_id, record, &item, child, depth + 1, runs).map(ColdOwner::new),
        }
    }
}
//#endregion 🧊️OneCall

//#region ⏱️StepWise
#[derive(semio_framework_value::RetireOwned)]
enum Trash {
    Dictionary(Dictionary),
    Value(Value),
    Update(UpdateCursor<Value>),
    Key(SharedOwner<String>),
    Shared(SharedOwner<Value>),
    Text(String),
}

#[derive(Clone, Copy)]
enum Target {
    Item,
    Column(usize),
    Result,
}

/// ✍️ One entry being set into an immutable dictionary across paid turns.
struct Write {
    into: Target,
    name: Option<String>,
    key: Option<SharedOwner<String>>,
    owned: Option<Value>,
    value: Option<SharedOwner<Value>>,
    update: Option<UpdateCursor<Value>>,
}

impl Write {
    fn owned(into: Target, name: String, value: Value) -> Self {
        Self { into, name: Some(name), key: None, owned: Some(value), value: None, update: None }
    }
    fn shared(into: Target, key: SharedOwner<String>, value: SharedOwner<Value>) -> Self {
        Self { into, name: None, key: Some(key), owned: None, value: Some(value), update: None }
    }
}

struct Column {
    name: Option<String>,
    list: Dictionary,
}

struct Frame {
    input: Dictionary,
    mask: u128,
    rows: usize,
    row: usize,
    columns: Vec<Column>,
}

#[derive(Clone, Copy)]
enum Stage {
    Start,
    Open(usize),
    Row,
    Bind(usize),
    Check,
    Plan,
    Run,
    Evaluate,
    CloseRun,
    Finish,
    Collect(usize),
    Cell(usize, usize),
    Seal(usize),
}

struct MappedJob {
    registry: Option<SharedRegistry>,
    lease: Option<RegistryLeaseRetirement>,
    slot: usize,
    stage: Stage,
    root: Option<Dictionary>,
    frames: [Option<Frame>; MAXIMUM_MAPPED_DEPTH],
    depth: usize,
    item: Option<Dictionary>,
    run: Option<Box<dyn OperatorJob>>,
    plan: OperatorPlanCursor,
    finish: OperatorFinishCursor,
    output: Option<Dictionary>,
    result: Option<Dictionary>,
    write: Option<Write>,
    bin: [Option<Trash>; 4],
    retiring: Option<ControlledRetirement<Trash>>,
    leaf: bool,
    runs: usize,
    done_runs: usize,
    total: usize,
    receipt: RetainedCloneProgress,
    cancelled: bool,
    done: bool,
}

/// 📏️ Bytes a mapped run occupies.
pub(super) fn job_bytes() -> usize {
    size_of::<MappedJob>()
}

/// 📥️ A step-wise mapped run over the operator at `slot`, holding its own reader of the registry.
pub(super) fn job(registry: SharedRegistry, slot: usize, input: Dictionary) -> Box<dyn OperatorJob> {
    Box::new(MappedJob { registry: Some(registry), lease: None, slot, stage: Stage::Start, root: Some(input), frames: Default::default(), depth: 0, item: None, run: None, plan: OperatorPlanCursor::new(), finish: OperatorFinishCursor::new(), output: None, result: None, write: None, bin: Default::default(), retiring: None, leaf: false, runs: 0, done_runs: 0, total: 0, receipt: Default::default(), cancelled: false, done: false })
}

fn open_registry(registry: &Option<SharedRegistry>) -> Result<&SharedRegistry, ValueError> {
    registry.as_ref().ok_or_else(|| ValueError::invariant("mapped run lost its registry reader"))
}

fn selected(registry: &Registry, slot: usize) -> Result<(&str, &OperatorRecord), ValueError> {
    registry.operators.slot_entry(slot).map(|(key, record)| (key.as_str(), record)).ok_or_else(|| ValueError::invariant("mapped run lost its operator"))
}

fn rank_of(dictionary: &Dictionary, key: &str) -> Option<usize> {
    let (mut low, mut high) = (0, dictionary.len());
    while low < high {
        let middle = low + (high - low) / 2;
        match dictionary.entry_at_rank(middle)?.0.as_str().cmp(key) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => return Some(middle),
        }
    }
    None
}

fn performed(cx: &mut StepContext<'_>, grant: RetainedCloneGrant, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>) -> Result<RetainedCloneProgress, ValueError> {
    let Some((result, work)) = cx.with_original_effect(grant, |_, effect| run(effect))? else { return Ok(Default::default()) };
    cx.consume_work(work);
    result
}

fn settled(poll: OriginalRetirementPoll) -> Result<RetainedCloneStep, ValueError> {
    match poll {
        RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())),
        RetainedWorkPoll::Complete(turn) => turn.result.map_err(|failure| failure.into_value_error()),
    }
}

fn column_birth(name: &str) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: name.len() + SCHEMA_KEY.len() + LIST.len(), ..Default::default() }
}

fn open_column(columns: &mut Vec<Column>, name: &str) -> (Write, usize) {
    let before = columns.capacity();
    columns.push(Column { name: Some(name.to_string()), list: Dictionary::new() });
    let grown = (columns.capacity() - before) * size_of::<Column>();
    (Write::owned(Target::Column(columns.len() - 1), SCHEMA_KEY.to_string(), Value::Atom(Atom::String(LIST.into()))), grown)
}

impl MappedJob {
    fn record(&self) -> Result<&OperatorRecord, ValueError> {
        Ok(selected(open_registry(&self.registry)?, self.slot)?.1)
    }

    fn frame(&self) -> Result<&Frame, ValueError> {
        self.depth.checked_sub(1).and_then(|top| self.frames[top].as_ref()).ok_or_else(|| ValueError::invariant("mapped run frame is absent"))
    }

    fn frame_mut(&mut self) -> Result<&mut Frame, ValueError> {
        self.depth.checked_sub(1).and_then(|top| self.frames[top].as_mut()).ok_or_else(|| ValueError::invariant("mapped run frame is absent"))
    }

    fn discard(&mut self, trash: Trash) {
        if let Some(free) = self.bin.iter_mut().find(|slot| slot.is_none()) {
            *free = Some(trash);
        }
    }

    fn located(&self, mut error: EvalError) -> EvalError {
        for frame in self.frames[..self.depth].iter().rev().flatten() {
            error = at_item(frame.row, error);
        }
        error
    }

    fn target(&mut self, into: Target) -> Result<&mut Dictionary, ValueError> {
        match into {
            Target::Item => self.item.as_mut(),
            Target::Result => self.result.as_mut(),
            Target::Column(column) => return self.frame_mut()?.columns.get_mut(column).map(|column| &mut column.list).ok_or_else(|| ValueError::invariant("mapped run column is absent")),
        }
        .ok_or_else(|| ValueError::invariant("mapped run target is absent"))
    }

    fn write_demand(write: &Write) -> Result<RetirementDemand, ValueError> {
        if write.name.is_some() {
            return SharedOwner::<String>::source_admission_demand();
        }
        if write.owned.is_some() {
            return SharedOwner::<Value>::source_admission_demand();
        }
        Ok(match write.update.as_ref() {
            Some(update) if !update.is_complete() => RetirementDemand { copy_bytes: update.next_copy_byte_demand(), capacity_bytes: update.next_capacity_byte_demand()?, depth: update.next_depth_demand(), ..Default::default() },
            _ => RetirementDemand { depth: 1, ..Default::default() },
        })
    }

    fn write_step(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<(), ValueError> {
        let mut write = self.write.take().ok_or_else(|| ValueError::invariant("mapped run write is absent"))?;
        let result = (|| {
            if write.name.is_some() {
                self.receipt = performed(cx, grant, |effect| Ok(SharedOwner::admit_from(&mut write.name, &mut write.key, effect).result?.progress()))?;
            } else if write.owned.is_some() {
                self.receipt = performed(cx, grant, |effect| Ok(SharedOwner::admit_from(&mut write.owned, &mut write.value, effect).result?.progress()))?;
            } else if write.update.is_none() {
                let (Some(key), Some(value)) = (write.key.take(), write.value.take()) else { return Err(ValueError::invariant("mapped run entry is absent")) };
                write.update = Some(self.target(write.into)?.pairs.begin_set_shared(key, value));
                self.receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
            } else if let Some(update) = write.update.as_mut().filter(|update| !update.is_complete()) {
                let turn = update.advance(grant, cx.fuel_remaining());
                cx.consume_work(turn.work);
                self.receipt = admit_retained_clone_close(grant, turn.result?, update.is_complete(), "mapped run entry")?.progress();
            } else {
                let mut update = write.update.take().ok_or_else(|| ValueError::invariant("mapped run entry is absent"))?;
                let next = update.take_result().ok_or_else(|| ValueError::invariant("mapped run entry produced no dictionary"))?;
                let previous = std::mem::replace(&mut self.target(write.into)?.pairs, next);
                self.discard(Trash::Dictionary(Dictionary { pairs: previous }));
                self.discard(Trash::Update(update));
                self.receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
                return Ok(true);
            }
            Ok(false)
        })();
        if !matches!(result, Ok(true)) {
            self.write = Some(write);
        }
        result.map(|_| ())
    }

    fn retire_demand(&self, copy: usize) -> Result<Option<RetirementDemand>, ValueError> {
        if let Some(owner) = self.retiring.as_ref() {
            return Ok(Some(RetirementDemand { copy_bytes: owner.next_copy_byte_demand()?, capacity_bytes: owner.next_capacity_byte_demand(copy)?, release_bytes: owner.next_release_byte_demand()?, depth: owner.next_depth_demand()? }));
        }
        Ok(self.bin.iter().any(Option::is_some).then(|| RetirementDemand { depth: 1, ..Default::default() }))
    }

    /// ♻️ Retires one discarded owner, or takes the next one into retirement.
    fn retire(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let grant = effect.grant();
        if let Some(owner) = self.retiring.as_mut() {
            let step = settled(owner.step(grant.maximum_copy_bytes, effect))?;
            let progress = admit_retained_clone_close(grant, step, owner.terminal_is_empty(), "mapped run value")?.progress();
            if owner.terminal_is_empty() {
                self.retiring = None;
            }
            return Ok(progress);
        }
        self.retiring = self.bin.iter_mut().find_map(Option::take).map(ControlledRetirement::retain);
        Ok(RetainedCloneProgress { copied_items: 1, ..Default::default() })
    }

    fn demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(demand) = self.retire_demand(copy)? {
            return Ok(demand);
        }
        if let Some(write) = self.write.as_ref() {
            return Self::write_demand(write);
        }
        let event = RetirementDemand { depth: 1, ..Default::default() };
        Ok(match self.stage {
            Stage::Start => RetirementDemand { capacity_bytes: declared_outputs(&self.record()?.info).count() * size_of::<Column>(), ..event },
            Stage::Open(next) => RetirementDemand { capacity_bytes: declared_outputs(&self.record()?.info).nth(next).map_or(0, |name| column_birth(name).retained_capacity_bytes), ..event },
            Stage::Plan => {
                let registry = open_registry(&self.registry)?;
                registry.next_dispatch_job_demands(selected(registry, self.slot)?.0, &self.item, &self.plan, copy)?
            }
            Stage::Finish => {
                let registry = open_registry(&self.registry)?;
                registry.next_finish_job_demands(selected(registry, self.slot)?.0, &self.output, &self.finish, copy)?
            }
            Stage::Run => {
                let run = self.run.as_ref().ok_or_else(|| ValueError::invariant("mapped run lost its item job"))?;
                RetirementDemand { copy_bytes: run.next_step_copy_byte_demand()?, capacity_bytes: run.next_step_capacity_byte_demand(copy)?, release_bytes: run.next_step_release_byte_demand()?, depth: run.next_step_depth_demand()? }
            }
            Stage::CloseRun => Self::run_close_demand(self.run.as_deref().ok_or_else(|| ValueError::invariant("mapped run lost its item job"))?, copy)?,
            Stage::Collect(rank) => {
                let entry = self.output.as_ref().and_then(|output| output.entry_at_rank(rank));
                let new = entry.map(|(name, _)| name.as_str()).filter(|name| *name != SCHEMA_KEY && !self.frame().is_ok_and(|frame| frame.columns.iter().any(|column| column.name.as_deref() == Some(*name))));
                RetirementDemand { capacity_bytes: new.map_or(0, |name| column_birth(name).retained_capacity_bytes), ..event }
            }
            Stage::Cell(column, _) => {
                let frame = self.frame()?;
                RetirementDemand { capacity_bytes: if item_count(&frame.columns[column].list) < frame.row { size_of::<usize>() * 3 } else { 0 }, ..event }
            }
            Stage::Seal(next) => {
                let frame = self.frame()?;
                if next < frame.columns.len() { event } else { RetirementDemand { release_bytes: frame.columns.capacity() * size_of::<Column>(), ..event } }
            }
            _ => event,
        })
    }

    fn run_close_demand(run: &dyn OperatorJob, copy: usize) -> Result<RetirementDemand, ValueError> {
        if run.terminal_is_empty() {
            return Ok(RetirementDemand { release_bytes: size_of_val(run), depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { copy_bytes: run.next_close_copy_byte_demand()?, capacity_bytes: run.next_close_capacity_byte_demand(copy)?, release_bytes: run.next_close_release_byte_demand()?, depth: run.next_close_depth_demand()? })
    }

    fn close_run(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let grant = effect.grant();
        let run = self.run.as_mut().ok_or_else(|| ValueError::invariant("mapped run lost its item job"))?;
        if run.terminal_is_empty() {
            let bytes = size_of_val(run.as_ref());
            if grant.maximum_release_bytes < bytes || !effect.performed(1)? {
                return Ok(Default::default());
            }
            drop(self.run.take());
            return Ok(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() });
        }
        Ok(settled(run.close_step(effect))?.progress())
    }

    fn open_frame(&mut self, input: Dictionary, mask: u128, rows: usize) -> Result<(), ValueError> {
        let count = declared_outputs(&self.record()?.info).count();
        let columns = Vec::with_capacity(count);
        self.receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: columns.capacity() * size_of::<Column>(), ..Default::default() };
        self.frames[self.depth] = Some(Frame { input, mask, rows, row: 0, columns });
        self.depth += 1;
        self.stage = Stage::Open(0);
        Ok(())
    }

    /// 🔗️ Sets one mapped input of the current item to its list entry without copying either.
    fn bind(&mut self, channel: usize) -> Result<(), EvalError> {
        let name = &self.record()?.info.inputs[channel].name;
        let frame = self.frame()?;
        let key_rank = rank_of(&frame.input, name).ok_or_else(|| missing_item(name, frame.row))?;
        let list = frame.input.entry_at_rank(key_rank).and_then(|(_, value)| list_of(value)).ok_or_else(|| missing_item(name, frame.row))?;
        let index = broadcast_item(item_count(list), frame.row);
        let value = rank_of(list, &index.to_string()).and_then(|rank| list.value_shared_at_rank(rank)).ok_or_else(|| missing_item(name, index))?;
        let (key, _) = frame.input.pairs().entry_shared_at_rank(key_rank).ok_or_else(|| missing_item(name, index))?;
        self.write = Some(Write::shared(Target::Item, key, value));
        Ok(())
    }

    fn advance(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<Option<Dictionary>, EvalError> {
        let event = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        if self.retiring.is_some() || self.bin.iter().any(Option::is_some) {
            self.receipt = performed(cx, grant, |effect| self.retire(effect))?;
            return Ok(None);
        }
        if self.write.is_some() {
            self.write_step(cx, grant)?;
            return Ok(None);
        }
        self.receipt = event;
        match self.stage {
            Stage::Start => {
                let input = self.root.as_ref().ok_or_else(|| ValueError::invariant("mapped run input is absent"))?;
                let record = self.record()?;
                let mask = mapped_channels(record, input);
                let rows = row_count(&record.info, input, mask)?;
                let input = self.root.take().ok_or_else(|| ValueError::invariant("mapped run input is absent"))?;
                self.total = rows;
                self.open_frame(input, mask, rows)?;
            }
            Stage::Open(next) => {
                let registry = open_registry(&self.registry)?;
                match declared_outputs(&selected(registry, self.slot)?.1.info).nth(next) {
                    Some(name) => {
                        let frame = self.depth.checked_sub(1).and_then(|top| self.frames[top].as_mut()).ok_or_else(|| ValueError::invariant("mapped run frame is absent"))?;
                        let (write, grown) = open_column(&mut frame.columns, name);
                        self.receipt = column_birth(name);
                        self.receipt.retained_capacity_bytes += grown;
                        self.write = Some(write);
                        self.stage = Stage::Open(next + 1);
                    }
                    None => self.stage = Stage::Row,
                }
            }
            Stage::Row => {
                let frame = self.frame()?;
                if frame.row < frame.rows {
                    self.item = Some(frame.input.clone());
                    self.stage = Stage::Bind(0);
                } else {
                    self.result = Some(Dictionary::new());
                    self.stage = Stage::Seal(0);
                }
            }
            Stage::Bind(from) => match mapped_from(self.frame()?.mask, from) {
                Some(channel) => {
                    self.bind(channel)?;
                    self.stage = Stage::Bind(channel + 1);
                }
                None => self.stage = Stage::Check,
            },
            Stage::Check => {
                let record = self.record()?;
                let item = self.item.as_ref().ok_or_else(|| ValueError::invariant("mapped run item is absent"))?;
                let child = mapped_channels(record, item);
                if child == 0 {
                    if self.runs == MAXIMUM_MAPPED_ITEMS {
                        return Err(too_many());
                    }
                    self.runs += 1;
                    self.plan = OperatorPlanCursor { record: Some(self.slot), phase: 1, ..Default::default() };
                    self.finish = OperatorFinishCursor::at(self.slot);
                    self.stage = Stage::Plan;
                } else if self.depth == MAXIMUM_MAPPED_DEPTH {
                    return Err(EvalError::InvalidInput(TOO_DEEP.into()));
                } else {
                    let rows = row_count(&record.info, item, child)?;
                    let item = self.item.take().ok_or_else(|| ValueError::invariant("mapped run item is absent"))?;
                    self.total = self.total.saturating_sub(1).saturating_add(rows);
                    self.open_frame(item, child, rows)?;
                }
            }
            Stage::Plan => {
                let registry = open_registry(&self.registry)?;
                let result = Registry::dispatch_job(registry, selected(registry, self.slot)?.0, &mut self.item, &mut self.plan, grant);
                self.receipt = self.plan.step_progress();
                match result? {
                    OperatorPlanStep::Working => {}
                    OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(run)) => {
                        self.run = Some(run);
                        self.stage = Stage::Run;
                    }
                    OperatorPlanStep::Admitted(OperatorPlanAdmission::Immediate(input)) => {
                        self.item = Some(input);
                        self.stage = Stage::Evaluate;
                    }
                    OperatorPlanStep::Admitted(OperatorPlanAdmission::Pending(pending)) => {
                        self.item = Some(pending.input);
                        return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "a pending operator takes its lists whole").into());
                    }
                }
            }
            Stage::Evaluate => {
                let record = self.record()?;
                let operator = &record.implementations[self.plan.implementation].operator;
                let output = operator.evaluate(self.item.as_ref().ok_or_else(|| ValueError::invariant("mapped run item is absent"))?)?;
                self.output = Some(output);
                let item = self.item.take().ok_or_else(|| ValueError::invariant("mapped run item is absent"))?;
                self.discard(Trash::Dictionary(item));
                self.stage = Stage::Finish;
            }
            Stage::Run => return Err(ValueError::invariant("mapped item job steps in its own turn").into()),
            Stage::CloseRun => {
                self.receipt = performed(cx, grant, |effect| self.close_run(effect))?;
                if self.run.is_none() {
                    self.stage = Stage::Finish;
                }
            }
            Stage::Finish => {
                let registry = open_registry(&self.registry)?;
                let result = registry.finish_job(selected(registry, self.slot)?.0, &mut self.output, &mut self.finish, grant);
                self.receipt = self.finish.step_progress();
                if let Some(output) = result? {
                    self.output = Some(output);
                    self.leaf = true;
                    self.stage = Stage::Collect(0);
                }
            }
            Stage::Collect(rank) => {
                let output = self.output.as_ref().ok_or_else(|| ValueError::invariant("mapped item output is absent"))?;
                match output.entry_at_rank(rank) {
                    Some((name, _)) if name == SCHEMA_KEY => self.stage = Stage::Collect(rank + 1),
                    Some((name, _)) => {
                        let frame = self.depth.checked_sub(1).and_then(|top| self.frames[top].as_mut()).ok_or_else(|| ValueError::invariant("mapped run frame is absent"))?;
                        match frame.columns.iter().position(|column| column.name.as_ref() == Some(name)) {
                            Some(column) => self.stage = Stage::Cell(column, rank),
                            None => {
                                let (write, grown) = open_column(&mut frame.columns, name);
                                self.receipt = column_birth(name);
                                self.receipt.retained_capacity_bytes += grown;
                                self.write = Some(write);
                            }
                        }
                    }
                    None => {
                        let output = self.output.take().ok_or_else(|| ValueError::invariant("mapped item output is absent"))?;
                        self.discard(Trash::Dictionary(output));
                        if self.leaf {
                            self.done_runs += 1;
                        }
                        self.frame_mut()?.row += 1;
                        self.stage = Stage::Row;
                    }
                }
            }
            Stage::Cell(column, rank) => {
                let frame = self.frame()?;
                let filled = item_count(&frame.columns[column].list);
                if filled < frame.row {
                    let name = filled.to_string();
                    self.receipt.retained_capacity_bytes = name.len();
                    self.write = Some(Write::owned(Target::Column(column), name, Value::null()));
                } else {
                    let name = frame.row.to_string();
                    let value = self.output.as_ref().and_then(|output| output.value_shared_at_rank(rank)).ok_or_else(|| ValueError::invariant("mapped item output entry is absent"))?;
                    self.write = Some(Write { into: Target::Column(column), name: Some(name), key: None, owned: None, value: Some(value), update: None });
                    self.stage = Stage::Collect(rank + 1);
                }
            }
            Stage::Seal(next) => {
                let frame = self.frame_mut()?;
                let rows = frame.rows;
                if let Some(column) = frame.columns.get_mut(next) {
                    let filled = item_count(&column.list);
                    if filled < rows {
                        self.write = Some(Write::owned(Target::Column(next), filled.to_string(), Value::null()));
                    } else {
                        let name = column.name.take().ok_or_else(|| ValueError::invariant("mapped run column name is absent"))?;
                        let list = std::mem::take(&mut column.list);
                        self.write = Some(Write::owned(Target::Result, name, Value::Dictionary(list)));
                        self.stage = Stage::Seal(next + 1);
                    }
                } else {
                    let frame = self.frames[self.depth - 1].take().ok_or_else(|| ValueError::invariant("mapped run frame is absent"))?;
                    self.receipt.released_bytes = frame.columns.capacity() * size_of::<Column>();
                    self.depth -= 1;
                    self.discard(Trash::Dictionary(frame.input));
                    let result = self.result.take().ok_or_else(|| ValueError::invariant("mapped run result is absent"))?;
                    if self.depth == 0 {
                        return Ok(Some(result));
                    }
                    self.output = Some(result);
                    self.leaf = false;
                    self.stage = Stage::Collect(0);
                }
            }
        }
        cx.consume_fuel(1);
        Ok(None)
    }

    fn run_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        let run = self.run.as_mut().ok_or_else(|| ValueError::invariant("mapped run lost its item job"))?;
        match run.step(cx) {
            Ok((step, receipt)) => {
                self.receipt = receipt;
                match step {
                    OperatorJobStep::Working(_) => {}
                    OperatorJobStep::Done(output) => {
                        self.output = Some(output);
                        self.stage = Stage::CloseRun;
                    }
                    OperatorJobStep::Cancelled(_) => self.cancel(),
                }
                Ok(())
            }
            Err(OperatorWorkFailure::Evaluation { primary, retained, receipt_refusal }) => {
                self.receipt = retained;
                Err(OperatorWorkFailure::Evaluation { primary: self.located(primary), retained, receipt_refusal })
            }
            Err(failure) => {
                self.receipt = failure.retained_progress();
                Err(failure)
            }
        }
    }

    /// 🧺️ Hands the next owned value of an unfinished run to retirement.
    fn surrender(&mut self) -> Result<usize, ValueError> {
        if let Some(write) = self.write.as_mut() {
            let trash = if let Some(update) = write.update.take() {
                Some(Trash::Update(update))
            } else if let Some(value) = write.value.take() {
                Some(Trash::Shared(value))
            } else if let Some(value) = write.owned.take() {
                Some(Trash::Value(value))
            } else if let Some(key) = write.key.take() {
                Some(Trash::Key(key))
            } else {
                write.name.take().map(Trash::Text)
            };
            match trash {
                Some(trash) => self.discard(trash),
                None => self.write = None,
            }
            return Ok(0);
        }
        if let Some(dictionary) = self.item.take().or_else(|| self.output.take()).or_else(|| self.result.take()).or_else(|| self.root.take()) {
            self.discard(Trash::Dictionary(dictionary));
            return Ok(0);
        }
        let Some(top) = self.depth.checked_sub(1) else { return Ok(0) };
        let frame = self.frames[top].as_mut().ok_or_else(|| ValueError::invariant("mapped run frame is absent"))?;
        if let Some(column) = frame.columns.last_mut() {
            let trash = if !column.list.is_empty() { Some(Trash::Dictionary(std::mem::take(&mut column.list))) } else { column.name.take().map(Trash::Text) };
            match trash {
                Some(trash) => self.discard(trash),
                None => drop(frame.columns.pop()),
            }
            return Ok(0);
        }
        let frame = self.frames[top].take().ok_or_else(|| ValueError::invariant("mapped run frame is absent"))?;
        let bytes = frame.columns.capacity() * size_of::<Column>();
        self.depth = top;
        self.discard(Trash::Dictionary(frame.input));
        Ok(bytes)
    }

    fn holds_values(&self) -> bool {
        self.write.is_some() || self.item.is_some() || self.output.is_some() || self.result.is_some() || self.root.is_some() || self.depth != 0
    }

    fn surrender_release(&self) -> usize {
        if self.write.is_some() || self.item.is_some() || self.output.is_some() || self.result.is_some() || self.root.is_some() {
            return 0;
        }
        self.depth.checked_sub(1).and_then(|top| self.frames[top].as_ref()).filter(|frame| frame.columns.is_empty()).map_or(0, |frame| frame.columns.capacity() * size_of::<Column>())
    }

    fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(run) = self.run.as_deref() {
            return Self::run_close_demand(run, copy);
        }
        if let Some(demand) = self.retire_demand(copy)? {
            return Ok(demand);
        }
        if self.holds_values() {
            return Ok(RetirementDemand { release_bytes: self.surrender_release(), depth: 1, ..Default::default() });
        }
        if let Some(lease) = self.lease.as_ref() {
            return Ok(RetirementDemand { depth: lease.next_depth_demand()?, ..Default::default() });
        }
        Ok(RetirementDemand { depth: usize::from(self.registry.is_some()), ..Default::default() })
    }

    fn close_turn(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, RetirementPollExit> {
        let grant = effect.grant();
        let empty = RetainedCloneProgress::default();
        if self.terminal_is_empty() {
            return Ok(RetainedCloneStep::Complete(empty));
        }
        if grant.maximum_items == 0 {
            return Ok(RetainedCloneStep::Progress(empty));
        }
        let demand = self.close_demand(grant.maximum_copy_bytes)?;
        if grant.maximum_depth < demand.depth {
            return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "mapped run close exceeds admitted depth").into());
        }
        if grant.maximum_release_bytes < demand.release_bytes {
            return Ok(RetainedCloneStep::Progress(empty));
        }
        let progress = if self.run.is_some() {
            self.close_run(effect)?
        } else if self.retiring.is_some() || self.bin.iter().any(Option::is_some) {
            self.retire(effect)?
        } else if self.holds_values() {
            if !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(empty));
            }
            RetainedCloneProgress { copied_items: 1, released_bytes: self.surrender()?, ..empty }
        } else if let Some(lease) = self.lease.as_mut() {
            let step = RetirementPollExit::resume(lease.close_step(grant.maximum_copy_bytes, effect))?;
            let step = admit_retained_clone_close(grant, step, lease.terminal_is_empty(), "mapped run registry lease")?;
            if lease.terminal_is_empty() {
                self.lease = None;
            }
            step.progress()
        } else {
            if !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(empty));
            }
            self.lease = self.registry.take().map(SharedRegistry::into_retirement);
            RetainedCloneProgress { copied_items: 1, ..empty }
        };
        Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    }
}

impl OperatorJob for MappedJob {
    fn step(&mut self, cx: &mut StepContext<'_>) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        self.receipt = Default::default();
        if cx.is_cancelled() {
            self.cancel();
        }
        if self.cancelled {
            return Ok((OperatorJobStep::Cancelled(self.progress()), self.receipt));
        }
        let grant = cx.retained_grant();
        if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok((OperatorJobStep::Working(self.progress()), self.receipt));
        }
        if self.done {
            return Err(ValueError::invariant("finished mapped output was already moved").into());
        }
        if matches!(self.stage, Stage::Run) && self.retiring.is_none() && self.write.is_none() && self.bin.iter().all(Option::is_none) {
            self.run_step(cx)?;
            return Ok((OperatorJobStep::Working(self.progress()), self.receipt));
        }
        let demand = self.demand(grant.maximum_copy_bytes)?;
        if grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth {
            return Ok((OperatorJobStep::Working(self.progress()), self.receipt));
        }
        match self.advance(cx, grant) {
            Ok(output) => {
                cx.consume_retained(self.receipt)?;
                match output {
                    Some(output) => {
                        self.done = true;
                        Ok((OperatorJobStep::Done(output), self.receipt))
                    }
                    None => Ok((OperatorJobStep::Working(self.progress()), self.receipt)),
                }
            }
            Err(error) => {
                let retained = match &error {
                    EvalError::Retained(error) => error.retained_progress(),
                    _ => self.receipt,
                };
                self.receipt = retained;
                Err(OperatorWorkFailure::debit_evaluation(self.located(error), retained, cx))
            }
        }
    }

    fn normal_step_progress(&self) -> RetainedCloneProgress {
        self.receipt
    }

    fn next_step_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.demand(0)?.copy_bytes)
    }
    fn next_step_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        Ok(self.demand(copy)?.capacity_bytes)
    }
    fn next_step_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.demand(0)?.release_bytes)
    }
    fn next_step_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.demand(0)?.depth)
    }

    fn progress(&self) -> OperatorProgress {
        OperatorProgress { units_done: self.done_runs, units_total: self.total.max(self.done_runs), phase: "map-items" }
    }

    fn cancel(&mut self) {
        if !self.done {
            self.cancelled = true;
            if let Some(run) = self.run.as_mut() {
                run.cancel();
            }
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demand(0)?.copy_bytes)
    }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        Ok(self.close_demand(copy)?.capacity_bytes)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demand(0)?.release_bytes)
    }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demand(0)?.depth)
    }
    fn next_close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        match (self.run.as_deref(), self.retiring.as_ref()) {
            (Some(run), _) if !run.terminal_is_empty() => run.next_close_work_demand(body),
            (None, Some(owner)) => owner.next_computational_work(body),
            _ => Ok(u64::from(!self.terminal_is_empty())),
        }
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.cancel();
        let result = self.close_turn(effect);
        RetirementPollExit::settle(effect, result)
    }

    fn terminal_is_empty(&self) -> bool {
        self.run.is_none() && self.retiring.is_none() && self.bin.iter().all(Option::is_none) && !self.holds_values() && self.lease.is_none() && self.registry.is_none()
    }
}
//#endregion ⏱️StepWise
