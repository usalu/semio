//! ⏱️ The one retained job of every List operator whose work grows with its lists: one step computes the result as a [`Node`] tree from the borrowed input, further steps build the output dictionaries in chunks.

use flow_extension_sdk::authoring::{boolean, number, text};
use neural_engine::{Atom, ColdDictionaryBuilder, ColdValueOwner, Dictionary, EvalError, Operator, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, Value, ValueRetirement, SCHEMA_KEY};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementPollExit, ValueError, ValueRefusalKind};
use semio_plugin::StepContext;

/// 🍰️ Items written or released by one step of the job.
pub(crate) const CHUNK: usize = 1024;

/// 🪬️ A value owned by the operator: it may share a dictionary of the input, so it retires itself when dropped.
pub(crate) type Held = ColdValueOwner;

/// 🪞️ Shares a borrowed value into an owner that retires itself.
pub(crate) fn hold(value: &Value) -> Held {
    Held::new(value.clone())
}

/// 🌳️ One value of a computed result, turned into dictionaries only while the output is built.
pub(crate) enum Node {
    Item(Held),
    Number(f64),
    Text(String),
    Boolean(bool),
    List(Vec<Node>),
    Tuple(Vec<Node>),
    Groups(Vec<(String, Node)>),
}

impl Node {
    fn size(&self) -> usize {
        match self {
            Self::List(nodes) | Self::Tuple(nodes) => 1 + nodes.iter().map(Self::size).sum::<usize>(),
            Self::Groups(groups) => 1 + groups.iter().map(|(_, node)| node.size()).sum::<usize>(),
            _ => 1,
        }
    }
}

/// 📤️ The named output channels of an operator.
pub(crate) type Outputs = Vec<(&'static str, Node)>;

/// 🧮️ Checks the inputs and describes the outputs.
pub(crate) type Compute = fn(&Dictionary) -> Result<Outputs, EvalError>;

/// 🎁️ Wraps a bare atom into the value dictionary that a list item has to be.
pub(crate) fn as_item(value: &Value) -> Result<Held, EvalError> {
    Ok(Held::new(match value {
        Value::Atom(Atom::Boolean(value)) => boolean(*value),
        Value::Atom(Atom::Integer(value)) => number(*value as f64)?,
        Value::Atom(Atom::Decimal(value)) => number(*value)?,
        Value::Atom(Atom::String(value)) => text(value.clone()),
        other => other.clone(),
    }))
}

/// 🧬️ Refuses an item whose schema differs from the schema already held by its list.
pub(crate) fn same_schema(expected: &mut Option<String>, item: &Value) -> Result<(), EvalError> {
    if item.is_null() {
        return Ok(());
    }
    let schema = item.as_dictionary().and_then(Dictionary::schema).unwrap_or("");
    match expected {
        None => *expected = Some(schema.to_owned()),
        Some(current) if current != schema => return Err(EvalError::HeterogeneousList(format!("list mixes schema {current} and {schema}"))),
        Some(_) => {}
    }
    Ok(())
}

/// 🔢️ Counts the items of a list without walking it.
pub(crate) fn length(list: &Dictionary) -> usize {
    list.len() - usize::from(list.get(SCHEMA_KEY).is_some())
}

/// 📃️ Borrows the list under `key`.
pub(crate) fn list_at<'a>(input: &'a Dictionary, key: &str) -> Result<&'a Dictionary, EvalError> {
    let value = input.get(key).filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput(key.into()))?;
    value.as_dictionary().filter(|dictionary| dictionary.schema() == Some("list")).ok_or_else(|| EvalError::InvalidInput(format!("{key} expects a list")))
}

struct Building {
    key: String,
    entries: Box<dyn Iterator<Item = (String, Node)> + Send>,
    builder: ColdDictionaryBuilder,
    schema: Option<Option<String>>,
}

impl Building {
    fn new(key: String, node: Node) -> Result<Self, Node> {
        let numbered = |nodes: Vec<Node>| -> Box<dyn Iterator<Item = (String, Node)> + Send> { Box::new(nodes.into_iter().enumerate().map(|(index, node)| (index.to_string(), node))) };
        let (entries, schema, check) = match node {
            Node::List(nodes) => (numbered(nodes), "list", true),
            Node::Tuple(nodes) => (numbered(nodes), "list", false),
            Node::Groups(groups) => (Box::new(groups.into_iter()) as Box<dyn Iterator<Item = (String, Node)> + Send>, "dictionary", false),
            leaf => return Err(leaf),
        };
        Ok(Self { key, entries, builder: ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema(schema)), schema: check.then_some(None) })
    }
}

