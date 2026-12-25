//! 🧩️ Functions, loops and node errors: one program that both evaluators execute.

use semio_framework_value_ordered::ordered::SharedOwner;
use semio_os_kernel_neural_engine_model::{boundary_label, Atom, ColdRetire, Dictionary, EvalChannels, EvalError, INPUT_KIND, Neuron, OUTPUT_KIND, SCHEMA_KEY, Tree, Value, broadcast_item, broadcast_rows};
use semio_os_kernel_neural_engine_registry::{MAXIMUM_MAPPED_DEPTH, MAXIMUM_MAPPED_ITEMS};

pub use semio_os_kernel_neural_engine_model::CALL_KIND;
/// 🪆️ The most function invocations that may be open inside each other.
pub const MAXIMUM_RECURSION_DEPTH: usize = 256;
/// 🔁️ The rounds a `repeat` runs when the node names no maximum.
pub const DEFAULT_REPEAT_ROUNDS: usize = 1_000;
/// 🧱️ The highest maximum a `repeat` node may name.
pub const MAXIMUM_REPEAT_ROUNDS: usize = 1_000_000;

/// 📍️ A tree inside the document allocation that the evaluation keeps alive.
#[derive(Clone, Copy)]
pub struct TreeRef(*const Tree);
unsafe impl Send for TreeRef {}
unsafe impl Sync for TreeRef {}
impl TreeRef {
    pub fn new(tree: &Tree) -> Self { Self(tree) }
    /// 🔭️ Borrows the tree; the caller keeps the owning document alive.
    pub fn get<'a>(self) -> &'a Tree { unsafe { &*self.0 } }
}

/// 🎛️ How a function node runs its body.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode { Once, Each, Filter, Fold, Repeat }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Start, Open, Row, Check, Pop, Run, Collect, Finish, Parked }

/// 🗄️ One dictionary that the program builds.
#[derive(Clone, Copy)]
pub enum Slot { Body, Index, Result, State, Column(usize), Level(usize, usize) }

/// 📦️ The value one write stores.
#[derive(semio_framework_value::RetireOwned)]
pub enum Item { Owned(Value), Shared(SharedOwner<Value>), Built(Slot) }

/// ✍️ One entry to set.
#[derive(semio_framework_value::RetireOwned)]
pub struct Write { pub slot: Slot, pub key: String, pub item: Item }

/// 🧭️ What the executor does once the queued writes are applied.
pub enum Next { Continue, Run, Done, Parked }

#[derive(semio_framework_value::RetireOwned)]
struct Level { input: Dictionary, columns: Vec<Dictionary>, rows: usize, row: usize }

/// 🧵️ The retained state of one function node or one failed node.
#[derive(semio_framework_value::RetireOwned)]
pub struct Invocation {
    mode: Mode,
    tree: Option<TreeRef>,
    phase: Phase,
    input: Dictionary,
    body: Dictionary,
    index: Dictionary,
    result: Dictionary,
    state: Dictionary,
    columns: Vec<Dictionary>,
    levels: Vec<Level>,
    queue: Vec<Write>,
    trash: Vec<Dictionary>,
    child: Option<EvalChannels>,
    row: usize,
    rows: usize,
    runs: usize,
    kept: usize,
    rejected: usize,
    parked: bool,
}

semio_framework_value::artifact_retire_leaf!(TreeRef);
semio_framework_value::artifact_retire_leaf!(Mode);
semio_framework_value::artifact_retire_leaf!(Phase);
semio_framework_value::artifact_retire_leaf!(Slot);

/// 🔢️ The atom of a value, bare or wrapped in a `value` entry.
pub fn scalar(value: &Value) -> Option<&Atom> {
    match value {
        Value::Atom(atom) => Some(atom),
        Value::Dictionary(dictionary) => dictionary.get("value").and_then(Value::as_atom),
    }
}

fn boolean(value: &Value) -> Option<bool> {
    match scalar(value) { Some(Atom::Boolean(flag)) => Some(*flag), _ => None }
}

fn text(value: &Value) -> Option<&str> {
    scalar(value).and_then(Atom::as_str)
}

/// 🚨️ The message of a failed answer: an `error` text, alone or with the `source` node it came from and the fault behind it.
pub fn failure_of(output: &Dictionary) -> Option<&str> {
    if output.len() > 3 || output.iter().any(|(key, _)| !matches!(key.as_str(), "error" | "source" | FAULT_KEY)) {
        return None;
    }
    output.get("error").and_then(Value::as_atom).and_then(Atom::as_str)
}

/// 🧾️ Where a failed answer keeps the code and arguments a host words in its own languages.
pub const FAULT_KEY: &str = "$fault";

/// 🚫️ The recorded parameter that turns a node off: it is not evaluated and produces no value.
pub const DISABLED_KEY: &str = "$disabled";

/// 🔕️ The fault code a disabled node answers with and every node that reads from it passes on. It is a state, not an error.
pub const DISABLED_FAULT: &str = "disabled";

