//! 📝️ Flow text module: operators that change, take apart, inspect, search and convert texts.
//! Indices and lengths count user-visible characters (extended grapheme clusters).

/// ✏️ Operators that turn one text into another.
#[path = "✏️change/🦀️.rs"]
mod change;
/// 🔁️ Converters between texts and other forms.
#[path = "🔁️convert/🦀️.rs"]
mod convert;
/// 🎨️ Number formats and templates.
#[path = "🎨️format/🦀️.rs"]
mod format;
/// 🔍️ Questions about a text.
#[path = "🔍️inspect/🦀️.rs"]
mod inspect;
/// 🧩️ Lists of parts.
#[path = "🧩️parts/🦀️.rs"]
mod parts;
/// 🧵️ Regular expressions.
#[path = "🧵️pattern/🦀️.rs"]
mod pattern;
/// 🔤️ User-visible characters.
#[path = "🔤️segments/🦀️.rs"]
mod segments;
/// ⏱️ Execution of the operators.
#[path = "⏱️work/🦀️.rs"]
mod work;

use neural_engine::{Atom, Cardinality, ChannelSpec, Dictionary, OperatorImpl, OperatorInfo, Registry, Value};
use work::{Start, TextOperator};

// #region 🔖️Channels
type Channel = ChannelSpec;

fn channel(code: &str, abbreviation: &str, name: &str, full_name: &str, value_type: &str) -> Channel {
    ChannelSpec::named(code, abbreviation, name, full_name).with_value_types(&[value_type])
}

fn defaulted(channel: Channel, schema: &str, atom: Atom) -> Channel {
    channel.with_default(Value::Dictionary(Dictionary::with_schema(schema).insert("value", Value::Atom(atom))))
}

fn text(code: &str, abbreviation: &str, name: &str, full_name: &str, default: &str) -> Channel {
    defaulted(channel(code, abbreviation, name, full_name, "text"), "text", Atom::String(default.into()))
}

fn number(code: &str, abbreviation: &str, name: &str, full_name: &str, default: i64) -> Channel {
    defaulted(channel(code, abbreviation, name, full_name, "number"), "number", Atom::Integer(default))
}

fn switch(code: &str, abbreviation: &str, name: &str, full_name: &str, default: bool) -> Channel {
    defaulted(channel(code, abbreviation, name, full_name, "boolean"), "boolean", Atom::Boolean(default))
}

fn list(code: &str, abbreviation: &str, name: &str, full_name: &str, item_types: &[&str]) -> Channel {
    channel(code, abbreviation, name, full_name, "list").with_item_types(item_types).with_cardinality(Cardinality::ZeroOrMore)
}

fn subject() -> Channel {
    text("T", "Text", "text", "Text", "")
}

fn result(name: &str) -> Channel {
    channel("R", "Res", name, "Result", "text")
}
// #endregion 🔖️Channels

// #region 🔖️Catalogue
struct Entry {
    id: &'static str,
    name: &'static str,
    abbreviation: &'static str,
    icon: &'static str,
    group: &'static str,
    summary: &'static str,
    start: Start,
    inputs: Vec<Channel>,
    outputs: Vec<Channel>,
}

macro_rules! entry {
    ($id:literal, $name:literal, $abbreviation:literal, $icon:literal, $group:literal, $summary:literal, $start:path, [$($input:expr),+ $(,)?], [$($output:expr),+ $(,)?]) => {
        Entry { id: $id, name: $name, abbreviation: $abbreviation, icon: concat!("emoji:", $icon), group: $group, summary: $summary, start: $start, inputs: vec![$($input),+], outputs: vec![$($output),+] }
    };
}

fn search_inputs() -> [Channel; 3] {
    [subject(), text("S", "Find", "search", "Search", ""), switch("I", "Case", "ignoreCase", "IgnoreCase", false)]
}

fn pattern_inputs() -> [Channel; 3] {
    [subject(), text("P", "Pat", "pattern", "Pattern", ""), text("F", "Flag", "flags", "Flags", "")]
}

fn locale_input() -> Channel {
    text("L", "Lang", "locale", "Locale", "")
}

