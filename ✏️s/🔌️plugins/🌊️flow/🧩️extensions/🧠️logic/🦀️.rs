//! 🔀️ Flow logic module: comparing, combining, choosing and inspecting values.
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

#[path = "⏱️retained/🦀️.rs"]
mod retained;

use flow_extension_sdk::authoring::{atom_of, boolean, list, number, outputs, read_boolean, read_integer, read_number, read_text, text};
use flow_extension_sdk::immediate_operator;
use neural_engine::{Atom, Cardinality, ChannelSpec, Dictionary, EvalError, Operator, OperatorImpl, OperatorInfo, Registry, Value, VariadicSpec};
use retained::{scan_operator, Scan};

const EMPTY: &str = "empty";
const SLOTS: &str = "items";

// #region 🔖️Values
fn invalid(message: impl Into<String>) -> EvalError {
    EvalError::InvalidInput(message.into())
}

/// 🕳️ The explicit empty value, the answer of a closed gate and of a choice that has nothing to give.
fn empty_value() -> Value {
    Value::Dictionary(Dictionary::with_schema(EMPTY))
}

fn pass(value: Option<&Value>) -> Value {
    match value {
        Some(value) if !value.is_null() => value.clone(),
        _ => empty_value(),
    }
}

/// 🏷️ The value schema of a value as it travels on a wire, bare atoms included.
fn kind_of(value: Option<&Value>) -> &str {
    match value {
        None | Some(Value::Atom(Atom::Null)) => EMPTY,
        Some(Value::Atom(Atom::Boolean(_))) => "boolean",
        Some(Value::Atom(Atom::Integer(_) | Atom::Decimal(_))) => "number",
        Some(Value::Atom(Atom::String(_))) => "text",
        Some(Value::Dictionary(dictionary)) => dictionary.schema().unwrap_or("dictionary"),
    }
}

fn is_error(value: Option<&Value>) -> bool {
    kind_of(value) == "error"
}

fn entry_count(dictionary: &Dictionary) -> usize {
    dictionary.len() - usize::from(dictionary.schema().is_some())
}

/// 🫙️ Nothing at all, or a text, list or dictionary without content.
fn is_empty(value: Option<&Value>) -> bool {
    match kind_of(value) {
        EMPTY => true,
        "text" => value.and_then(atom_of).and_then(Atom::as_str) == Some(""),
        "list" | "dictionary" => value.and_then(Value::as_dictionary).is_some_and(|dictionary| entry_count(dictionary) == 0),
        _ => false,
    }
}

/// 🎰️ The wired values of a variadic node in port order.
fn slots(input: &Dictionary) -> Vec<&Value> {
    let Some(slots) = input.get(SLOTS).and_then(Value::as_dictionary) else { return Vec::new() };
    let mut items: Vec<(usize, &Value)> = slots.iter().filter_map(|(key, value)| Some((key.parse().ok()?, value))).collect();
    items.sort_unstable_by_key(|(port, _)| *port);
    items.into_iter().map(|(_, value)| value).collect()
}

fn count_slots(input: &Dictionary) -> Result<(usize, usize), EvalError> {
    let values = slots(input);
    let mut yes = 0;
    for value in &values {
        yes += usize::from(atom_of(value).and_then(Atom::as_bool).ok_or_else(|| invalid("items expects booleans"))?);
    }
    Ok((yes, values.len()))
}

/// 🗝️ The dictionary key a text, number or boolean stands for.
fn key_of(input: &Dictionary) -> Result<String, EvalError> {
    let value = input.get("key").filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput("key".into()))?;
    match atom_of(value) {
        Some(Atom::String(text)) => Ok(text.clone()),
        Some(Atom::Boolean(flag)) => Ok(flag.to_string()),
        Some(Atom::Integer(integer)) => Ok(integer.to_string()),
        Some(Atom::Decimal(decimal)) => Ok((decimal + 0.0).to_string()),
        _ => Err(invalid("key expects a text, number or boolean")),
    }
}