/// 📴️ Whether these recorded parameters turn their node off.
pub fn disables(params: &Dictionary) -> bool {
    params.get(DISABLED_KEY).and_then(boolean) == Some(true)
}

/// 💤️ Whether an answer is the quiet one of a disabled node or of a node that reads from one.
pub fn is_disabled_answer(output: &Dictionary) -> bool {
    output.get(FAULT_KEY).and_then(Value::as_dictionary).and_then(|fault| fault.get("code")).and_then(Value::as_atom).and_then(Atom::as_str) == Some(DISABLED_FAULT)
}

/// 🔖️ Every code the engine gives a failure it words itself. Texts of an operator carry none.
pub const FAULT_CODES: [&str; 24] = ["disabled", "sourceFailed", "noChannel", "unknownKind", "missingInput", "cardinality", "mixedList", "cycle", "unknownFunction", "unknownMode", "recursionLimit", "maximumRange", "roundLimit", "whenBoolean", "itemsList", "mappedItems", "mappedDepth", "missingOutput", "keepBoolean", "againBoolean", "stateMissing", "item", "round", "omitted"];

/// 🏷️ The fault of one `code` with its arguments.
pub fn fault(code: &str, arguments: &[(&str, &str)]) -> Dictionary {
    let text = |text: &str| Value::Atom(Atom::String(text.to_string()));
    arguments.iter().fold(Dictionary::new().insert("code", text(code)), |fault, (name, argument)| fault.insert((*name).to_string(), text(argument)))
}

/// 🪜️ The levels a fault keeps at its start and at its end; the ones between are counted.
pub const FAULT_LEVELS_KEPT: usize = 4;
/// ✂️ The bytes a failure message keeps at its start and at its end.
pub const MESSAGE_BYTES_KEPT: usize = 240;

/// ✂️ `message` with its middle left out once it outgrows its two kept ends.
pub fn bounded_message(message: String) -> String {
    if message.len() <= 2 * MESSAGE_BYTES_KEPT {
        return message;
    }
    let (mut head, mut tail) = (MESSAGE_BYTES_KEPT, message.len() - MESSAGE_BYTES_KEPT);
    while !message.is_char_boundary(head) {
        head -= 1;
    }
    while !message.is_char_boundary(tail) {
        tail += 1;
    }
    format!("{} … {}", &message[..head], &message[tail..])
}

fn under(level: &Dictionary, cause: Option<Dictionary>) -> Dictionary {
    let own = level.iter().filter(|(key, _)| key.as_str() != "cause").fold(Dictionary::new(), |own, (key, value)| own.insert(key.clone(), value.clone()));
    match cause {
        Some(cause) => own.insert("cause", Value::Dictionary(cause)),
        None => own,
    }
}

/// 🪜️ A fault whose chain of causes keeps its first and last levels around one `omitted` level that counts the rest, so no recursion nests it deeper.
pub fn bounded_fault(whole: Dictionary) -> Dictionary {
    let chain = |fault| std::iter::successors(Some(fault), |level: &&Dictionary| level.get("cause").and_then(Value::as_dictionary));
    if chain(&whole).nth(2 * FAULT_LEVELS_KEPT + 1).is_none() {
        return whole;
    }
    let levels: Vec<&Dictionary> = chain(&whole).collect();
    let (head, rest) = levels.split_at(FAULT_LEVELS_KEPT);
    let (middle, tail) = rest.split_at(rest.len() - FAULT_LEVELS_KEPT);
    let omitted: usize = middle.iter().map(|level| match level.get("code").and_then(Value::as_atom).and_then(Atom::as_str) {
        Some("omitted") => level.get("count").and_then(Value::as_atom).and_then(Atom::as_str).and_then(|count| count.parse().ok()).unwrap_or(1),
        _ => 1,
    }).sum();
    let kept = tail.iter().rev().fold(None, |cause, level| Some(under(level, cause)));
    let marker = fault("omitted", &[("count", &omitted.to_string())]).insert("cause", Value::Dictionary(kept.expect("the kept end has levels")));
    let bounded = head.iter().rev().fold(marker, |cause, level| under(level, Some(cause)));
    whole.retire_cold();
    bounded
}

/// 🪆️ A fault that happened while `cause` did: its own fault, or its plain message when it has none.
fn caused(outer: Dictionary, message: &str, cause: Option<Value>) -> Dictionary {
    let cause = cause.unwrap_or_else(|| Value::Dictionary(Dictionary::new().insert("text", Value::Atom(Atom::String(message.to_string())))));
    bounded_fault(outer.insert("cause", cause))
}

/// 🔎️ The fault of an evaluation error; an operator's own words and a broken grant have none.
pub fn error_fault(error: &EvalError) -> Option<Dictionary> {
    match error {
        EvalError::UnknownKind(kind) => Some(fault("unknownKind", &[("kind", kind)])),
        EvalError::MissingInput(port) => Some(fault("missingInput", &[("port", port)])),
        EvalError::CardinalityViolation(detail) => Some(fault("cardinality", &[("detail", detail)])),
        EvalError::HeterogeneousList(detail) => Some(fault("mixedList", &[("detail", detail)])),
        EvalError::CycleDetected => Some(fault("cycle", &[])),
        EvalError::Retained(_) | EvalError::InvalidInput(_) | EvalError::PendingExtension { .. } => None,
    }
}

