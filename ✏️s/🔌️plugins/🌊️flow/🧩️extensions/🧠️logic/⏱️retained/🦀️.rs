//! ⏱️ Retained execution of the operators whose work grows with their input: deep equality and the reductions over a list.

use super::{atom_of, invalid, EMPTY};
use neural_engine::retirement::RetainedDictionaryInput;
use neural_engine::{Atom, Dictionary, EvalError, Operator, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, Value, ValueRetirement, SCHEMA_KEY};
use semio_framework_job::StepContext;
use semio_framework_value::{DslValue, Number, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError, ValueRefusalKind};

const MAX_DEPTH: usize = 256;
const MAX_EVAL_ERROR_BYTES: usize = 64;

// #region 🔖️Scan
/// 🔭️ The operators that visit their whole input.
#[derive(Clone, Copy)]
pub(super) enum Scan {
    Equal,
    NotEqual,
    All,
    Any,
    None,
    CountTrue,
    FirstTrue,
}

#[derive(Clone, Copy)]
enum Answer {
    Truth(bool),
    Count(usize),
    Index(Option<usize>),
}

#[derive(Default)]
struct Cursor {
    path: Vec<usize>,
    rank: usize,
    yes: usize,
    total: usize,
    first: Option<usize>,
}

#[derive(Clone, Copy)]
enum Shallow<'a> {
    Same,
    Different,
    Enter(&'a Dictionary, &'a Dictionary),
}

enum Node<'a> {
    Empty,
    Boolean(bool),
    Integer(i64),
    Decimal(f64),
    Text(&'a str),
    Nested(&'a Dictionary),
}

fn node(value: Option<&Value>) -> Node<'_> {
    let atom = match value {
        None => return Node::Empty,
        Some(Value::Atom(atom)) => atom,
        Some(Value::Dictionary(dictionary)) => {
            let envelope = match dictionary.schema() {
                Some("number" | "text" | "boolean") => dictionary.len() == 2,
                None => dictionary.len() == 1,
                Some(EMPTY) if dictionary.len() == 1 => return Node::Empty,
                Some(_) => false,
            };
            match dictionary.get("value").and_then(Value::as_atom).filter(|_| envelope) {
                Some(atom) => atom,
                None => return Node::Nested(dictionary),
            }
        }
    };
    match atom {
        Atom::Null => Node::Empty,
        Atom::Boolean(flag) => Node::Boolean(*flag),
        Atom::Integer(integer) => Node::Integer(*integer),
        Atom::Decimal(decimal) => Node::Decimal(*decimal),
        Atom::String(text) => Node::Text(text),
    }
}

fn shallow<'a>(left: Option<&'a Value>, right: Option<&'a Value>, tolerance: f64) -> Shallow<'a> {
    let near = |a: f64, b: f64| a == b || (a - b).abs() <= tolerance;
    let same = match (node(left), node(right)) {
        (Node::Empty, Node::Empty) => true,
        (Node::Boolean(a), Node::Boolean(b)) => a == b,
        (Node::Text(a), Node::Text(b)) => a == b,
        (Node::Integer(a), Node::Integer(b)) => a == b || u128::from(a.abs_diff(b)) as f64 <= tolerance,
        (Node::Integer(a), Node::Decimal(b)) => near(a as f64, b),
        (Node::Decimal(a), Node::Integer(b)) => near(a, b as f64),
        (Node::Decimal(a), Node::Decimal(b)) => near(a, b),
        (Node::Nested(a), Node::Nested(b)) if a.len() == b.len() => return Shallow::Enter(a, b),
        _ => false,
    };
    if same { Shallow::Same } else { Shallow::Different }
}

fn tolerance(input: &Dictionary) -> Result<f64, EvalError> {
    let tolerance = match input.get("tolerance") {
        Some(value) => atom_of(value).and_then(Atom::as_f64).ok_or_else(|| invalid("tolerance expects a number"))?,
        None => 0.0,
    };
    if tolerance >= 0.0 && tolerance.is_finite() { Ok(tolerance) } else { Err(invalid("tolerance must not be negative")) }
}