fn leaf(node: Node) -> Result<Held, EvalError> {
    match node {
        Node::Item(value) => as_item(value.value()),
        Node::Number(value) => Ok(Held::new(number(value)?)),
        Node::Text(value) => Ok(Held::new(text(value))),
        Node::Boolean(value) => Ok(Held::new(boolean(value))),
        Node::List(_) | Node::Tuple(_) | Node::Groups(_) => Err(EvalError::InvalidInput("a nested list is not a single item".into())),
    }
}

/// 🚶️ The resumable work of one evaluation.
pub(crate) struct Run {
    compute: Compute,
    building: Vec<Building>,
    computed: bool,
    done: usize,
    total: usize,
}

impl Run {
    pub(crate) fn new(compute: Compute) -> Self {
        Self { compute, building: Vec::new(), computed: false, done: 0, total: 1 }
    }

    /// 👣️ Computes on the first call, then writes at most `budget` entries per call, and returns the output dictionary once it is complete.
    pub(crate) fn advance(&mut self, input: &Dictionary, budget: usize) -> Result<Option<Dictionary>, EvalError> {
        if !self.computed {
            let outputs = (self.compute)(input)?;
            self.total = 1 + outputs.iter().map(|(_, node)| node.size()).sum::<usize>();
            self.done = 1;
            let entries = outputs.into_iter().map(|(name, node)| (name.to_owned(), node));
            self.building.push(Building { key: String::new(), entries: Box::new(entries), builder: ColdDictionaryBuilder::new(), schema: None });
            self.computed = true;
            return Ok(None);
        }
        for _ in 0..budget {
            let Some(building) = self.building.last_mut() else { break };
            match building.entries.next() {
                Some((key, node)) => match Building::new(key.clone(), node) {
                    Ok(inner) => self.building.push(inner),
                    Err(node) => {
                        let value = leaf(node)?;
                        if let Some(schema) = building.schema.as_mut() {
                            same_schema(schema, value.value())?;
                        }
                        building.builder.insert(key, value.into_value());
                        self.done += 1;
                    }
                },
                None => {
                    let finished = self.building.pop().expect("a dictionary is being built");
                    let dictionary = finished.builder.finish();
                    self.done += 1;
                    let Some(parent) = self.building.last_mut() else { return Ok(Some(dictionary)) };
                    let value = Held::new(Value::Dictionary(dictionary));
                    if let Some(schema) = parent.schema.as_mut() {
                        same_schema(schema, value.value())?;
                    }
                    parent.builder.insert(finished.key, value.into_value());
                }
            }
        }
        Ok(None)
    }

    pub(crate) fn progress(&self) -> (usize, usize, &'static str) {
        (self.done, self.total.max(self.done + 1), if self.computed { "list-build" } else { "list-compute" })
    }

    /// 🧹️ Drops at most `budget` unwritten entries and hands out the next partially built dictionary.
    fn release(&mut self, budget: usize) -> Option<Dictionary> {
        for _ in 0..budget {
            let building = self.building.last_mut()?;
            match building.entries.next() {
                Some((key, node)) => {
                    if let Ok(inner) = Building::new(key, node) {
                        self.building.push(inner);
                    }
                }
                None => return self.building.pop().map(|finished| finished.builder.finish()),
            }
        }
        None
    }

    fn is_released(&self) -> bool {
        self.building.is_empty()
    }
}

/// 🏭️ An operator that is its computation; the host drives it as a job with progress and cancellation.
#[derive(Clone, Copy)]
pub(crate) struct Bulk(pub Compute);

const PLAN_BYTES: usize = size_of::<BulkJob>();

impl Operator for Bulk {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        let mut run = Run::new(self.0);
        loop {
            if let Some(output) = run.advance(input, CHUNK)? {
                return Ok(output);
            }
        }
    }

    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: PLAN_BYTES, ..Default::default() };
        if !receipt.fits(grant) {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "list plan allocation was not admitted").into(), input));
        }
        if grant.maximum_depth == 0 {
            return Err((ValueError::literal(ValueRefusalKind::DepthLimit, "list plan requires admitted depth").into(), input));
        }
        let job = BulkJob { run: Some(Run::new(self.0)), input: Some(input), partial: None, retirement: ValueRetirement::default(), receipt: RetainedCloneProgress::default(), progress: (0, 1, "list-compute"), cancelled: false, done: false };
        Ok((OperatorPlanAdmission::Job(Box::new(job)), receipt))
    }

    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> {
        Ok(PLAN_BYTES)
    }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(1)
    }
}