/// 🪤️ The value an error-accepting input receives from a failed `source`: the message and the node the failure began at.
pub fn caught_failure(source: &str, output: &Dictionary) -> Option<Value> {
    if is_disabled_answer(output) {
        return None;
    }
    let message = failure_of(output)?;
    let origin = output.get("source").and_then(Value::as_atom).and_then(Atom::as_str);
    let message = origin.and_then(|origin| message.strip_prefix(&format!("node `{origin}` failed: "))).unwrap_or(message);
    let text = |text: &str| Value::Atom(Atom::String(text.to_string()));
    Some(Value::Dictionary(Dictionary::with_schema("error").insert("message", text(message)).insert("source", text(origin.unwrap_or(source)))))
}

/// 🗒️ Whether a recorded parameter is document metadata: every `$` key except the dictionary schema, never an input.
pub fn is_metadata(key: &str) -> bool {
    key.starts_with('$') && key != SCHEMA_KEY
}

/// 🏷️ The channel a boundary neuron stands for.
pub fn channel_name(neuron: &Neuron) -> &str {
    neuron.params.get("channel").and_then(Value::as_atom).and_then(Atom::as_str).unwrap_or(neuron.id.as_str())
}

fn declares_list(neuron: &Neuron) -> bool {
    neuron.params.get("operators").and_then(Value::as_atom).and_then(Atom::as_str).is_some_and(|operators| operators.split(',').any(|entry| entry.trim() == "list"))
}

fn inputs(tree: &Tree) -> impl Iterator<Item = &Neuron> {
    tree.neurons.iter().filter(|neuron| neuron.kind == INPUT_KIND)
}

fn outputs(tree: &Tree) -> impl Iterator<Item = &Neuron> {
    tree.neurons.iter().filter(|neuron| neuron.kind == OUTPUT_KIND)
}

fn input_named<'a>(tree: &'a Tree, name: &str) -> Option<&'a Neuron> {
    inputs(tree).find(|neuron| channel_name(neuron) == name)
}

/// 🧩️ Whether this neuron runs a function body instead of an operator.
pub fn is_function(neuron: &Neuron) -> bool {
    neuron.tree.is_some() || neuron.kind == CALL_KIND
}

/// 🔎️ The body a function neuron runs: its own tree, or the cluster `params.function` names anywhere in the document.
pub fn function_tree<'a>(root: &'a Tree, neuron: &'a Neuron) -> Result<&'a Tree, String> {
    if let Some(tree) = neuron.tree.as_deref() {
        return Ok(tree);
    }
    let name = neuron.params.get("function").and_then(text).unwrap_or("");
    let mut pending = vec![root];
    let mut next = 0;
    while next < pending.len() {
        for candidate in &pending[next].neurons {
            if let Some(tree) = candidate.tree.as_deref() {
                if candidate.id == name {
                    return Ok(tree);
                }
                pending.push(tree);
            }
        }
        next += 1;
    }
    Err(format!("unknown function `{name}`"))
}

/// 🎚️ The mode a function neuron names; absent means `once`.
pub fn mode_of(neuron: &Neuron) -> Result<Mode, String> {
    let Some(value) = neuron.params.get("mode") else { return Ok(Mode::Once) };
    match text(value) {
        Some("once") => Ok(Mode::Once),
        Some("each") => Ok(Mode::Each),
        Some("filter") => Ok(Mode::Filter),
        Some("fold") => Ok(Mode::Fold),
        Some("repeat") => Ok(Mode::Repeat),
        other => Err(format!("unknown mode `{}`", other.unwrap_or(""))),
    }
}

/// 📌️ Whether a recorded literal of a function neuron is one of its inputs.
pub fn accepts_literal(tree: &Tree, mode: Mode, key: &str) -> bool {
    matches!(key, "when" | "otherwise") || match mode {
        Mode::Once | Mode::Each | Mode::Repeat => input_named(tree, key).is_some(),
        Mode::Filter => key == "items" || !matches!(key, "item" | "index") && input_named(tree, key).is_some(),
        Mode::Fold => matches!(key, "items" | "state") || !matches!(key, "item" | "index") && input_named(tree, key).is_some(),
    }
}

fn result_names(tree: &Tree, mode: Mode) -> Vec<&str> {
    match mode {
        Mode::Filter => vec!["kept", "rejected"],
        Mode::Fold => vec!["state", "history"],
        Mode::Once | Mode::Each => outputs(tree).map(channel_name).collect(),
        Mode::Repeat => outputs(tree).map(channel_name).filter(|name| *name != "again").collect(),
    }
}

fn rank_of(dictionary: &Dictionary, key: &str) -> Option<usize> {
    let (mut low, mut high) = (0, dictionary.len());
    while low < high {
        let middle = low + (high - low) / 2;
        let found = dictionary.entry_at_rank(middle)?.0.as_str();
        match found.cmp(key) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => return Some(middle),
        }
    }
    None
}

