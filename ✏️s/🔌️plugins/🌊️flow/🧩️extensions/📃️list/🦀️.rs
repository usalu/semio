//! 📋️ Flow List extension: the operator catalogue and the extension bundle.
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

use neural_engine::{Atom, Cardinality, ChannelSpec, Dictionary, Operator, OperatorImpl, OperatorInfo, Registry, Value, VariadicSpec};

#[path = "⏱️job/🦀️.rs"]
mod job;
#[path = "⚡️immediate/🦀️.rs"]
pub mod immediate;
#[path = "🧺️bulk/🦀️.rs"]
mod bulk;

use immediate::{Append, Empty, First, Get, Last, Pack, Set, Size};
use job::{Bulk, Compute};

// #region 🔖️Channels
/// 🔌️ The default of an input channel.
#[derive(Clone, Copy)]
enum Preset {
    Required,
    Number(f64),
    Boolean(bool),
    Text,
    Pattern(bool),
}

fn scalar(schema: &str, atom: Atom) -> Value {
    Value::Dictionary(Dictionary::with_schema(schema).insert("value", Value::Atom(atom)))
}

fn channel(name: &str) -> ChannelSpec {
    let (code, abbreviation, full_name, types, items): (&str, &str, &str, &[&str], &[&str]) = match name {
        "list" => ("L", "List", "Items", &["list"], &[]),
        "other" => ("O", "Oth", "OtherList", &["list"], &[]),
        "value" => ("V", "Val", "Value", &[], &[]),
        "replacement" => ("R", "New", "Replacement", &[], &[]),
        "index" => ("I", "Idx", "Index", &["number"], &[]),
        "count" => ("N", "Cnt", "Count", &["number"], &[]),
        "start" => ("S", "Strt", "Start", &["number"], &[]),
        "end" => ("E", "End", "End", &["number"], &[]),
        "step" => ("D", "Step", "Step", &["number"], &[]),
        "offset" => ("F", "Ofs", "Offset", &["number"], &[]),
        "size" => ("Z", "Size", "Size", &["number"], &[]),
        "amount" => ("A", "Amt", "Amount", &["number"], &[]),
        "seed" => ("Sd", "Seed", "Seed", &["number"], &[]),
        "pattern" => ("P", "Pat", "Pattern", &["list"], &["boolean"]),
        "mask" => ("M", "Mask", "Mask", &["list"], &["boolean"]),
        "keys" => ("K", "Keys", "SortKeys", &["list"], &["number", "text", "boolean"]),
        "key" => ("Ky", "Key", "KeyName", &["text"], &[]),
        "deep" => ("Dp", "Deep", "AllLevels", &["boolean"], &[]),
        "descending" => ("Dn", "Desc", "Descending", &["boolean"], &[]),
        "wrap" => ("W", "Wrap", "Wrap", &["boolean"], &[]),
        "listOut" => ("R", "Res", "ResultList", &["list"], &[]),
        "range" => ("R", "Rng", "RangeList", &["list"], &["number"]),
        "reversed" => ("R", "Rev", "ReversedList", &["list"], &[]),
        "series" => ("S", "Ser", "Series", &["list"], &["number"]),
        "repeated" => ("R", "Rep", "RepeatedList", &["list"], &[]),
        "created" => ("L", "List", "CreatedList", &["list"], &[]),
        "left" => ("A", "Left", "LeftItems", &["list"], &[]),
        "right" => ("B", "Rght", "RightItems", &["list"], &[]),
        "item" => ("V", "Itm", "Item", &[], &[]),
        "sliced" => ("R", "Slc", "Slice", &["list"], &[]),
        "taken" => ("T", "Tkn", "TakenItems", &["list"], &[]),
        "rest" => ("R", "Rest", "RemainingItems", &["list"], &[]),
        "picked" => ("P", "Pick", "PickedItems", &["list"], &[]),
        "head" => ("H", "Head", "HeadList", &["list"], &[]),
        "tail" => ("T", "Tail", "TailList", &["list"], &[]),
        "chunks" => ("C", "Chks", "Chunks", &["list"], &["list"]),
        "windows" => ("W", "Wins", "Windows", &["list"], &["list"]),
        "joined" => ("J", "Join", "JoinedList", &["list"], &[]),
        "flattened" => ("F", "Flat", "FlatList", &["list"], &[]),
        "rotated" => ("R", "Rot", "RotatedList", &["list"], &[]),
        "shuffled" => ("S", "Shuf", "ShuffledList", &["list"], &[]),
        "replaced" => ("R", "Rpl", "ReplacedList", &["list"], &[]),
        "transposed" => ("T", "Trn", "TransposedRows", &["list"], &["list"]),
        "interleaved" => ("I", "Itl", "InterleavedList", &["list"], &[]),
        "woven" => ("W", "Wov", "WovenList", &["list"], &[]),
        "kept" => ("K", "Kept", "KeptItems", &["list"], &[]),
        "matched" => ("Y", "Yes", "MatchedItems", &["list"], &[]),
        "unmatched" => ("N", "No", "UnmatchedItems", &["list"], &[]),
        "listA" => ("A", "A", "ListA", &["list"], &[]),
        "listB" => ("B", "B", "ListB", &["list"], &[]),
        "distinct" => ("D", "Dist", "DistinctValues", &["list"], &[]),
        "united" => ("U", "Uni", "UnitedValues", &["list"], &[]),
        "common" => ("C", "Com", "CommonValues", &["list"], &[]),
        "remaining" => ("R", "Diff", "RemainingValues", &["list"], &[]),
        "position" => ("I", "Idx", "Position", &["number"], &[]),
        "positions" => ("I", "Idx", "Positions", &["list"], &["number"]),
        "cycled" => ("C", "Cyc", "CycledList", &["list"], &[]),
        "found" => ("F", "Fnd", "Found", &["boolean"], &[]),
        "occurrences" => ("N", "Num", "Occurrences", &["number"], &[]),
        "sorted" => ("S", "Srt", "SortedList", &["list"], &[]),
        "groups" => ("G", "Grps", "Groups", &["dictionary"], &[]),
        "names" => ("K", "Keys", "GroupNames", &["list"], &["text"]),
        "zipped" => ("Z", "Zip", "Pairs", &["list"], &["list"]),
        "firsts" => ("A", "1st", "FirstItems", &["list"], &[]),
        "seconds" => ("B", "2nd", "SecondItems", &["list"], &[]),
        unknown => unreachable!("undeclared list channel {unknown}"),
    };
    let channel = ChannelSpec::named(code, abbreviation, name, full_name).with_value_types(types).with_item_types(items);
    if types == ["list"] { channel.with_cardinality(Cardinality::ZeroOrMore) } else { channel }
}