/// ✉️ Puts a bare atom stored in a dictionary back into its value schema.
fn wired(value: Option<&Value>) -> Value {
    match value {
        Some(Value::Atom(Atom::Boolean(flag))) => boolean(*flag),
        Some(Value::Atom(Atom::String(string))) => text(string.clone()),
        Some(Value::Atom(atom @ (Atom::Integer(_) | Atom::Decimal(_)))) => Value::Dictionary(Dictionary::with_schema("number").insert("value", Value::Atom(atom.clone()))),
        other => pass(other),
    }
}

fn truth(value: bool) -> Result<Dictionary, EvalError> {
    Ok(outputs([("boolean", boolean(value))]))
}

fn result(value: Value) -> Result<Dictionary, EvalError> {
    Ok(outputs([("result", value)]))
}

fn compare_numbers(input: &Dictionary, holds: fn(f64, f64) -> bool) -> Result<Dictionary, EvalError> {
    truth(holds(read_number(input, "a")?, read_number(input, "b")?))
}

fn combine_booleans(input: &Dictionary, holds: fn(bool, bool) -> bool) -> Result<Dictionary, EvalError> {
    truth(holds(read_boolean(input, "a")?, read_boolean(input, "b")?))
}

fn kind_is(input: &Dictionary, kind: &str) -> Result<Dictionary, EvalError> {
    truth(kind_of(input.get("value")) == kind)
}
// #endregion 🔖️Values

// #region 🔖️Compare
immediate_operator!(
    /// 📈️ True when a is greater than b.
    Greater, |input| compare_numbers(input, |a, b| a > b)
);
immediate_operator!(
    /// 📉️ True when a is less than b.
    Less, |input| compare_numbers(input, |a, b| a < b)
);
immediate_operator!(
    /// ⏫️ True when a is greater than or equal to b.
    GreaterOrEqual, |input| compare_numbers(input, |a, b| a >= b)
);
immediate_operator!(
    /// ⏬️ True when a is less than or equal to b.
    LessOrEqual, |input| compare_numbers(input, |a, b| a <= b)
);
immediate_operator!(
    /// ↔️ True when a number lies between two limits.
    Between, |input| {
        let (value, low, high) = (read_number(input, "value")?, read_number(input, "low")?, read_number(input, "high")?);
        let inclusive = read_boolean(input, "inclusive")?;
        if low > high {
            return Err(invalid("low is greater than high"));
        }
        truth(if inclusive { low <= value && value <= high } else { low < value && value < high })
    }
);
// #endregion 🔖️Compare

// #region 🔖️Combine
immediate_operator!(
    /// 🔄️ Inverts a boolean.
    Not, |input| Ok(outputs([("booleanOut", boolean(!read_boolean(input, "boolean")?))]))
);
immediate_operator!(
    /// 🤝️ True when every wired value is true.
    And, |input| {
        let (yes, total) = count_slots(input)?;
        truth(yes == total)
    }
);
immediate_operator!(
    /// 🙋️ True when at least one wired value is true.
    Or, |input| truth(count_slots(input)?.0 > 0)
);
immediate_operator!(
    /// ☯️ True when an odd number of wired values is true.
    Xor, |input| truth(count_slots(input)?.0 % 2 == 1)
);
immediate_operator!(
    /// 🚳️ False only when both are true.
    Nand, |input| combine_booleans(input, |a, b| !(a && b))
);
immediate_operator!(
    /// 🚭️ True only when both are false.
    Nor, |input| combine_booleans(input, |a, b| !(a || b))
);
immediate_operator!(
    /// ➡️ False only when a holds and b does not.
    Implies, |input| combine_booleans(input, |a, b| !a || b)
);
// #endregion 🔖️Combine