fn shared(dictionary: &Dictionary, key: &str) -> Option<Item> {
    rank_of(dictionary, key).and_then(|rank| dictionary.value_shared_at_rank(rank)).map(Item::Shared)
}

fn list_of(value: Option<&Value>) -> Option<&Dictionary> {
    value.and_then(Value::as_dictionary).filter(|dictionary| dictionary.schema() == Some("list"))
}

fn item_count(list: &Dictionary) -> usize {
    list.len().saturating_sub(1)
}

fn mapped<'a>(neuron: &Neuron, input: &'a Dictionary) -> Option<&'a Dictionary> {
    if declares_list(neuron) { None } else { list_of(input.get(channel_name(neuron))) }
}

fn atom(text: impl Into<String>) -> Item {
    Item::Owned(Value::Atom(Atom::String(text.into())))
}

fn repeat_rounds(neuron: &Neuron) -> Result<usize, String> {
    let Some(value) = neuron.params.get("maximum") else { return Ok(DEFAULT_REPEAT_ROUNDS) };
    let rounds = match scalar(value) {
        Some(Atom::Integer(rounds)) => usize::try_from(*rounds).ok(),
        Some(Atom::Decimal(rounds)) if rounds.fract() == 0.0 && *rounds >= 0.0 => Some(*rounds as usize),
        _ => None,
    };
    rounds.filter(|rounds| (1..=MAXIMUM_REPEAT_ROUNDS).contains(rounds)).ok_or_else(|| format!("`maximum` expects a whole number from 1 to {MAXIMUM_REPEAT_ROUNDS}"))
}

/// 🧱️ Whether a failure is the node's own answer, as opposed to a broken grant or a broken engine.
pub fn node_failure(error: &EvalError) -> bool {
    match error {
        EvalError::Retained(error) => error.kind == semio_framework_value::ValueRefusalKind::InvalidValue,
        EvalError::PendingExtension { .. } | EvalError::CycleDetected => false,
        _ => true,
    }
}

impl Invocation {
    fn empty(mode: Mode, tree: Option<TreeRef>, phase: Phase, input: Dictionary) -> Self {
        Self { mode, tree, phase, input, body: Dictionary::new(), index: Dictionary::new(), result: Dictionary::new(), state: Dictionary::new(), columns: Vec::new(), levels: Vec::new(), queue: Vec::new(), trash: Vec::new(), child: None, row: 0, rows: 0, runs: 0, kept: 0, rejected: 0, parked: false }
    }

    /// 🚨️ A node that is not called and holds `message`, naming the node it came from when there is one.
    pub fn failure(message: String, fault: Option<Dictionary>, source: Option<&str>) -> Self {
        let mut invocation = Self::empty(Mode::Once, None, Phase::Finish, Dictionary::new());
        invocation.fail(message, fault);
        if let Some(source) = source {
            invocation.queue.insert(0, Write { slot: Slot::Result, key: "source".into(), item: atom(source) });
        }
        invocation
    }

    /// 💥️ A node whose evaluation ended in `error`.
    pub fn error(error: &EvalError) -> Self {
        Self::failure(error.to_string(), error_fault(error), None)
    }

    /// ⛓️ A node refused because `source` failed with `message`.
    pub fn refused(source: &str, message: &str, cause: Option<&Value>) -> Self {
        let outer = fault("sourceFailed", &[("node", source)]);
        Self::failure(format!("node `{source}` failed: {message}"), Some(caused(outer, message, cause.cloned())), Some(source))
    }

    /// 📴️ The answer of the disabled node `node`.
    pub fn disabled(node: &str) -> Self {
        Self::failure(format!("node `{node}` is disabled"), Some(fault(DISABLED_FAULT, &[("node", node)])), Some(node))
    }

    /// 📤️ A node whose answer already exists.
    pub fn answer(output: Dictionary) -> Self {
        let mut invocation = Self::empty(Mode::Once, None, Phase::Finish, Dictionary::new());
        invocation.result = output;
        invocation
    }

    /// 🌱️ An input boundary of a running body that reads `value`: a dictionary as it is, anything else under `value`.
    pub fn seed(value: &Value) -> Self {
        match value {
            Value::Dictionary(dictionary) => Self::answer(dictionary.clone()),
            other => {
                let mut invocation = Self::empty(Mode::Once, None, Phase::Finish, Dictionary::new());
                invocation.put(Slot::Result, "value", Item::Owned(other.clone()));
                invocation
            }
        }
    }