fn input((name, preset): &(&str, Preset)) -> ChannelSpec {
    let channel = if *name == "*" { ChannelSpec::wildcard() } else { channel(name) };
    match preset {
        Preset::Required => channel,
        Preset::Number(value) => channel.with_default(scalar("number", Atom::Decimal(*value))),
        Preset::Boolean(value) => channel.with_default(scalar("boolean", Atom::Boolean(*value))),
        Preset::Text => channel.with_default(scalar("text", Atom::String(String::new()))),
        Preset::Pattern(first) => channel.with_default(Value::Dictionary(Dictionary::with_schema("list").insert("0", scalar("boolean", Atom::Boolean(*first))).insert("1", scalar("boolean", Atom::Boolean(!*first))))),
    }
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
    inputs: &'static [(&'static str, Preset)],
    outputs: &'static [&'static str],
}

fn declare(registry: &mut Registry, entry: Entry, operator: Box<dyn Operator>, variadic: Option<(&str, usize)>, variadic_output: bool) {
    let info = OperatorInfo {
        id: entry.id.into(),
        extension: "list".into(),
        name: entry.name.into(),
        abbreviation: entry.abbreviation.into(),
        icon: format!("emoji:{}", entry.icon),
        summary: entry.summary.into(),
        inputs: entry.inputs.iter().map(input).collect(),
        outputs: entry.outputs.iter().map(|name| if variadic_output { ChannelSpec::named("V", "Val", *name, "ListValue") } else { channel(name) }).collect(),
        variadic_input: variadic.map(|(slot, min)| VariadicSpec { slot_key: slot.into(), min, max: None }),
        variadic_output: variadic_output.then(|| VariadicSpec { slot_key: "value".into(), min: 1, max: None }),
        group: vec![entry.group.into()],
    };
    let produces: &[&str] = if entry.outputs.iter().any(|name| matches!(*name, "count" | "position" | "occurrences")) {
        &["number"]
    } else if entry.outputs == ["found"] {
        &["boolean"]
    } else if variadic_output || entry.outputs == ["item"] {
        &["value"]
    } else {
        &["list"]
    };
    registry.register_operator(info, vec![OperatorImpl { schemas: vec![], operator }], produces);
}