// #region 🔖️Choose
immediate_operator!(
    /// 🔀️ Takes one of two values by a condition.
    Select, |input| {
        let chosen = if read_boolean(input, "condition")? { "whenTrue" } else { "whenFalse" };
        result(pass(input.get(chosen)))
    }
);
immediate_operator!(
    /// 🎛️ Takes the case at a zero-based index, else the default.
    Switch, |input| {
        let index = read_integer(input, "index")?;
        let cases = input.get("cases").and_then(Value::as_dictionary).filter(|cases| cases.schema() == Some("list")).ok_or_else(|| invalid("cases expects a list"))?;
        let case = usize::try_from(index).ok().and_then(|index| cases.get(&index.to_string()));
        result(pass(case.or_else(|| input.get("default"))))
    }
);
immediate_operator!(
    /// 🎯️ Takes the dictionary entry of a key, else the default.
    Match, |input| {
        let key = key_of(input)?;
        let cases = input.get("dictionary").and_then(Value::as_dictionary).filter(|cases| !matches!(cases.schema(), Some("list" | "number" | "text" | "boolean"))).ok_or_else(|| invalid("dictionary expects a dictionary"))?;
        let entry = (key != "$schema").then(|| cases.get(&key)).flatten();
        result(match entry {
            Some(entry) => wired(Some(entry)),
            None => pass(input.get("default")),
        })
    }
);
immediate_operator!(
    /// 🥇️ Takes the first wired value that is not empty.
    Coalesce, |input| result(pass(slots(input).into_iter().find(|value| !is_empty(Some(value)))))
);
immediate_operator!(
    /// 🚪️ Passes a value while open, else yields the empty value.
    Gate, |input| {
        let open = read_boolean(input, "open")?;
        result(pass(input.get("value").filter(|_| open)))
    }
);
immediate_operator!(
    /// 🚨️ Passes a value only while a condition holds, else stops with a message.
    Assert, |input| {
        if !read_boolean(input, "condition")? {
            let message = read_text(input, "message")?;
            return Err(invalid(if message.is_empty() { "assertion failed" } else { message }));
        }
        result(pass(input.get("value")))
    }
);
// #endregion 🔖️Choose

// #region 🔖️Recover
immediate_operator!(
    /// 🛟️ Takes the value, or the fallback when the value's source failed.
    Try, |input| result(pass(input.get(if is_error(input.get("value")) { "fallback" } else { "value" })))
);
immediate_operator!(
    /// ❗️ True when the value's source failed.
    IsError, |input| truth(is_error(input.get("value")))
);
immediate_operator!(
    /// 💬️ The message of the failure behind the value, empty when there is none.
    ErrorMessage, |input| {
        let failure = input.get("value").filter(|value| is_error(Some(value))).and_then(Value::as_dictionary);
        let message = failure.and_then(|failure| failure.get("message")).and_then(Value::as_atom).and_then(Atom::as_str).unwrap_or_default();
        Ok(outputs([("message", text(message))]))
    }
);
// #endregion 🔖️Recover

// #region 🔖️Inspect
immediate_operator!(
    /// 🫙️ True when there is no content.
    IsEmpty, |input| truth(is_empty(input.get("value")))
);
immediate_operator!(
    /// 🔢️ True for a number.
    IsNumber, |input| kind_is(input, "number")
);
immediate_operator!(
    /// 🔤️ True for a text.
    IsText, |input| kind_is(input, "text")
);
immediate_operator!(
    /// ☑️ True for a boolean.
    IsBoolean, |input| kind_is(input, "boolean")
);
immediate_operator!(
    /// 📃️ True for a list.
    IsList, |input| kind_is(input, "list")
);
immediate_operator!(
    /// 📖️ True for a plain dictionary.
    IsDictionary, |input| kind_is(input, "dictionary")
);
immediate_operator!(
    /// 🧬️ True when a value carries the named schema.
    HasSchema, |input| {
        let schema = read_text(input, "schema")?;
        truth(kind_of(input.get("value")) == schema)
    }
);
immediate_operator!(
    /// 🏷️ Names the schema of a value.
    TypeOf, |input| Ok(outputs([("type", text(kind_of(input.get("value"))))]))
);
// #endregion 🔖️Inspect