/// ⚖️ Compares one pair of entries per call, walking the left value by rank and the right one by key.
fn compare(input: &Dictionary, cursor: &mut Cursor) -> Result<Option<bool>, EvalError> {
    let tolerance = tolerance(input)?;
    let (mut left, mut right) = match shallow(input.get("a"), input.get("b"), tolerance) {
        Shallow::Same => return Ok(Some(true)),
        Shallow::Different => return Ok(Some(false)),
        Shallow::Enter(left, right) => (left, right),
    };
    if cursor.path.is_empty() {
        cursor.path.push(0);
        return Ok(None);
    }
    for &rank in &cursor.path[..cursor.path.len() - 1] {
        let Some((key, value)) = left.entry_at_rank(rank) else { return Err(invalid("a compared value changed")) };
        let Shallow::Enter(inner_left, inner_right) = shallow(Some(value), right.get(key), tolerance) else { return Err(invalid("a compared value changed")) };
        (left, right) = (inner_left, inner_right);
    }
    let depth = cursor.path.len() - 1;
    let Some((key, value)) = left.entry_at_rank(cursor.path[depth]) else {
        cursor.path.pop();
        let Some(parent) = cursor.path.last_mut() else { return Ok(Some(true)) };
        *parent += 1;
        return Ok(None);
    };
    let Some(other) = right.get(key) else { return Ok(Some(false)) };
    match shallow(Some(value), Some(other), tolerance) {
        Shallow::Same => cursor.path[depth] += 1,
        Shallow::Different => return Ok(Some(false)),
        Shallow::Enter(..) if cursor.path.len() == MAX_DEPTH => return Err(invalid("the values are nested too deeply")),
        Shallow::Enter(..) => cursor.path.push(0),
    }
    Ok(None)
}

fn items(input: &Dictionary) -> Result<&Dictionary, EvalError> {
    let value = input.get("list").filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput("list".into()))?;
    value.as_dictionary().filter(|list| list.schema() == Some("list")).ok_or_else(|| invalid("list expects a list"))
}

/// 🧮️ Tallies one list entry per call.
fn tally(input: &Dictionary, cursor: &mut Cursor) -> Result<Option<(usize, usize)>, EvalError> {
    let Some((key, value)) = items(input)?.entry_at_rank(cursor.rank) else { return Ok(Some((cursor.yes, cursor.total))) };
    cursor.rank += 1;
    if key != SCHEMA_KEY {
        let flag = atom_of(value).and_then(Atom::as_bool).ok_or_else(|| invalid("list expects booleans"))?;
        cursor.yes += usize::from(flag);
        if let Some(index) = key.parse::<usize>().ok().filter(|_| flag) {
            cursor.first = Some(cursor.first.map_or(index, |first| first.min(index)));
        }
        cursor.total += 1;
    }
    Ok(None)
}

impl Scan {
    fn advance(self, input: &Dictionary, cursor: &mut Cursor) -> Result<Option<Answer>, EvalError> {
        Ok(match self {
            Self::Equal => compare(input, cursor)?.map(Answer::Truth),
            Self::NotEqual => compare(input, cursor)?.map(|equal| Answer::Truth(!equal)),
            Self::All => tally(input, cursor)?.map(|(yes, total)| Answer::Truth(yes == total)),
            Self::Any => tally(input, cursor)?.map(|(yes, _)| Answer::Truth(yes > 0)),
            Self::None => tally(input, cursor)?.map(|(yes, _)| Answer::Truth(yes == 0)),
            Self::CountTrue => tally(input, cursor)?.map(|(yes, _)| Answer::Count(yes)),
            Self::FirstTrue => tally(input, cursor)?.map(|_| Answer::Index(cursor.first)),
        })
    }
}
// #endregion 🔖️Scan

// #region 🔖️Output
impl Answer {
    fn parts(self) -> (&'static str, &'static str, Atom) {
        match self {
            Self::Truth(flag) => ("boolean", "boolean", Atom::Boolean(flag)),
            Self::Count(count) => ("count", "number", Atom::Integer(i64::try_from(count).unwrap_or(i64::MAX))),
            Self::Index(index) => ("index", "number", Atom::Integer(index.map_or(-1, |index| i64::try_from(index).unwrap_or(i64::MAX)))),
        }
    }

    fn cold(self) -> Dictionary {
        let (channel, schema, atom) = self.parts();
        Dictionary::new().insert(channel, Value::Dictionary(Dictionary::with_schema(schema).insert("value", Value::Atom(atom))))
    }

    fn receipt(self) -> RetainedCloneProgress {
        let (channel, schema, _) = self.parts();
        let text_bytes = channel.len() + SCHEMA_KEY.len() + schema.len() + "value".len();
        RetainedCloneProgress { copied_items: 1, copied_bytes: text_bytes, retained_capacity_bytes: text_bytes + 3 * size_of::<(String, DslValue)>(), ..Default::default() }
    }