macro_rules! entry {
    ($id:literal, $name:literal, $abbreviation:literal, $icon:literal, $group:literal, $summary:literal, [$($input:literal: $preset:expr),*], [$($output:literal),*]) => {
        Entry { id: $id, name: $name, abbreviation: $abbreviation, icon: $icon, group: $group, summary: $summary, inputs: &[$(($input, $preset)),*], outputs: &[$($output),*] }
    };
}

fn bulk(compute: Compute) -> Box<dyn Operator> {
    Box::new(Bulk(compute))
}

/// 📦️ Registers all list operators.
pub fn register(registry: &mut Registry) {
    use Preset::{Boolean, Number, Pattern, Required, Text};
    let simple = |registry: &mut Registry, entry: Entry, operator: Box<dyn Operator>| declare(registry, entry, operator, None, false);

    simple(registry, entry!("list.empty", "Empty", "Emty", "📭️", "Create", "An empty list", [], ["list"]), Box::new(Empty));
    simple(registry, entry!("list.pack", "Pack", "Pack", "📦️", "Create", "Wraps the connected value into a list", ["*": Required], ["list"]), Box::new(Pack));
    simple(registry, entry!("list.range", "Range", "Rng", "📐️", "Create", "Numbers from a start with a fixed step", ["start": Number(0.0), "step": Number(1.0), "count": Number(1.0)], ["range"]), bulk(bulk::range));
    simple(registry, entry!("list.series", "Series", "Ser", "🪜️", "Create", "Counts from a start with a fixed step", ["start": Number(0.0), "step": Number(1.0), "count": Number(10.0)], ["series"]), bulk(bulk::series));
    simple(registry, entry!("list.repeat", "Repeat", "Rept", "🦜️", "Create", "One value many times", ["value": Number(0.0), "count": Number(3.0)], ["repeated"]), bulk(bulk::repeat));
    declare(registry, entry!("list.create", "Create List", "New", "🧱️", "Create", "A list of the connected items", [], ["created"]), bulk(bulk::create), Some(("items", 0)), false);
    simple(registry, entry!("list.cross", "Cross", "Crss", "✖️", "Create", "Every pair of two lists as two aligned lists", ["list": Required, "other": Required], ["left", "right"]), bulk(bulk::cross));

    declare(registry, entry!("list.get", "Get", "Get", "🔍️", "Take", "Reads consecutive items from an index", ["list": Required, "index": Number(0.0), "wrap": Boolean(false)], ["value"]), Box::new(Get), None, true);
    simple(registry, entry!("list.size", "Size", "Size", "📏️", "Take", "How many items a list has", ["list": Required], ["count"]), Box::new(Size));
    simple(registry, entry!("list.first", "First", "1st", "🥇️", "Take", "The first item", ["list": Required], ["item"]), Box::new(First));
    simple(registry, entry!("list.last", "Last", "Last", "🔚️", "Take", "The last item", ["list": Required], ["item"]), Box::new(Last));
    simple(registry, entry!("list.slice", "Slice", "Slc", "✂️", "Take", "Items from start to end, negative counts from the end", ["list": Required, "start": Number(0.0), "end": Number(-1.0)], ["sliced"]), bulk(bulk::slice));
    simple(registry, entry!("list.take", "Take", "Take", "🫴️", "Take", "The first items, or the last for a negative count", ["list": Required, "count": Number(1.0)], ["taken"]), bulk(bulk::take));
    simple(registry, entry!("list.drop", "Drop", "Drop", "🍂️", "Take", "Leaves out the first items, or the last if negative", ["list": Required, "count": Number(1.0)], ["rest"]), bulk(bulk::drop_items));
    simple(registry, entry!("list.everyNth", "Every Nth", "Nth", "🦘️", "Take", "Every n-th item from an offset", ["list": Required, "step": Number(2.0), "offset": Number(0.0)], ["picked"]), bulk(bulk::every_nth));
    simple(registry, entry!("list.split", "Split", "Splt", "🪓️", "Take", "Cuts a list in two at an index", ["list": Required, "index": Number(1.0)], ["head", "tail"]), bulk(bulk::split));
    simple(registry, entry!("list.chunk", "Chunk", "Chnk", "🍫️", "Take", "Cuts a list into pieces of a size", ["list": Required, "size": Number(2.0)], ["chunks"]), bulk(bulk::chunk));
    simple(registry, entry!("list.window", "Window", "Win", "🪟️", "Take", "Every run of neighbouring items of a size", ["list": Required, "size": Number(2.0), "step": Number(1.0)], ["windows"]), bulk(bulk::window));

    simple(registry, entry!("list.set", "Set", "Set", "✏️", "Change", "Replaces the item at an index", ["list": Required, "index": Number(0.0), "value": Number(0.0)], ["listOut"]), Box::new(Set));
    simple(registry, entry!("list.append", "Append", "Appd", "➕️", "Change", "Adds an item at the end", ["list": Required, "value": Number(0.0)], ["listOut"]), Box::new(Append));
    simple(registry, entry!("list.insert", "Insert", "Ins", "📌️", "Change", "Inserts an item before an index", ["list": Required, "index": Number(0.0), "value": Number(0.0)], ["listOut"]), bulk(bulk::insert));
    simple(registry, entry!("list.remove", "Remove", "Rmv", "🗑️", "Change", "Removes the item at an index", ["list": Required, "index": Number(0.0)], ["listOut"]), bulk(bulk::remove));
    declare(registry, entry!("list.concatenate", "Concatenate", "Cat", "🔗️", "Change", "Joins lists one after another", [], ["joined"]), bulk(bulk::concatenate), Some(("lists", 1)), false);
    simple(registry, entry!("list.flatten", "Flatten", "Flat", "🫓️", "Change", "Removes one level of inner lists, or all", ["list": Required, "deep": Boolean(false)], ["flattened"]), bulk(bulk::flatten));
    simple(registry, entry!("list.reverse", "Reverse", "Rev", "🙃️", "Change", "Turns a list back to front", ["list": Required], ["reversed"]), bulk(bulk::reverse));
    simple(registry, entry!("list.rotate", "Rotate", "Rot", "🎡️", "Change", "Moves items from the front to the back", ["list": Required, "amount": Number(1.0)], ["rotated"]), bulk(bulk::rotate));
    simple(registry, entry!("list.cycle", "Cycle", "Cycl", "🔁️", "Change", "Repeats the items of a list until there are enough", ["list": Required, "count": Number(10.0)], ["cycled"]), bulk(bulk::cycle));
    simple(registry, entry!("list.shuffle", "Shuffle", "Shfl", "🎲️", "Change", "A random order that the seed reproduces", ["list": Required, "seed": Number(1.0)], ["shuffled"]), bulk(bulk::shuffle));
    simple(registry, entry!("list.replaceAll", "Replace All", "Repl", "🪄️", "Change", "Replaces every occurrence of a value", ["list": Required, "value": Number(0.0), "replacement": Number(0.0)], ["replaced"]), bulk(bulk::replace_all));
    simple(registry, entry!("list.transpose", "Transpose", "Trns", "🔀️", "Change", "Turns rows into columns", ["list": Required], ["transposed"]), bulk(bulk::transpose));
    declare(registry, entry!("list.interleave", "Interleave", "Ilv", "🤝️", "Change", "Takes one item of each list in turn", [], ["interleaved"]), bulk(bulk::interleave), Some(("lists", 1)), false);
    simple(registry, entry!("list.weave", "Weave", "Weav", "🧶️", "Change", "Merges two lists by a repeating pattern", ["list": Required, "other": Required, "pattern": Pattern(false)], ["woven"]), bulk(bulk::weave));

    simple(registry, entry!("list.cull", "Cull", "Cull", "🚮️", "Select", "Keeps items where a repeating mask is true", ["list": Required, "mask": Pattern(true)], ["kept"]), bulk(bulk::cull));
    simple(registry, entry!("list.partition", "Partition", "Part", "🚦️", "Select", "Splits a list by one boolean per item", ["list": Required, "mask": Required], ["matched", "unmatched"]), bulk(bulk::partition));
    simple(registry, entry!("list.dispatch", "Dispatch", "Disp", "📮️", "Select", "Deals items to two lists by a repeating pattern", ["list": Required, "pattern": Pattern(true)], ["listA", "listB"]), bulk(bulk::dispatch));
    simple(registry, entry!("list.unique", "Unique", "Uniq", "❄️", "Select", "Every value once", ["list": Required], ["distinct"]), bulk(bulk::unique));
    simple(registry, entry!("list.union", "Union", "Uni", "🧲️", "Select", "The values of either list", ["list": Required, "other": Required], ["united"]), bulk(bulk::union));
    simple(registry, entry!("list.intersection", "Intersection", "Isct", "🎯️", "Select", "The values found in both lists", ["list": Required, "other": Required], ["common"]), bulk(bulk::intersection));
    simple(registry, entry!("list.difference", "Difference", "Diff", "➖️", "Select", "The values the other list lacks", ["list": Required, "other": Required], ["remaining"]), bulk(bulk::difference));
    simple(registry, entry!("list.indexOf", "Index Of", "IdxO", "📍️", "Select", "Where a value first is, or -1", ["list": Required, "value": Number(0.0)], ["position"]), bulk(bulk::index_of));
    simple(registry, entry!("list.indicesOf", "Indices Of", "IdsO", "🧭️", "Select", "Every position at which a value is", ["list": Required, "value": Number(0.0)], ["positions"]), bulk(bulk::indices_of));
    simple(registry, entry!("list.contains", "Contains", "Has", "❓️", "Select", "Whether a value is in the list", ["list": Required, "value": Number(0.0)], ["found"]), bulk(bulk::contains));
    simple(registry, entry!("list.countOf", "Count Of", "CntO", "🧾️", "Select", "How often a value is in the list", ["list": Required, "value": Number(0.0)], ["occurrences"]), bulk(bulk::count_of));

    simple(registry, entry!("list.sort", "Sort", "Sort", "🔤️", "Order", "Sorts numbers or texts, equal values keep order", ["list": Required, "descending": Boolean(false)], ["sorted"]), bulk(bulk::sort));
    simple(registry, entry!("list.sortBy", "Sort By", "SrtB", "🗝️", "Order", "Sorts by a list of keys or by a key of each item", ["list": Required, "keys": Required, "key": Text, "descending": Boolean(false)], ["sorted"]), bulk(bulk::sort_by));
    simple(registry, entry!("list.groupBy", "Group By", "Grp", "🗂️", "Order", "One list per key, as a dictionary", ["list": Required, "keys": Required, "key": Text], ["groups", "names"]), bulk(bulk::group_by));
    simple(registry, entry!("list.zip", "Zip", "Zip", "🤐️", "Order", "Pairs the items at the same index", ["list": Required, "other": Required], ["zipped"]), bulk(bulk::zip));
    simple(registry, entry!("list.unzip", "Unzip", "Unzp", "🔓️", "Order", "Takes a list of pairs apart", ["list": Required], ["firsts", "seconds"]), bulk(bulk::unzip));
    registry.finalize();
}
// #endregion 🔖️Catalogue