// #region 🔖️Channels
fn channel(names: [&str; 4], types: &[&str]) -> ChannelSpec {
    let [code, abbreviation, name, full_name] = names;
    ChannelSpec::named(code, abbreviation, name, full_name).with_value_types(types)
}

fn number_input(names: [&str; 4], default: f64) -> ChannelSpec {
    channel(names, &["number"]).with_default(number(default).expect("channel defaults are finite"))
}

fn boolean_input(names: [&str; 4], default: bool) -> ChannelSpec {
    channel(names, &["boolean"]).with_default(boolean(default))
}

fn text_input(names: [&str; 4]) -> ChannelSpec {
    channel(names, &["text"]).with_default(text(""))
}

/// 🌈️ An optional input of any schema that receives its value whole, lists included.
fn any_input(names: [&str; 4]) -> ChannelSpec {
    channel(names, &[]).with_cardinality(Cardinality::ZeroOrOne)
}

/// 🪤️ An optional input of any schema that also receives the failure of its source.
fn caught_input(names: [&str; 4]) -> ChannelSpec {
    any_input(names).accepting_errors()
}

fn list_input(names: [&str; 4]) -> ChannelSpec {
    channel(names, &["list"]).with_cardinality(Cardinality::ZeroOrMore).with_default(list([]))
}

fn boolean_output() -> ChannelSpec {
    channel(["B", "Bool", "boolean", "Boolean"], &["boolean"])
}

fn result_output() -> ChannelSpec {
    channel(["R", "Res", "result", "Result"], &[])
}

fn numbers() -> Vec<ChannelSpec> {
    vec![number_input(["A", "a", "a", "A"], 0.0), number_input(["B", "b", "b", "B"], 0.0)]
}

fn booleans() -> Vec<ChannelSpec> {
    vec![boolean_input(["A", "a", "a", "A"], false), boolean_input(["B", "b", "b", "B"], false)]
}

fn compared() -> Vec<ChannelSpec> {
    vec![any_input(["A", "a", "a", "A"]), any_input(["B", "b", "b", "B"]), number_input(["T", "tol", "tolerance", "Tolerance"], 0.0)]
}

fn inspected() -> Vec<ChannelSpec> {
    vec![any_input(["V", "val", "value", "Value"])]
}

fn booleans_list() -> Vec<ChannelSpec> {
    vec![list_input(["L", "list", "list", "List"])]
}
// #endregion 🔖️Channels

// #region 🔖️Registry
struct Entry {
    id: &'static str,
    group: &'static str,
    name: &'static str,
    abbreviation: &'static str,
    icon: &'static str,
    summary: &'static str,
}

const fn entry(group: &'static str, id: &'static str, name: &'static str, abbreviation: &'static str, icon: &'static str, summary: &'static str) -> Entry {
    Entry { id, group, name, abbreviation, icon, summary }
}

fn add(registry: &mut Registry, entry: Entry, inputs: Vec<ChannelSpec>, output: ChannelSpec, operator: impl Operator + 'static) {
    add_node(registry, entry, inputs, None, output, Box::new(operator));
}

fn add_variadic(registry: &mut Registry, entry: Entry, output: ChannelSpec, operator: impl Operator + 'static) {
    add_node(registry, entry, Vec::new(), Some(VariadicSpec { slot_key: SLOTS.into(), min: 2, max: None }), output, Box::new(operator));
}