fn catalogue() -> Vec<Entry> {
    let mut entries = vec![
        entry!("text.concat", "Concat", "Cat", "🔗️", "Change", "Joins two text values", change::concat, [text("A", "A", "a", "First", ""), text("B", "B", "b", "Second", "")], [channel("T", "Txt", "text", "JoinedText", "text")]),
        entry!("text.upper", "Upper", "Up", "🔠️", "Change", "Turns every letter into upper case", change::upper, [subject()], [channel("T", "Txt", "textOut", "UppercasedText", "text")]),
        entry!("text.lower", "Lower", "Low", "🐭️", "Change", "Turns every letter into lower case", change::lower, [subject()], [result("textOut")]),
        entry!("text.capitalize", "Capitalize", "Cap", "🎩️", "Change", "Turns the first letter into upper case", change::capitalize, [subject(), switch("W", "Word", "words", "EveryWord", false)], [result("textOut")]),
        entry!("text.trim", "Trim", "Trim", "🧹️", "Change", "Removes white space at both ends or one end", change::trim, [subject(), text("S", "Side", "side", "Side", "both")], [result("textOut")]),
        entry!("text.pad", "Pad", "Pad", "↔️", "Change", "Fills a text up to a number of characters", change::pad, [subject(), number("N", "Len", "length", "Length", 8), text("F", "Fill", "fill", "Fill", " "), text("S", "Side", "side", "Side", "start")], [result("textOut")]),
        entry!("text.repeat", "Repeat", "Rep", "🦜️", "Change", "Writes a text several times in a row", change::repeat, [subject(), number("N", "Num", "count", "Count", 2)], [result("textOut")]),
        entry!("text.reverse", "Reverse", "Rev", "🙃️", "Change", "Writes the characters from last to first", change::reverse, [subject()], [result("textOut")]),
        entry!("text.replace", "Replace", "Repl", "✏️", "Change", "Puts a replacement where a searched text stands", change::replace, [subject(), text("S", "Find", "search", "Search", ""), text("R", "With", "replacement", "Replacement", ""), switch("A", "All", "all", "EveryOccurrence", true)], [result("textOut")]),
        entry!("text.insert", "Insert", "Ins", "📥️", "Change", "Puts a text in front of the character at an index", change::insert, [subject(), number("I", "At", "index", "Index", 0), text("N", "New", "insertion", "Insertion", "")], [result("textOut")]),
        entry!("text.remove", "Remove", "Rem", "➖️", "Change", "Takes characters out of a text", change::remove, [subject(), number("S", "From", "start", "Start", 0), number("N", "Num", "count", "Count", 1)], [result("textOut")]),
        entry!("text.slice", "Slice", "Slc", "🍰️", "Change", "Takes the characters between two indices", change::slice, [subject(), number("S", "From", "start", "Start", 0), channel("E", "To", "end", "End", "number")], [result("textOut")]),
        entry!("text.split", "Split", "Splt", "🪓️", "Parts", "Cuts a text at every separator", parts::split, [subject(), text("S", "Sep", "separator", "Separator", ",")], [list("P", "Part", "parts", "Parts", &["text"])]),
        entry!("text.lines", "Lines", "Line", "📜️", "Parts", "Cuts a text into its lines", parts::lines, [subject()], [list("L", "Line", "lines", "Lines", &["text"])]),
        entry!("text.characters", "Characters", "Char", "🔣️", "Parts", "Cuts a text into its characters", parts::characters, [subject()], [list("C", "Char", "characters", "Characters", &["text"])]),
        entry!("text.words", "Words", "Word", "💬️", "Parts", "Picks the words out of a text", parts::words, [subject()], [list("W", "Word", "words", "Words", &["text"])]),
        entry!("text.join", "Join", "Join", "🪡️", "Parts", "Writes the items of a list with a separator between", parts::join, [list("L", "List", "list", "List", &["text", "number", "boolean"]), text("S", "Sep", "separator", "Separator", ", ")], [channel("T", "Txt", "text", "JoinedText", "text")]),
        entry!("text.format", "Format", "Fmt", "🧩️", "Parts", "Fills the named places of a template with values", format::format, [text("T", "Tpl", "template", "Template", ""), ChannelSpec::named("V", "Vals", "values", "Values").with_value_types(&["dictionary", "number", "text", "boolean", "point", "vector"]), locale_input()], [channel("R", "Res", "text", "Result", "text")]),
        entry!("text.length", "Length", "Len", "📏️", "Inspect", "Counts the characters", inspect::length, [subject()], [channel("N", "Len", "length", "Length", "number")]),
        entry!("text.isBlank", "Is blank", "Blnk", "⬜️", "Inspect", "Tells whether there is nothing but white space", inspect::is_blank, [subject()], [channel("B", "Blnk", "blank", "Blank", "boolean")]),
    ];
    let question = |id, name, abbreviation, icon, summary, start: Start, output: Channel, extra: Option<Channel>| {
        let mut inputs: Vec<Channel> = search_inputs().into();
        inputs.extend(extra);
        Entry { id, name, abbreviation, icon, group: "Inspect", summary, start, inputs, outputs: vec![output] }
    };
    entries.extend([
        question("text.contains", "Contains", "Has", "emoji:🔎️", "Tells whether a text occurs in another", inspect::contains, channel("B", "Has", "found", "Found", "boolean"), None),
        question("text.startsWith", "Starts with", "Pre", "emoji:🚦️", "Tells whether a text begins with another", inspect::starts_with, channel("B", "Pre", "starts", "Starts", "boolean"), None),
        question("text.endsWith", "Ends with", "Suf", "emoji:🏁️", "Tells whether a text ends with another", inspect::ends_with, channel("B", "Suf", "ends", "Ends", "boolean"), None),
        question("text.indexOf", "Index of", "Idx", "emoji:📍️", "Finds the index of the first occurrence, or -1", inspect::index_of, channel("N", "Idx", "index", "Index", "number"), Some(number("A", "From", "from", "From", 0))),
        question("text.count", "Count", "Cnt", "emoji:🧮️", "Counts the occurrences that do not overlap", inspect::count, channel("N", "Num", "count", "Count", "number"), None),
    ]);
    entries.extend([
        entry!("text.compare", "Compare", "Cmp", "⚖️", "Inspect", "Orders two texts by their code points", inspect::compare, [text("A", "A", "a", "First", ""), text("B", "B", "b", "Second", ""), switch("I", "Case", "ignoreCase", "IgnoreCase", false)], [channel("O", "Ord", "order", "Order", "number"), channel("E", "Same", "equal", "Equal", "boolean")]),
    ]);
    entries.extend(pattern_catalogue());
    entries.extend([
        entry!("text.parseNumber", "Parse number", "Num", "🔟️", "Convert", "Reads a number written for a locale", format::parse_number_operator, [subject(), locale_input()], [channel("N", "Num", "number", "Number", "number")]),
        entry!("text.parseBoolean", "Parse boolean", "Bool", "☑️", "Convert", "Reads yes or no from a text", convert::parse_boolean, [text("T", "Text", "text", "Text", "false")], [channel("B", "Bool", "boolean", "Boolean", "boolean")]),
        entry!("text.fromNumber", "From number", "Str", "🔢️", "Convert", "Writes a number for a locale", format::from_number, [defaulted(channel("N", "Num", "number", "Number", "number"), "number", Atom::Integer(0)), number("D", "Dec", "decimals", "Decimals", -1), switch("G", "Grp", "grouping", "Grouping", false), locale_input()], [channel("T", "Text", "text", "Text", "text")]),
        entry!("text.codePoints", "Code points", "Code", "🧬️", "Convert", "Lists the Unicode code points", convert::code_points, [subject()], [list("C", "Code", "codes", "Codes", &["number"])]),
        entry!("text.fromCodePoints", "From code points", "Chr", "🔤️", "Convert", "Writes the characters of Unicode code points", convert::from_code_points, [list("C", "Code", "codes", "Codes", &["number"])], [channel("T", "Text", "text", "Text", "text")]),
        entry!("text.encodeUri", "Encode URI", "Uri+", "🌐️", "Convert", "Escapes a text for one part of a web address", convert::encode_uri, [subject()], [result("textOut")]),
        entry!("text.decodeUri", "Decode URI", "Uri-", "🔓️", "Convert", "Resolves the escapes of a web address part", convert::decode_uri, [subject()], [result("textOut")]),
        entry!("text.encodeBase64", "Encode Base64", "B64+", "📦️", "Convert", "Writes the UTF-8 bytes of a text as Base64", convert::encode_base64, [subject()], [result("textOut")]),
        entry!("text.decodeBase64", "Decode Base64", "B64-", "📭️", "Convert", "Reads a text from Base64", convert::decode_base64, [subject()], [result("textOut")]),
    ]);
    entries
}