// #region 🔖️Manifest
/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    flow_extension_sdk::extension_manifest(flow_extension_sdk::FlowExtensionDefinition {
        id: "list",
        name: "List",
        version: env!("CARGO_PKG_VERSION"),
        registry: &neural_engine::ColdOwner::new(module_registry()),
        translations_json: include_str!("🌐️translations/🔣️.json"),
        members: flow_extension_sdk::FlowExtensionMembers { displays: displays(), templates: templates(), ..Default::default() },
    })
    .expect("the extension's own translations file reads")
}

/// 📺️ What a node output of this extension shows: a plot for generated number series, a table for every other list.
fn displays() -> Vec<flow_extension_sdk::FlowDisplay> {
    use flow_extension_sdk::{FlowDisplay, FlowDisplayKind};
    let plot = |operator: &str, channel: &str| FlowDisplay { kind: FlowDisplayKind::Chart, operator: Some(operator.into()), channel: Some(channel.into()), value_type: None };
    vec![plot("list.range", "range"), plot("list.series", "series"), FlowDisplay { kind: FlowDisplayKind::Table, operator: None, channel: None, value_type: Some("list".into()) }]
}

/// 🧩️ The ready-made graphs this extension offers beside its operators.
fn templates() -> Vec<flow_extension_sdk::FlowTemplate> {
    let step = |id: &str, kind: &str| neural_engine::Neuron::with_kind(id, kind, Dictionary::new());
    let wire = |id: &str, from: &str, from_port: &str, to: &str| neural_engine::Synapse { id: id.into(), from: from.into(), to: to.into(), from_port: from_port.into(), to_port: "list".into() };
    vec![flow_extension_sdk::FlowTemplate {
        id: "list.template.shuffledOrder".into(),
        tree: neural_engine::Tree { neurons: vec![step("series", "list.series"), step("shuffle", "list.shuffle"), step("sort", "list.sort")], synapses: vec![wire("s1", "series", "series", "shuffle"), wire("s2", "shuffle", "shuffled", "sort")] },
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
/// 🧩️ Runtime-installable flow extension bundle for `list`.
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
        let bundle = ExtensionBundle::new("flow-extension-list", semio_plugin::LocalizedLabel::native("List", "Liste"), env!("CARGO_PKG_VERSION")).extends("flow").depends_on("flow", semio_framework::tree_pin!());
        let bundle = bundle.mode(ExecutionMode::Linked);
        let bundle = bundle.contributes_topic(topic.topic, topic.payload);
        bundle.resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate")
    }

    #[cfg(test)]
    include!("🧪️tests/🔬️extension-guest-standalone/🦀️.rs");

}
// #endregion 🔖️ExtensionGuest