fn add_node(registry: &mut Registry, entry: Entry, inputs: Vec<ChannelSpec>, variadic_input: Option<VariadicSpec>, output: ChannelSpec, operator: Box<dyn Operator>) {
    let produces: Vec<String> = output.value_types.clone();
    let produces: Vec<&str> = produces.iter().map(String::as_str).collect();
    let info = OperatorInfo {
        id: entry.id.into(),
        extension: "logic".into(),
        name: entry.name.into(),
        abbreviation: entry.abbreviation.into(),
        icon: format!("emoji:{}", entry.icon),
        summary: entry.summary.into(),
        inputs,
        outputs: vec![output],
        variadic_input,
        group: vec![entry.group.into()],
        ..Default::default()
    };
    registry.register_operator(info, vec![OperatorImpl { schemas: Vec::new(), operator }], &produces);
}

/// 📦️ Registers all logic operators.
pub fn register(registry: &mut Registry) {
    add(registry, entry("Compare", "logic.greater", "Greater", "Gtr", "🐘️", "True when a is greater than b"), numbers(), boolean_output(), Greater);
    add(registry, entry("Compare", "logic.less", "Less", "Less", "🐭️", "True when a is less than b"), numbers(), boolean_output(), Less);
    add(registry, entry("Compare", "logic.greaterOrEqual", "Greater Or Equal", "GtEq", "🦒️", "True when a is at least b"), numbers(), boolean_output(), GreaterOrEqual);
    add(registry, entry("Compare", "logic.lessOrEqual", "Less Or Equal", "LtEq", "🐜️", "True when a is at most b"), numbers(), boolean_output(), LessOrEqual);
    add(registry, entry("Compare", "logic.equal", "Equal", "Eq", "🟰️", "True when two values are equal all the way down"), compared(), boolean_output(), scan_operator(Scan::Equal));
    add(registry, entry("Compare", "logic.notEqual", "Not Equal", "Neq", "⛔️", "True when two values differ anywhere"), compared(), boolean_output(), scan_operator(Scan::NotEqual));
    let limits = vec![number_input(["V", "val", "value", "Value"], 0.0), number_input(["L", "low", "low", "Low"], 0.0), number_input(["H", "high", "high", "High"], 1.0), boolean_input(["I", "incl", "inclusive", "Inclusive"], true)];
    add(registry, entry("Compare", "logic.between", "Between", "Btw", "↔️", "True when a number lies between low and high"), limits, boolean_output(), Between);

    let negated = channel(["N", "Not", "booleanOut", "Negated"], &["boolean"]);
    add(registry, entry("Combine", "logic.not", "Not", "Not", "🙃️", "Inverts a boolean"), vec![boolean_input(["B", "bool", "boolean", "Boolean"], false)], negated, Not);
    add_variadic(registry, entry("Combine", "logic.and", "And", "And", "🤝️", "True when every value is true"), boolean_output(), And);
    add_variadic(registry, entry("Combine", "logic.or", "Or", "Or", "🙋️", "True when at least one value is true"), boolean_output(), Or);
    add_variadic(registry, entry("Combine", "logic.xor", "Exclusive Or", "Xor", "☯️", "True when an odd number of values is true"), boolean_output(), Xor);
    add(registry, entry("Combine", "logic.nand", "Not And", "Nand", "💔️", "False only when a and b are both true"), booleans(), boolean_output(), Nand);
    add(registry, entry("Combine", "logic.nor", "Not Or", "Nor", "🔕️", "True only when a and b are both false"), booleans(), boolean_output(), Nor);
    add(registry, entry("Combine", "logic.implies", "Implies", "Impl", "➡️", "False only when a is true and b is false"), booleans(), boolean_output(), Implies);
    add(registry, entry("Combine", "logic.all", "All", "All", "💯️", "True when every item of a list is true"), booleans_list(), boolean_output(), scan_operator(Scan::All));
    add(registry, entry("Combine", "logic.any", "Any", "Any", "☝️", "True when some item of a list is true"), booleans_list(), boolean_output(), scan_operator(Scan::Any));
    add(registry, entry("Combine", "logic.none", "None", "None", "🚫️", "True when no item of a list is true"), booleans_list(), boolean_output(), scan_operator(Scan::None));
    add(registry, entry("Combine", "logic.countTrue", "Count True", "CntT", "🧮️", "Counts the true items of a list"), booleans_list(), channel(["C", "Cnt", "count", "Count"], &["number"]), scan_operator(Scan::CountTrue));
    add(registry, entry("Combine", "logic.firstTrue", "First True", "1stT", "🔎️", "Index of the first true item, -1 when none"), booleans_list(), channel(["I", "idx", "index", "Index"], &["number"]), scan_operator(Scan::FirstTrue));

    let choice = vec![boolean_input(["C", "cond", "condition", "Condition"], false), any_input(["T", "then", "whenTrue", "When True"]), any_input(["F", "else", "whenFalse", "When False"])];
    add(registry, entry("Choose", "logic.select", "Select", "Sel", "🔀️", "Takes one of two values by a condition"), choice, result_output(), Select);
    let cases = vec![number_input(["I", "idx", "index", "Index"], 0.0), list_input(["C", "case", "cases", "Cases"]), any_input(["D", "def", "default", "Default"])];
    add(registry, entry("Choose", "logic.switch", "Switch", "Swch", "🎛️", "Takes the case at an index, else the default"), cases, result_output(), Switch);
    let table = channel(["D", "dict", "dictionary", "Dictionary"], &["dictionary"]).with_default(Value::Dictionary(Dictionary::with_schema("dictionary")));
    let lookup = vec![channel(["K", "key", "key", "Key"], &["text", "number", "boolean"]).with_default(text("")), table, any_input(["E", "else", "default", "Default"])];
    add(registry, entry("Choose", "logic.match", "Match", "Mtch", "🎯️", "Takes the entry of a key, else the default"), lookup, result_output(), Match);
    add_variadic(registry, entry("Choose", "logic.coalesce", "Coalesce", "Coal", "🥇️", "Takes the first value that is not empty"), result_output(), Coalesce);
    let gated = vec![any_input(["V", "val", "value", "Value"]), boolean_input(["O", "open", "open", "Open"], true)];
    add(registry, entry("Choose", "logic.gate", "Gate", "Gate", "🚪️", "Passes a value while open, else yields empty"), gated, result_output(), Gate);
    let checked = vec![any_input(["V", "val", "value", "Value"]), boolean_input(["C", "cond", "condition", "Condition"], true), text_input(["M", "msg", "message", "Message"])];
    add(registry, entry("Choose", "logic.assert", "Assert", "Asrt", "🚨️", "Passes a value only while a condition holds"), checked, result_output(), Assert);

    let attempted = vec![caught_input(["V", "val", "value", "Value"]), any_input(["F", "else", "fallback", "Fallback"])];
    add(registry, entry("Recover", "logic.try", "Try", "Try", "🛟️", "Takes the value, or the fallback when its source failed"), attempted, result_output(), Try);
    add(registry, entry("Recover", "logic.isError", "Is Error", "Err?", "❗️", "True when the value's source failed"), vec![caught_input(["V", "val", "value", "Value"])], boolean_output(), IsError);
    let message = channel(["M", "msg", "message", "Message"], &["text"]);
    add(registry, entry("Recover", "logic.errorMessage", "Error Message", "Msg", "💬️", "Names why the value's source failed"), vec![caught_input(["V", "val", "value", "Value"])], message, ErrorMessage);

    add(registry, entry("Inspect", "logic.isEmpty", "Is Empty", "Emp?", "🫙️", "True when there is no content"), inspected(), boolean_output(), IsEmpty);
    add(registry, entry("Inspect", "logic.isNumber", "Is Number", "Num?", "🔢️", "True for a number"), inspected(), boolean_output(), IsNumber);
    add(registry, entry("Inspect", "logic.isText", "Is Text", "Txt?", "🔤️", "True for a text"), inspected(), boolean_output(), IsText);
    add(registry, entry("Inspect", "logic.isBoolean", "Is Boolean", "Boo?", "☑️", "True for a boolean"), inspected(), boolean_output(), IsBoolean);
    add(registry, entry("Inspect", "logic.isList", "Is List", "Lst?", "📃️", "True for a list"), inspected(), boolean_output(), IsList);
    add(registry, entry("Inspect", "logic.isDictionary", "Is Dictionary", "Dct?", "📖️", "True for a plain dictionary"), inspected(), boolean_output(), IsDictionary);
    let schema = vec![any_input(["V", "val", "value", "Value"]), text_input(["S", "sch", "schema", "Schema"])];
    add(registry, entry("Inspect", "logic.hasSchema", "Has Schema", "Sch?", "🧬️", "True when a value has the named schema"), schema, boolean_output(), HasSchema);
    add(registry, entry("Inspect", "logic.typeOf", "Type Of", "Type", "🏷️", "Names the schema of a value"), inspected(), channel(["T", "type", "type", "Type"], &["text"]), TypeOf);
    registry.finalize();
}
// #endregion 🔖️Registry