    /// 🌱️ Starts the function neuron `neuron` over its node inputs.
    pub fn function(root: &Tree, neuron: &Neuron, input: Dictionary, depth: usize) -> Self {
        let prepared = function_tree(root, neuron).and_then(|tree| Ok((tree, mode_of(neuron)?)));
        let (tree, mode) = match prepared {
            Ok(prepared) => prepared,
            Err(message) => {
                let own = match mode_of(neuron) {
                    Err(_) if function_tree(root, neuron).is_ok() => fault("unknownMode", &[("mode", neuron.params.get("mode").and_then(text).unwrap_or(""))]),
                    _ => fault("unknownFunction", &[("name", neuron.params.get("function").and_then(text).unwrap_or(""))]),
                };
                return Self::failure(message, Some(own), None).holding(input);
            }
        };
        if neuron.tree.is_some() && input.is_empty() && inputs(tree).next().is_some() {
            return Self::answer(Dictionary::new()).holding(input);
        }
        if depth >= MAXIMUM_RECURSION_DEPTH {
            let own = fault("recursionLimit", &[("limit", &MAXIMUM_RECURSION_DEPTH.to_string())]);
            return Self::failure(format!("recursion is deeper than {MAXIMUM_RECURSION_DEPTH}"), Some(own), None).holding(input);
        }
        let rounds = if mode == Mode::Repeat { repeat_rounds(neuron) } else { Ok(0) };
        match rounds {
            Ok(rounds) => {
                let mut invocation = Self::empty(mode, Some(TreeRef::new(tree)), Phase::Start, input);
                invocation.rows = rounds;
                invocation
            }
            Err(message) => Self::failure(message, Some(fault("maximumRange", &[("maximum", &MAXIMUM_REPEAT_ROUNDS.to_string())])), None).holding(input),
        }
    }

    fn holding(mut self, input: Dictionary) -> Self {
        self.input = input;
        self
    }

    /// 🔢️ The body run this invocation is at, counted from zero.
    pub fn instance(&self) -> usize {
        self.runs.saturating_sub(1)
    }

    /// 🔁️ Whether its instances are rounds that feed each other rather than items.
    pub fn rounds(&self) -> bool {
        matches!(self.mode, Mode::Fold | Mode::Repeat)
    }

    pub fn tree(&self) -> TreeRef {
        self.tree.expect("only a function invocation runs a body")
    }

    /// 📥️ The values the running body reads through its input boundaries.
    pub fn body(&self) -> &Dictionary {
        &self.body
    }

    fn slot(&mut self, slot: Slot) -> &mut Dictionary {
        match slot {
            Slot::Body => &mut self.body,
            Slot::Index => &mut self.index,
            Slot::Result => &mut self.result,
            Slot::State => &mut self.state,
            Slot::Column(column) => &mut self.columns[column],
            Slot::Level(level, column) => &mut self.levels[level].columns[column],
        }
    }

    /// 🔑️ The key bytes [`Self::next_write`] hands over, `0` when nothing is queued.
    pub fn next_write_bytes(&self) -> usize {
        self.queue.first().map_or(0, |write| write.key.capacity())
    }

    /// 📬️ The next queued write together with the dictionary it extends.
    pub fn next_write(&mut self) -> Option<(Slot, Dictionary, String, Item)> {
        if self.queue.is_empty() {
            return None;
        }
        let Write { slot, key, item } = self.queue.remove(0);
        let item = match item {
            Item::Built(built) => Item::Owned(Value::Dictionary(self.slot(built).clone())),
            item => item,
        };
        let base = std::mem::replace(self.slot(slot), Dictionary::new());
        Some((slot, base, key, item))
    }

    /// 📮️ Returns the extended dictionary to its place.
    pub fn written(&mut self, slot: Slot, dictionary: Dictionary) {
        *self.slot(slot) = dictionary;
    }

    /// 🗑️ A dictionary the program no longer reads.
    pub fn next_trash(&mut self) -> Option<Dictionary> {
        self.trash.pop()
    }

    /// 🗑️ The channels of a finished body.
    pub fn take_child(&mut self) -> Option<EvalChannels> {
        if self.phase == Phase::Collect { None } else { self.child.take() }
    }

    /// 📤️ Moves the answer out after [`Next::Done`].
    pub fn take_result(&mut self) -> Dictionary {
        std::mem::replace(&mut self.result, Dictionary::new())
    }

    /// 🧹️ Releases every dictionary of a finished invocation at a cold boundary.
    pub fn retire_cold(self) {
        let Self { input, body, index, result, state, columns, levels, trash, child, queue, .. } = self;
        for dictionary in [input, body, index, result, state].into_iter().chain(columns).chain(trash) {
            dictionary.retire_cold();
        }
        for level in levels {
            level.input.retire_cold();
            for dictionary in level.columns {
                dictionary.retire_cold();
            }
        }
        if let Some(channels) = child {
            channels.retire_cold();
        }
        for write in queue {
            if let Item::Owned(Value::Dictionary(dictionary)) = write.item {
                dictionary.retire_cold();
            }
        }
    }

    fn put(&mut self, slot: Slot, key: impl Into<String>, item: Item) {
        self.queue.push(Write { slot, key: key.into(), item });
    }