fn pattern_catalogue() -> [Entry; 4] {
    let replacement = vec![text("R", "With", "replacement", "Replacement", ""), switch("A", "All", "all", "EveryMatch", true)];
    let build = |id, name, abbreviation, icon, summary, start: Start, extra: Vec<Channel>, outputs| {
        let inputs = pattern_inputs().into_iter().chain(extra).collect();
        Entry { id, name, abbreviation, icon, group: "Pattern", summary, start, inputs, outputs }
    };
    [
        build("text.matchPattern", "Match pattern", "Mtch", "emoji:🎯️", "Reports the first match of a pattern and its groups", pattern::match_pattern, vec![], vec![channel("B", "Is", "matched", "Matched", "boolean"), channel("M", "Hit", "match", "Match", "text"), channel("I", "At", "start", "Start", "number"), list("G", "Grp", "groups", "Groups", &["text"]), channel("N", "Name", "named", "NamedGroups", "dictionary")]),
        build("text.findAll", "Find all", "Find", "emoji:🔭️", "Reports every match of a pattern", pattern::find_all, vec![], vec![channel("N", "Num", "count", "Count", "number"), list("M", "Hits", "matches", "Matches", &["text"]), list("I", "At", "starts", "Starts", &["number"]), list("G", "Grp", "groups", "Groups", &["list"])]),
        build("text.replacePattern", "Replace pattern", "RxRp", "emoji:🪄️", "Puts a replacement where a pattern matches", pattern::replace_pattern, replacement, vec![result("textOut"), channel("N", "Num", "count", "Count", "number")]),
        build("text.splitPattern", "Split pattern", "RxSp", "emoji:✂️", "Cuts a text at every match of a pattern", pattern::split_pattern, vec![], vec![list("P", "Part", "parts", "Parts", &["text"])]),
    ]
}
// #endregion 🔖️Catalogue