    fn typed(self) -> DslValue {
        let (channel, schema, atom) = self.parts();
        let value = match atom {
            Atom::Boolean(flag) => DslValue::Bool(flag),
            Atom::Integer(integer) => DslValue::Number(Number::Int(integer)),
            _ => DslValue::Null,
        };
        DslValue::Object(vec![(channel.to_owned(), DslValue::Object(vec![(SCHEMA_KEY.to_owned(), DslValue::String(schema.into())), ("value".to_owned(), value)]))])
    }
}
// #endregion 🔖️Output

// #region 🔖️Operator
/// 🔭️ An operator that answers through a resumable, cancellable scan.
pub(super) struct ScanOperator(Scan);

pub(super) fn scan_operator(scan: Scan) -> ScanOperator {
    ScanOperator(scan)
}

impl Operator for ScanOperator {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        let mut cursor = Cursor::default();
        loop {
            if let Some(answer) = self.0.advance(input, &mut cursor)? {
                return Ok(answer.cold());
            }
        }
    }

    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: size_of::<ScanJob>(), ..Default::default() };
        if !receipt.fits(grant) {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "logic plan allocation was not admitted").into(), input));
        }
        if grant.maximum_depth == 0 {
            return Err((ValueError::literal(ValueRefusalKind::DepthLimit, "logic plan requires admitted depth").into(), input));
        }
        let job = ScanJob { scan: self.0, input: Some(input), cursor: Cursor::default(), answer: None, writer: None, retirement: ValueRetirement::default(), receipt: RetainedCloneProgress::default(), units: 0, phase: "logic-scan", cancelled: false, done: false };
        Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
    }

    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> {
        Ok(size_of::<ScanJob>())
    }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(1)
    }
}
// #endregion 🔖️Operator

// #region 🔖️Job
struct ScanJob {
    scan: Scan,
    input: Option<Dictionary>,
    cursor: Cursor,
    answer: Option<Answer>,
    writer: Option<RetainedDictionaryInput>,
    retirement: ValueRetirement,
    receipt: RetainedCloneProgress,
    units: usize,
    phase: &'static str,
    cancelled: bool,
    done: bool,
}

impl ScanJob {
    fn advanced(&mut self, receipt: RetainedCloneProgress, cx: &mut StepContext<'_>) -> Result<(), OperatorWorkFailure> {
        self.receipt = receipt;
        cx.consume_retained(receipt)?;
        self.units = self.units.saturating_add(receipt.copied_items);
        Ok(())
    }

    fn write_step(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Dictionary>, OperatorWorkFailure> {
        let grant = cx.retained_grant();
        let writer = self.writer.as_mut().ok_or_else(|| ValueError::invariant("logic output writer is absent"))?;
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| writer.step(effect))? else {
            return Ok(None);
        };
        cx.consume_work(work);
        let step = result.map_err(|error| {
            self.receipt = error.retained_progress();
            OperatorWorkFailure::debit_evaluation(error.into(), self.receipt, cx)
        })?;
        if work == 0 && step.progress != RetainedCloneProgress::default() {
            cx.consume_fuel(1);
        }
        self.advanced(step.progress, cx)?;
        if step.dictionary.is_some() {
            self.writer = None;
        }
        Ok(step.dictionary)
    }
}