    fn fail(&mut self, message: String, fault: Option<Dictionary>) {
        for write in self.queue.drain(..) {
            if let Item::Owned(Value::Dictionary(dictionary)) = write.item {
                self.trash.push(dictionary);
            }
        }
        let result = std::mem::replace(&mut self.result, Dictionary::new());
        if !result.is_empty() {
            self.trash.push(result);
        }
        self.put(Slot::Result, "error", atom(bounded_message(message)));
        if let Some(fault) = fault {
            self.put(Slot::Result, FAULT_KEY, Item::Owned(Value::Dictionary(fault)));
        }
        self.phase = Phase::Finish;
    }

    fn place(&self) -> String {
        let row = |mode: Mode, row: usize| if mode == Mode::Repeat { format!("round {}: ", row + 1) } else { format!("item {row}: ") };
        match self.mode {
            Mode::Once => String::new(),
            Mode::Each => self.levels.iter().map(|level| row(Mode::Each, level.row)).collect(),
            mode => row(mode, self.row),
        }
    }

    fn fail_here(&mut self, message: &str, cause: Option<Value>) {
        let rows: Vec<(&str, &str, usize)> = match self.mode {
            Mode::Once => Vec::new(),
            Mode::Each => self.levels.iter().map(|level| ("item", "index", level.row)).collect(),
            Mode::Repeat => vec![("round", "round", self.row + 1)],
            Mode::Filter | Mode::Fold => vec![("item", "index", self.row)],
        };
        let worded = rows.iter().rev().fold(cause, |inner, (code, name, row)| Some(Value::Dictionary(caused(fault(code, &[(*name, &row.to_string())]), message, inner))));
        let worded = match worded {
            Some(Value::Dictionary(worded)) => Some(worded),
            _ => None,
        };
        let message = format!("{}{message}", self.place());
        self.fail(message, worded);
    }

    fn fail_own(&mut self, message: &str, own: Dictionary) {
        self.fail_here(message, Some(Value::Dictionary(own)));
    }

    fn reset(&mut self) {
        for slot in [Slot::Body, Slot::Index] {
            let dictionary = std::mem::replace(self.slot(slot), Dictionary::new());
            if !dictionary.is_empty() {
                self.trash.push(dictionary);
            }
        }
    }

    fn forward(&mut self, slot: Slot, from_input: bool, key: &str) {
        let source = if from_input { &self.input } else { &self.state };
        if let Some(item) = shared(source, key) {
            self.put(slot, key, item);
        }
    }

    /// ⏭️ Takes the next decision; queued writes must have been applied.
    pub fn advance(&mut self) -> Next {
        match self.phase {
            Phase::Start => self.start(),
            Phase::Open => self.open(),
            Phase::Row => return self.row(),
            Phase::Check => self.check(),
            Phase::Pop => {
                if let Some(level) = self.levels.pop() {
                    self.trash.push(level.input);
                    self.trash.extend(level.columns);
                }
                if let Some(level) = self.levels.last_mut() {
                    level.row += 1;
                }
                self.phase = if self.levels.is_empty() { Phase::Finish } else { Phase::Row };
            }
            Phase::Run => {
                self.phase = Phase::Collect;
                self.runs += 1;
                return Next::Run;
            }
            Phase::Collect => unreachable!("a running body answers through `collect`"),
            Phase::Finish => return if self.parked { Next::Parked } else { Next::Done },
            Phase::Parked => return Next::Parked,
        }
        Next::Continue
    }

    fn start(&mut self) {
        let tree = self.tree().get();
        if let Some(when) = self.input.get("when") {
            let Some(when) = boolean(when) else { return self.fail("`when` expects a boolean".into(), Some(fault("whenBoolean", &[]))) };
            if !when {
                for name in result_names(tree, self.mode) {
                    if let Some(item) = shared(&self.input, "otherwise") {
                        self.put(Slot::Result, name, item);
                    }
                }
                self.phase = Phase::Finish;
                return;
            }
        }
        match self.mode {
            Mode::Once => {
                for neuron in inputs(tree) {
                    self.forward(Slot::Body, true, channel_name(neuron));
                }
                self.phase = Phase::Run;
            }
            Mode::Each => {
                self.levels.push(Level { input: self.input.clone(), columns: Vec::new(), rows: 0, row: 0 });
                self.phase = Phase::Open;
            }
            Mode::Filter | Mode::Fold => {
                if self.mode == Mode::Fold {
                    if self.input.get("state").is_none() {
                        return self.fail("missing input `state`".into(), Some(fault("missingInput", &[("port", "state")])));
                    }
                    self.forward(Slot::State, true, "state");
                }
                let Some(items) = self.input.get("items") else { return self.fail("missing input `items`".into(), Some(fault("missingInput", &[("port", "items")]))) };
                let Some(items) = list_of(Some(items)) else { return self.fail("`items` expects a list".into(), Some(fault("itemsList", &[]))) };
                self.rows = item_count(items);
                if self.rows > MAXIMUM_MAPPED_ITEMS {
                    return self.fail(format!("a node maps at most {MAXIMUM_MAPPED_ITEMS} items"), Some(fault("mappedItems", &[("maximum", &MAXIMUM_MAPPED_ITEMS.to_string())])));
                }
                for column in 0..if self.mode == Mode::Filter { 2 } else { 1 } {
                    self.columns.push(Dictionary::new());
                    self.put(Slot::Column(column), SCHEMA_KEY, atom("list"));
                }
                self.phase = Phase::Row;
            }
            Mode::Repeat => {
                for neuron in inputs(tree) {
                    self.forward(Slot::State, true, channel_name(neuron));
                }
                self.phase = Phase::Row;
            }
        }
    }