/// 📦️ Registers all text operators.
pub fn register(registry: &mut Registry) {
    for entry in catalogue() {
        let id = entry.id;
        let channels = |channels: Vec<Channel>| -> Vec<Channel> { channels.into_iter().map(|channel| channel.with_operators(vec![id.to_owned()])).collect() };
        let info = OperatorInfo { id: id.into(), extension: "text".into(), name: entry.name.into(), abbreviation: entry.abbreviation.into(), icon: entry.icon.into(), summary: entry.summary.into(), inputs: channels(entry.inputs), outputs: channels(entry.outputs), group: vec![entry.group.into()], ..Default::default() };
        registry.register_operator(info, vec![OperatorImpl { schemas: vec![], operator: Box::new(TextOperator(entry.start)) }], &["text"]);
    }
    registry.finalize();
}

// #region 🔖️Manifest
/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    flow_extension_sdk::extension_manifest(flow_extension_sdk::FlowExtensionDefinition {
        id: "text",
        name: "Text",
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
        id: "text.template.tidyTitle".into(),
        tree: neural_engine::Tree { neurons: vec![step("trim", "text.trim"), step("capitalize", "text.capitalize")], synapses: vec![neural_engine::Synapse { id: "s1".into(), from: "trim".into(), to: "capitalize".into(), from_port: "textOut".into(), to_port: "text".into() }] },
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
/// 🧩️ Runtime-installable flow extension bundle for `text`.
pub mod extension_guest {
    use super::{extension_manifest_json, module_registry};
    use semio_framework::{Fault, FaultCode, FaultOrigin};
    use semio_plugin::{ExecutionMode, ExtensionBundle};

    const EXTENSION_LABEL: &str = "Text";

    // 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires
    // a plain sync fn). `.mode`/`.contributes_topic`/`.handler` are still `async fn` in
    // `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's
    // path_scope); bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request.
    // See R9.
    pub fn bundle() -> ExtensionBundle {
        let manifest_json = extension_manifest_json();
        let topic = flow_extension_sdk::flow_extension_topic(&manifest_json);
        let bundle = ExtensionBundle::new("flow-extension-text", semio_plugin::LocalizedLabel::native(EXTENSION_LABEL, "Text"), env!("CARGO_PKG_VERSION")).extends("flow").depends_on("flow", semio_framework::tree_pin!());
        let bundle = bundle.mode(ExecutionMode::Linked);
        let bundle = bundle.contributes_topic(topic.topic, topic.payload);
        bundle.resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate")
    }

    #[cfg(test)]
    include!("🧪️tests/🔬️extension-guest-standalone/🦀️.rs");

}
// #endregion 🔖️ExtensionGuest