impl OperatorJob for ScanJob {
    fn step(&mut self, cx: &mut StepContext<'_>) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        self.receipt = RetainedCloneProgress::default();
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
            return Err(ValueError::invariant("finished logic output was already moved").into());
        }
        if self.writer.is_some() {
            if let Some(dictionary) = self.write_step(cx)? {
                self.done = true;
                self.phase = "logic-done";
                return Ok((OperatorJobStep::Done(dictionary), self.receipt));
            }
        } else if let Some(answer) = self.answer {
            let receipt = answer.receipt();
            if receipt.fits(grant) {
                self.answer = None;
                self.writer = Some(RetainedDictionaryInput::new(answer.typed()));
                cx.consume_fuel(1);
                self.advanced(receipt, cx)?;
            }
        } else if grant.maximum_copy_bytes >= MAX_EVAL_ERROR_BYTES && grant.maximum_capacity_bytes >= MAX_EVAL_ERROR_BYTES {
            let input = self.input.as_ref().ok_or_else(|| ValueError::invariant("logic input is absent"))?;
            cx.consume_fuel(1);
            match self.scan.advance(input, &mut self.cursor) {
                Ok(answer) => self.answer = answer,
                Err(error) => {
                    let (copied_bytes, retained_capacity_bytes) = match &error {
                        EvalError::MissingInput(message) | EvalError::InvalidInput(message) => (message.len(), message.capacity()),
                        _ => (0, 0),
                    };
                    self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes, ..Default::default() };
                    return Err(OperatorWorkFailure::debit_evaluation(error, self.receipt, cx));
                }
            }
            if self.answer.is_some() {
                self.phase = "logic-output";
            }
            self.advanced(RetainedCloneProgress { copied_items: 1, ..Default::default() }, cx)?;
        }
        Ok((OperatorJobStep::Working(self.progress()), self.receipt))
    }

    fn normal_step_progress(&self) -> RetainedCloneProgress {
        self.receipt
    }

    fn next_step_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| Ok(self.answer.map_or(MAX_EVAL_ERROR_BYTES, |answer| answer.receipt().copied_bytes)), RetainedDictionaryInput::next_copy_byte_demand)
    }

    fn next_step_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| Ok(self.answer.map_or(MAX_EVAL_ERROR_BYTES, |answer| answer.receipt().retained_capacity_bytes)), |writer| writer.next_capacity_byte_demand(copy))
    }

    fn next_step_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(0), RetainedDictionaryInput::next_release_byte_demand)
    }

    fn next_step_depth_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or(Ok(1), RetainedDictionaryInput::next_depth_demand)
    }

    fn progress(&self) -> OperatorProgress {
        let listed = self.input.as_ref().and_then(|input| input.get("list").or_else(|| input.get("a"))).and_then(Value::as_dictionary).map_or(0, Dictionary::len);
        OperatorProgress { units_done: self.units, units_total: listed.max(self.units.saturating_add(usize::from(!self.done))), phase: self.phase }
    }

    fn cancel(&mut self) {
        if !self.done {
            self.cancelled = true;
            self.phase = "logic-cancelled";
            if let Some(writer) = self.writer.as_mut() {
                writer.cancel();
            }
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| self.retirement.next_copy_byte_demand(), RetainedDictionaryInput::next_close_copy_byte_demand)
    }

    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| self.retirement.next_capacity_byte_demand(copy), |writer| writer.next_close_capacity_byte_demand(copy))
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.writer.as_ref().map_or_else(|| self.retirement.next_release_byte_demand(), RetainedDictionaryInput::next_close_release_byte_demand)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        match self.writer.as_ref() {
            Some(writer) => writer.next_close_depth_demand(),
            None => Ok(self.retirement.next_depth_demand()?.max(usize::from(self.input.is_some()))),
        }
    }

    fn next_close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        match self.writer.as_ref() {
            Some(writer) => writer.next_close_work_demand(body),
            None if self.input.is_some() => Ok(1),
            None => self.retirement.next_computational_work(body),
        }
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.cancel();
        let grant = effect.grant();
        if let Some(writer) = self.writer.as_mut() {
            let mut poll = writer.close_step(grant.maximum_copy_bytes, effect);
            if writer.terminal_is_empty() {
                self.writer = None;
            }
            if let RetainedWorkPoll::Complete(turn) = &mut poll {
                if let Ok(step) = &mut turn.result {
                    if self.input.is_some() {
                        *step = RetainedCloneStep::Progress(step.progress());
                    }
                }
            }
            return poll;
        }
        if self.input.is_none() {
            return self.retirement.close_step(grant.maximum_copy_bytes, effect);
        }
        let before = effect.performed_work();
        let remaining = match effect.remaining_work_units() {
            Ok(value) => value,
            Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }),
        };
        let result = if grant.maximum_items == 0 || grant.maximum_depth == 0 || remaining == 0 {
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()))
        } else {
            effect.performed(1).map(|paid| {
                if paid {
                    self.retirement = ValueRetirement::from_dictionary(self.input.take().expect("logic input is present"));
                    self.cursor = Cursor::default();
                }
                RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(paid), ..Default::default() })
            })
        };
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() - before })
    }

    fn terminal_is_empty(&self) -> bool {
        self.input.is_none() && self.writer.is_none() && self.retirement.terminal_is_empty()
    }
}
// #endregion 🔖️Job