    fn open(&mut self) {
        let tree = self.tree().get();
        let depth = self.levels.len() - 1;
        let input = &self.levels[depth].input;
        let rows = if inputs(tree).any(|neuron| mapped(neuron, input).is_some()) {
            broadcast_rows(inputs(tree).filter_map(|neuron| mapped(neuron, input)).map(item_count))
        } else {
            1
        };
        if rows > MAXIMUM_MAPPED_ITEMS || self.runs + rows > MAXIMUM_MAPPED_ITEMS {
            self.levels[depth].row = 0;
            return self.fail(format!("a node maps at most {MAXIMUM_MAPPED_ITEMS} items"), Some(fault("mappedItems", &[("maximum", &MAXIMUM_MAPPED_ITEMS.to_string())])));
        }
        self.levels[depth].rows = rows;
        for column in 0..outputs(tree).count() {
            self.levels[depth].columns.push(Dictionary::new());
            self.put(Slot::Level(depth, column), SCHEMA_KEY, atom("list"));
        }
        self.phase = Phase::Row;
    }

    fn row(&mut self) -> Next {
        let tree = self.tree().get();
        if self.mode == Mode::Each {
            let depth = self.levels.len() - 1;
            let (row, rows) = (self.levels[depth].row, self.levels[depth].rows);
            if row == rows {
                for (column, neuron) in outputs(tree).enumerate() {
                    if depth == 0 {
                        self.put(Slot::Result, channel_name(neuron), Item::Built(Slot::Level(0, column)));
                    } else {
                        let parent = self.levels[depth - 1].row.to_string();
                        self.put(Slot::Level(depth - 1, column), parent, Item::Built(Slot::Level(depth, column)));
                    }
                }
                self.phase = Phase::Pop;
                return Next::Continue;
            }
            self.reset();
            for neuron in inputs(tree) {
                let name = channel_name(neuron);
                let input = &self.levels[depth].input;
                let item = match mapped(neuron, input) {
                    Some(list) => shared(list, &broadcast_item(item_count(list), row).to_string()),
                    None => shared(input, name),
                };
                if let Some(item) = item {
                    self.put(Slot::Body, name, item);
                }
            }
            self.phase = Phase::Check;
            return Next::Continue;
        }
        if self.mode == Mode::Repeat {
            self.reset();
            for neuron in inputs(tree) {
                self.forward(Slot::Body, false, channel_name(neuron));
            }
            self.phase = Phase::Run;
            return Next::Continue;
        }
        if self.row == self.rows {
            if self.parked {
                self.phase = Phase::Parked;
                return Next::Parked;
            }
            if self.mode == Mode::Filter {
                self.put(Slot::Result, "kept", Item::Built(Slot::Column(0)));
                self.put(Slot::Result, "rejected", Item::Built(Slot::Column(1)));
            } else {
                self.forward(Slot::Result, false, "state");
                self.put(Slot::Result, "history", Item::Built(Slot::Column(0)));
            }
            self.phase = Phase::Finish;
            return Next::Continue;
        }
        self.reset();
        for neuron in inputs(tree) {
            let name = channel_name(neuron);
            if !matches!(name, "item" | "index" | "items") && !(self.mode == Mode::Fold && name == "state") {
                self.forward(Slot::Body, true, name);
            }
        }
        if self.mode == Mode::Fold {
            self.forward(Slot::Body, false, "state");
        }
        let row = self.row;
        if let Some(item) = list_of(self.input.get("items")).and_then(|items| shared(items, &row.to_string())) {
            self.put(Slot::Body, "item", item);
        }
        self.put(Slot::Index, SCHEMA_KEY, atom("number"));
        self.put(Slot::Index, "value", Item::Owned(Value::Atom(Atom::Integer(row as i64))));
        self.put(Slot::Body, "index", Item::Built(Slot::Index));
        self.phase = Phase::Run;
        Next::Continue
    }

    fn check(&mut self) {
        let tree = self.tree().get();
        if !inputs(tree).any(|neuron| mapped(neuron, &self.body).is_some()) {
            self.phase = Phase::Run;
        } else if self.levels.len() >= MAXIMUM_MAPPED_DEPTH {
            self.fail_own(&format!("lists are mapped at most {MAXIMUM_MAPPED_DEPTH} levels deep"), fault("mappedDepth", &[("maximum", &MAXIMUM_MAPPED_DEPTH.to_string())]));
        } else {
            self.levels.push(Level { input: self.body.clone(), columns: Vec::new(), rows: 0, row: 0 });
            self.phase = Phase::Open;
        }
    }

    fn step_row(&mut self) {
        match self.levels.last_mut() {
            Some(level) => level.row += 1,
            None => self.row += 1,
        }
        self.phase = Phase::Row;
    }