struct BulkJob {
    run: Option<Run>,
    input: Option<Dictionary>,
    partial: Option<Dictionary>,
    retirement: ValueRetirement,
    receipt: RetainedCloneProgress,
    progress: (usize, usize, &'static str),
    cancelled: bool,
    done: bool,
}

impl BulkJob {
    fn release_one(&mut self) {
        if let Some(run) = self.run.as_mut() {
            self.partial = run.release(CHUNK);
            if run.is_released() {
                self.run = None;
            }
        }
        if let Some(dictionary) = self.partial.take() {
            self.retirement = ValueRetirement::from_dictionary(dictionary);
        } else if self.run.is_none() {
            if let Some(input) = self.input.take() {
                self.retirement = ValueRetirement::from_dictionary(input);
            }
        }
    }

    fn holds_owners(&self) -> bool {
        self.run.is_some() || self.partial.is_some() || self.input.is_some()
    }
}

impl OperatorJob for BulkJob {
    fn step(&mut self, cx: &mut StepContext<'_>) -> Result<(OperatorJobStep, RetainedCloneProgress), OperatorWorkFailure> {
        self.receipt = RetainedCloneProgress::default();
        if cx.is_cancelled() {
            self.cancel();
        }
        if self.cancelled {
            return Ok((OperatorJobStep::Cancelled(self.progress()), self.receipt));
        }
        let grant = cx.retained_grant();
        if self.done || cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok((OperatorJobStep::Working(self.progress()), self.receipt));
        }
        let (Some(run), Some(input)) = (self.run.as_mut(), self.input.as_ref()) else { return Err(ValueError::invariant("list job was already closed").into()) };
        cx.consume_fuel(1);
        self.receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        let result = run.advance(input, CHUNK);
        self.progress = run.progress();
        let output = result.map_err(|error| OperatorWorkFailure::debit_evaluation(error, self.receipt, cx))?;
        cx.consume_retained(self.receipt).map_err(|error| OperatorWorkFailure::Original(error.into()))?;
        let step = match output {
            Some(output) => {
                self.done = true;
                OperatorJobStep::Done(output)
            }
            None => OperatorJobStep::Working(self.progress()),
        };
        Ok((step, self.receipt))
    }

    fn normal_step_progress(&self) -> RetainedCloneProgress {
        self.receipt
    }

    fn next_step_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_step_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_step_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_step_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(1)
    }

    fn progress(&self) -> OperatorProgress {
        let (units_done, units_total, phase) = self.progress;
        OperatorProgress { units_done, units_total: if self.done { units_done } else { units_total }, phase: if self.done { "list-done" } else if self.cancelled { "list-cancelled" } else { phase } }
    }

    fn cancel(&mut self) {
        if !self.done {
            self.cancelled = true;
        }
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.retirement.next_copy_byte_demand()
    }
    fn next_close_capacity_byte_demand(&self, copy: usize) -> Result<usize, ValueError> {
        self.retirement.next_capacity_byte_demand(copy)
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.retirement.next_release_byte_demand()
    }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.retirement.next_depth_demand()?.max(usize::from(self.holds_owners())))
    }
    fn next_close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if self.retirement.terminal_is_empty() { Ok(u64::from(self.holds_owners())) } else { self.retirement.next_computational_work(body) }
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.cancel();
        let grant = effect.grant();
        if !self.retirement.terminal_is_empty() {
            let mut poll = self.retirement.close_step(grant.maximum_copy_bytes, effect);
            if let RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(step), .. }) = &mut poll {
                if self.holds_owners() {
                    *step = RetainedCloneStep::Progress(step.progress());
                }
            }
            return poll;
        }
        let result = (|| {
            if !self.holds_owners() {
                return Ok(RetainedCloneStep::Complete(Default::default()));
            }
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || effect.remaining_work_units()? == 0 || !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            self.release_one();
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
        })();
        RetirementPollExit::settle(effect, result)
    }

    fn terminal_is_empty(&self) -> bool {
        !self.holds_owners() && self.retirement.terminal_is_empty()
    }
}