// #region 🔖️Manifest
/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    flow_extension_sdk::extension_manifest(flow_extension_sdk::FlowExtensionDefinition {
        id: "logic",
        name: "Logic",
        version: env!("CARGO_PKG_VERSION"),
        registry: &neural_engine::ColdOwner::new(module_registry()),
        translations_json: include_str!("🌐️translations/🔣️.json"),
        members: flow_extension_sdk::FlowExtensionMembers { templates: templates(), ..Default::default() },
    })
    .expect("the extension's own translations file reads")
}

/// 🧩️ The ready-made graphs this extension offers beside its operators.
fn templates() -> Vec<flow_extension_sdk::FlowTemplate> {
    let step = |id: &str, kind: &str| neural_engine::Neuron::with_kind(id, kind, Dictionary::new());
    vec![flow_extension_sdk::FlowTemplate {
        id: "logic.template.rangeChoice".into(),
        tree: neural_engine::Tree { neurons: vec![step("between", "logic.between"), step("select", "logic.select")], synapses: vec![neural_engine::Synapse { id: "s1".into(), from: "between".into(), to: "select".into(), from_port: "boolean".into(), to_port: "condition".into() }] },
    }]
}

/// 🌊️ Builds an in-process operator registry for this extension.
pub fn module_registry() -> Registry {
    let mut registry = Registry::new();
    register(&mut registry);
    registry
}
// #endregion 🔖️Manifest

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests

// #region 🔖️ExtensionGuest
/// 🧩️ Runtime-installable flow extension bundle for `logic`.
pub mod extension_guest {
    use super::{extension_manifest_json, module_registry};
    use semio_framework::{Fault, FaultCode, FaultOrigin};
    use semio_plugin::{ExecutionMode, ExtensionBundle};

    // 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires
    // a plain sync fn). `.mode`/`.contributes_topic`/`.handler` are still `async fn` in
    // `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's
    // path_scope); bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request.
    // See R9.
    pub fn bundle() -> ExtensionBundle {
        let manifest_json = extension_manifest_json();
        let topic = flow_extension_sdk::flow_extension_topic(&manifest_json);
        let bundle = ExtensionBundle::new("flow-extension-logic", semio_plugin::LocalizedLabel::native("Logic", "Logik"), env!("CARGO_PKG_VERSION")).extends("flow").depends_on("flow", semio_framework::tree_pin!());
        let bundle = bundle.mode(ExecutionMode::Linked);
        let bundle = bundle.contributes_topic(topic.topic, topic.payload);
        bundle.resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate")
    }

    #[cfg(test)]
    include!("🧪️tests/🔬️extension-guest-standalone/🦀️.rs");

}
// #endregion 🔖️ExtensionGuest