    /// 📨️ Reads the answer of the body that ran; `parked` says that part of it waits for an extension.
    pub fn collect(&mut self, channels: EvalChannels, parked: bool) {
        self.child = Some(channels);
        if parked {
            self.parked = true;
            match self.mode {
                Mode::Each | Mode::Filter => self.step_row(),
                _ => self.phase = Phase::Parked,
            }
            return;
        }
        let tree = self.tree().get();
        let channels = self.child.take().expect("the finished body was just stored");
        let answers = read_outputs(tree, &channels);
        self.child = Some(channels);
        let mut answers = match answers {
            Ok(answers) => answers,
            Err(Refused::Failed(output)) if self.mode == Mode::Once || is_disabled_answer(&output) => {
                self.trash.push(std::mem::replace(&mut self.result, output));
                self.phase = Phase::Finish;
                return;
            }
            Err(Refused::Failed(output)) => {
                let message = failure_of(&output).unwrap_or_default().to_string();
                let cause = output.get(FAULT_KEY).cloned();
                self.trash.push(output);
                return self.fail_here(&message, cause);
            }
            Err(Refused::Missing(name)) => return self.fail_own(&format!("missing output `{name}`"), fault("missingOutput", &[("port", name)])),
        };
        let flag = |answers: &[(&str, Item)], wanted: &str| {
            answers.iter().find(|(name, _)| *name == wanted).and_then(|(_, item)| match item {
                Item::Owned(value) => boolean(value),
                Item::Shared(value) => boolean(value),
                Item::Built(_) => None,
            })
        };
        match self.mode {
            Mode::Once => {
                for (name, item) in answers {
                    self.put(Slot::Result, name, item);
                }
                self.phase = Phase::Finish;
            }
            Mode::Each => {
                let depth = self.levels.len() - 1;
                let row = self.levels[depth].row.to_string();
                for (column, (_, item)) in answers.into_iter().enumerate() {
                    self.put(Slot::Level(depth, column), row.clone(), item);
                }
                self.step_row();
            }
            Mode::Filter => {
                let Some(keep) = flag(&answers, "keep") else { return self.fail_own("`keep` expects a boolean", fault("keepBoolean", &[])) };
                let (column, position) = if keep { (0, &mut self.kept) } else { (1, &mut self.rejected) };
                let key = position.to_string();
                *position += 1;
                let row = self.row.to_string();
                if let Some(item) = list_of(self.input.get("items")).and_then(|items| shared(items, &row)) {
                    self.put(Slot::Column(column), key, item);
                }
                self.step_row();
            }
            Mode::Fold => {
                let Some(position) = answers.iter().position(|(name, _)| *name == "state") else { return self.fail_own("missing output `state`", fault("stateMissing", &[])) };
                let item = answers.swap_remove(position).1;
                let row = self.row.to_string();
                let copy = match &item {
                    Item::Owned(value) => Item::Owned(value.clone()),
                    Item::Shared(value) => Item::Shared(value.clone()),
                    Item::Built(slot) => Item::Built(*slot),
                };
                self.put(Slot::State, "state", item);
                self.put(Slot::Column(0), row, copy);
                self.step_row();
            }
            Mode::Repeat => {
                let counted = !outputs(tree).any(|output| channel_name(output) == "again");
                let asked = if counted { Some(self.row + 1 < self.rows) } else { flag(&answers, "again") };
                let Some(again) = asked else { return self.fail_own("`again` expects a boolean", fault("againBoolean", &[])) };
                if !again {
                    for (name, item) in answers.into_iter().filter(|(name, _)| *name != "again") {
                        self.put(Slot::Result, name, item);
                    }
                    self.phase = Phase::Finish;
                } else if self.row + 1 >= self.rows {
                    self.fail(format!("repeat did not finish within {} rounds", self.rows), Some(fault("roundLimit", &[("maximum", &self.rows.to_string())])));
                } else {
                    for (name, item) in answers.into_iter().filter(|(name, _)| input_named(tree, name).is_some()) {
                        self.put(Slot::State, name, item);
                    }
                    self.step_row();
                }
            }
        }
    }
}

enum Refused<'a> { Failed(Dictionary), Missing(&'a str) }

fn read_outputs<'a>(tree: &'a Tree, channels: &EvalChannels) -> Result<Vec<(&'a str, Item)>, Refused<'a>> {
    let mut answers = Vec::new();
    for neuron in outputs(tree) {
        let name = channel_name(neuron);
        if let Some(output) = channels.outputs.get(&neuron.id).filter(|output| failure_of(output).is_some()) {
            return Err(Refused::Failed(output.clone()));
        }
        let item = channels.inputs.get(&neuron.id).and_then(|input| match input.len() {
            0 => None,
            1 => input.value_shared_at_rank(0).map(Item::Shared),
            _ => Some(Item::Owned(Value::Dictionary(input.clone()))),
        });
        answers.push((name, item.ok_or_else(|| Refused::Missing(boundary_label(neuron)))?));
    }
    Ok(answers)
}
