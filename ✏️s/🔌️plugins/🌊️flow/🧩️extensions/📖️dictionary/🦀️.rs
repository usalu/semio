//! 📚️ Flow dictionary module: operators for dictionary manipulation.

use flow_extension_sdk::authoring::{atom_of, boolean, outputs, read_text, text};
use neural_engine::{channel_output, Atom, Cardinality, ChannelSpec, ColdDictionaryBuilder, Dictionary, EvalError, Operator, OperatorImpl, OperatorInfo, Registry, Value, VariadicSpec};

#[path = "🌳️model/🦀️.rs"]
mod model;
#[path = "⏱️retained/🦀️.rs"]
mod retained;
#[path = "🏗️create/🦀️.rs"]
mod create;
#[path = "🔍️read/🦀️.rs"]
mod read;
#[path = "✏️change/🦀️.rs"]
mod change;
#[path = "⚖️compare/🦀️.rs"]
mod compare;
#[path = "🧮️table/🦀️.rs"]
mod table;
#[path = "🔁️convert/🦀️.rs"]
mod convert;

use model::{free_key, refuse, Inputs, Node, Pace};

// #region 🔖️Immediate
fn dictionary_input<'a>(input: &'a Dictionary, name: &str) -> Result<&'a Dictionary, EvalError> {
    let value = input.get(name).filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput(name.into()))?;
    value.as_dictionary().filter(|dictionary| atom_of(value).is_none() && dictionary.schema() != Some("list")).ok_or_else(|| refuse(format!("{name} expects a dictionary")))
}

fn wrapped(value: &Value) -> Result<Value, EvalError> {
    Ok(match value {
        Value::Atom(Atom::Null) | Value::Dictionary(_) => value.clone(),
        Value::Atom(Atom::Boolean(flag)) => boolean(*flag),
        Value::Atom(Atom::String(content)) => text(content.clone()),
        Value::Atom(atom) => Value::Dictionary(Dictionary::with_schema("number").insert("value", Value::Atom(atom.clone()))),
    })
}

fn without(dictionary: &Dictionary, key: &str) -> Dictionary {
    let mut kept = ColdDictionaryBuilder::new();
    for (name, value) in dictionary.iter().filter(|(name, _)| name.as_str() != key) {
        kept.insert(name.clone(), value.clone());
    }
    kept.finish()
}

flow_extension_sdk::immediate_operator!(
    /// 📦️ Wraps input into a dictionary schema.
    Pack, |input| Ok(channel_output("dictionary", neural_engine::ColdOwner::new(Dictionary::with_schema("dictionary")).merge(input)))
);

flow_extension_sdk::immediate_operator!(
    /// 📤️ Forwards a dictionary.
    Unpack, |input| Ok(channel_output("dictionaryOut", dictionary_input(input, "dictionary")?.clone()))
);

flow_extension_sdk::immediate_operator!(
    /// 🔍️ Reads a value from a dictionary by key.
    Get, |input| {
        let dictionary = dictionary_input(input, "dictionary")?;
        let key = free_key(read_text(input, "key")?.to_string())?;
        let value = wrapped(dictionary.get(&key).ok_or_else(|| refuse(format!("the dictionary has no key \"{key}\"")))?)?;
        Ok(outputs([("value", value)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ✏️ Inserts or replaces a key in a dictionary.
    Set, |input| {
        let dictionary = dictionary_input(input, "dictionary")?;
        let key = free_key(read_text(input, "key")?.to_string())?;
        let value = input.get("value").ok_or_else(|| EvalError::MissingInput("value".into()))?;
        Ok(channel_output("dictionaryOut", dictionary.clone().insert(key, value.clone())))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🗑️ Removes a key from a dictionary.
    Remove, |input| {
        let dictionary = dictionary_input(input, "dictionary")?;
        let key = free_key(read_text(input, "key")?.to_string())?;
        Ok(channel_output("dictionaryOut", without(dictionary, &key)))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ❓️ Reports whether a key exists in a dictionary.
    Has, |input| {
        let dictionary = dictionary_input(input, "dictionary")?;
        let key = free_key(read_text(input, "key")?.to_string())?;
        Ok(outputs([("exists", boolean(dictionary.get(&key).is_some()))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 📏️ Reports the number of keys in a dictionary.
    Size, |input| {
        let dictionary = dictionary_input(input, "dictionary")?;
        let count = dictionary.len() - usize::from(dictionary.schema().is_some());
        Ok(outputs([("count", flow_extension_sdk::authoring::number(count as f64)?)]))
    }
);
// #endregion 🔖️Immediate

// #region 🔖️Actions
/// 🎬️ The operators whose work grows with their input.
#[derive(Clone, Copy, Debug)]
pub enum Action {
    Keys,
    Merge,
    Create,
    FromLists,
    FromPairs,
    Values,
    Entries,
    GetOr,
    GetPath,
    HasPath,
    Find,
    SetPath,
    RemovePath,
    Rename,
    Pick,
    Omit,
    MergeDeep,
    SortKeys,
    MapKeys,
    Equal,
    Difference,
    ApplyDifference,
    ToTable,
    FromTable,
    Column,
    WhereEquals,
    JoinBy,
    ToJson,
    FromJson,
    ToCsv,
    FromCsv,
}

impl Action {
    async fn run(self, input: Inputs, pace: &mut Pace) -> Result<Vec<(&'static str, Node)>, EvalError> {
        Ok(match self {
            Self::Keys => vec![("keys", read::keys(input, pace).await?)],
            Self::Merge => vec![("dictionary", change::merge(input, pace).await?)],
            Self::Create => vec![("dictionary", create::create(input, pace).await?)],
            Self::FromLists => vec![("dictionary", create::from_lists(input, pace).await?)],
            Self::FromPairs => vec![("dictionary", create::from_pairs(input, pace).await?)],
            Self::Values => vec![("values", read::values(input, pace).await?)],
            Self::Entries => vec![("entries", read::entries(input, pace).await?)],
            Self::GetOr => vec![("value", read::get_or(input, pace).await?)],
            Self::GetPath => vec![("value", read::get_path(input, pace).await?)],
            Self::HasPath => vec![("exists", read::has_path(input, pace).await?)],
            Self::Find => {
                let (paths, count) = read::find(input, pace).await?;
                vec![("paths", paths), ("count", count)]
            }
            Self::SetPath => vec![("dictionaryOut", change::set_path(input, pace).await?)],
            Self::RemovePath => vec![("dictionaryOut", change::remove_path(input, pace).await?)],
            Self::Rename => vec![("dictionaryOut", change::rename(input, pace).await?)],
            Self::Pick => vec![("dictionaryOut", change::pick(input, pace).await?)],
            Self::Omit => vec![("dictionaryOut", change::omit(input, pace).await?)],
            Self::MergeDeep => vec![("dictionary", change::merge_deep(input, pace).await?)],
            Self::SortKeys => {
                let (keys, values) = change::sort_keys(input, pace).await?;
                vec![("keys", keys), ("values", values)]
            }
            Self::MapKeys => vec![("dictionaryOut", change::map_keys(input, pace).await?)],
            Self::Equal => vec![("equal", compare::is_equal(input, pace).await?)],
            Self::Difference => {
                let found = compare::difference(input, pace).await?;
                vec![("difference", found.difference), ("added", found.added), ("removed", found.removed), ("changed", found.changed)]
            }
            Self::ApplyDifference => vec![("dictionaryOut", compare::apply_difference(input, pace).await?)],
            Self::ToTable => {
                let (table, columns) = table::to_table(input, pace).await?;
                vec![("table", table), ("columns", columns)]
            }
            Self::FromTable => vec![("rows", table::from_table(input, pace).await?)],
            Self::Column => vec![("values", table::column(input, pace).await?)],
            Self::WhereEquals => {
                let (matches, count) = table::where_equals(input, pace).await?;
                vec![("matches", matches), ("count", count)]
            }
            Self::JoinBy => vec![("rows", table::join_by(input, pace).await?)],
            Self::ToJson => vec![("json", convert::to_json(input, pace).await?)],
            Self::FromJson => vec![("parsed", convert::from_json(input, pace).await?)],
            Self::ToCsv => vec![("csv", convert::to_csv(input, pace).await?)],
            Self::FromCsv => {
                let (rows, columns) = convert::from_csv(input, pace).await?;
                vec![("rows", rows), ("columns", columns)]
            }
        })
    }
}
// #endregion 🔖️Actions

// #region 🔖️Channels
type Names = (&'static str, &'static str, &'static str, &'static str);

fn channel((code, abbreviation, name, full_name): Names) -> ChannelSpec {
    ChannelSpec::named(code, abbreviation, name, full_name)
}

fn typed(names: Names, value_type: &str) -> ChannelSpec {
    channel(names).with_value_types(&[value_type])
}

fn dictionary(names: Names) -> ChannelSpec {
    typed(names, "dictionary")
}

fn dictionary_in(names: Names) -> ChannelSpec {
    dictionary(names).with_default(Value::Dictionary(Dictionary::with_schema("dictionary")))
}

fn text_in(names: Names, value: &str) -> ChannelSpec {
    typed(names, "text").with_default(text(value))
}

fn boolean_in(names: Names, value: bool) -> ChannelSpec {
    typed(names, "boolean").with_default(boolean(value))
}

fn any_in(names: Names) -> ChannelSpec {
    channel(names).with_cardinality(Cardinality::ZeroOrOne)
}

fn any_default(names: Names) -> ChannelSpec {
    any_in(names).with_default(text(""))
}

fn list_of(names: Names, item: &str) -> ChannelSpec {
    typed(names, "list").with_item_types(&[item]).with_cardinality(Cardinality::ZeroOrMore)
}

fn list_in(names: Names, item: &str) -> ChannelSpec {
    list_of(names, item).with_default(Value::Dictionary(Dictionary::with_schema("list")))
}

fn mixed_in(names: Names) -> ChannelSpec {
    typed(names, "list").with_cardinality(Cardinality::ZeroOrOne).with_default(Value::Dictionary(Dictionary::with_schema("list")))
}

fn names_in(names: Names) -> ChannelSpec {
    channel(names).with_value_types(&["list", "text"]).with_cardinality(Cardinality::ZeroOrOne).with_default(text(""))
}
// #endregion 🔖️Channels

const DICTIONARY: Names = ("D", "Dic", "dictionary", "Dictionary");
const KEY: Names = ("K", "Key", "key", "Key");
const PATH: Names = ("P", "Path", "path", "Path");
const NAMES: Names = ("N", "Keys", "names", "KeyNames");
const COLUMN: Names = ("C", "Col", "column", "Column");
const ROWS: Names = ("R", "Rows", "rows", "Rows");
const SEPARATOR: Names = ("S", "Sep", "separator", "Separator");
const QUOTE: Names = ("Q", "Quot", "quote", "QuoteCharacter");
const DECIMAL_COMMA: Names = ("DC", "Comm", "decimalComma", "DecimalComma");
const HEADER: Names = ("H", "Head", "header", "HeaderRow");

struct Row {
    id: &'static str,
    name: &'static str,
    abbreviation: &'static str,
    group: &'static str,
    icon: &'static str,
    summary: &'static str,
    inputs: Vec<ChannelSpec>,
    outputs: Vec<ChannelSpec>,
    variadic: bool,
}

fn row(id: &'static str, name: &'static str, abbreviation: &'static str, group: &'static str, icon: &'static str, summary: &'static str, inputs: Vec<ChannelSpec>, outputs: Vec<ChannelSpec>) -> Row {
    Row { id, name, abbreviation, group, icon, summary, inputs, outputs, variadic: false }
}

fn register_row(registry: &mut Registry, row: Row, operator: Box<dyn Operator>, produces: &[&str]) {
    let info = OperatorInfo {
        id: format!("dictionary.{}", row.id),
        extension: "dictionary".into(),
        name: row.name.into(),
        abbreviation: row.abbreviation.into(),
        icon: format!("emoji:{}", row.icon),
        summary: row.summary.into(),
        inputs: row.inputs,
        outputs: row.outputs,
        group: vec![row.group.into()],
        variadic_input: row.variadic.then(|| VariadicSpec { slot_key: "items".into(), min: 2, max: None }),
        ..Default::default()
    };
    registry.register_operator(info, vec![OperatorImpl { schemas: vec![], operator }], produces);
}

/// 📦️ Registers all dictionary operators.
pub fn register(registry: &mut Registry) {
    let dictionary_out = |full: &'static str| dictionary(("D", "Dic", "dictionaryOut", full));
    let dictionary_result = |full: &'static str| dictionary(("D", "Dic", "dictionary", full));
    let count = || typed(("N", "Cnt", "count", "Count"), "number");
    let rows_out = || list_of(ROWS, "dictionary");
    let key = || text_in(KEY, "");
    let source = || dictionary_in(DICTIONARY);

    register_row(registry, row("pack", "Pack", "Pack", "Create", "📦️", "Wraps the input as a dictionary", vec![ChannelSpec::wildcard()], vec![dictionary_result("PackedDictionary")]), Box::new(Pack), &["dictionary"]);
    register_row(registry, Row { variadic: true, ..row("create", "Create", "New", "Create", "✨️", "Builds a dictionary from name and value ports", vec![], vec![dictionary_result("CreatedDictionary")]) }, Box::new(retained::Stepped(Action::Create)), &["dictionary"]);
    register_row(registry, row("fromLists", "From Lists", "Zip", "Create", "🤐️", "Builds a dictionary from keys and values", vec![names_in(("K", "Keys", "names", "KeyNames")), mixed_in(("V", "Vals", "values", "Values"))], vec![dictionary_result("ZippedDictionary")]), Box::new(retained::Stepped(Action::FromLists)), &["dictionary"]);
    register_row(registry, row("fromPairs", "From Pairs", "Pair", "Create", "👫️", "Builds a dictionary from key and value pairs", vec![mixed_in(("P", "Prs", "pairs", "Pairs"))], vec![dictionary_result("PairedDictionary")]), Box::new(retained::Stepped(Action::FromPairs)), &["dictionary"]);

    register_row(registry, row("unpack", "Unpack", "Unpk", "Read", "📤️", "Forwards a dictionary", vec![source()], vec![dictionary_out("UnpackedDictionary")]), Box::new(Unpack), &["dictionary"]);
    register_row(registry, row("get", "Get", "Get", "Read", "🔍️", "Reads the value of a key", vec![source(), key()], vec![channel(("V", "Val", "value", "DictionaryValue"))]), Box::new(Get), &["value"]);
    register_row(registry, row("getOr", "Get Or", "GetD", "Read", "🛟️", "Reads a key, or the default when it is missing", vec![source(), key(), any_default(("F", "Else", "default", "DefaultValue"))], vec![channel(("V", "Val", "value", "FoundValue"))]), Box::new(retained::Stepped(Action::GetOr)), &["value"]);
    register_row(registry, row("has", "Has", "Has", "Read", "❓️", "Checks whether a key exists", vec![source(), key()], vec![typed(("E", "Exs", "exists", "KeyExists"), "boolean")]), Box::new(Has), &["boolean"]);
    register_row(registry, row("keys", "Keys", "Keys", "Read", "🔑️", "Lists the keys as comma-separated text", vec![source()], vec![typed(("K", "Key", "keys", "DictionaryKeys"), "text")]), Box::new(retained::Stepped(Action::Keys)), &["text"]);
    register_row(registry, row("values", "Values", "Vals", "Read", "💎️", "Lists the values in key order", vec![source()], vec![typed(("V", "Vals", "values", "Values"), "list")]), Box::new(retained::Stepped(Action::Values)), &["list"]);
    register_row(registry, row("entries", "Entries", "Entr", "Read", "🧾️", "Lists one key and value pair per entry", vec![source()], vec![list_of(("E", "Entr", "entries", "Entries"), "dictionary")]), Box::new(retained::Stepped(Action::Entries)), &["list"]);
    register_row(registry, row("size", "Size", "Size", "Read", "📏️", "Counts the keys", vec![source()], vec![typed(("C", "Cnt", "count", "DictionaryCount"), "number")]), Box::new(Size), &["number"]);
    register_row(registry, row("getPath", "Get Path", "GetP", "Read", "🧭️", "Reads the value at a dotted path", vec![source(), text_in(PATH, "")], vec![channel(("V", "Val", "value", "PathValue"))]), Box::new(retained::Stepped(Action::GetPath)), &["value"]);
    register_row(registry, row("hasPath", "Has Path", "HasP", "Read", "🚏️", "Checks whether a dotted path exists", vec![source(), text_in(PATH, "")], vec![typed(("E", "Exs", "exists", "PathExists"), "boolean")]), Box::new(retained::Stepped(Action::HasPath)), &["boolean"]);
    register_row(
        registry,
        row(
            "find",
            "Find",
            "Find",
            "Read",
            "🕵️",
            "Finds every path whose key or value matches",
            vec![source(), any_default(("Q", "Qry", "query", "Query")), text_in(("W", "In", "within", "SearchWithin"), "values"), text_in(("M", "Mode", "mode", "MatchMode"), "equals")],
            vec![list_of(("P", "Path", "paths", "MatchingPaths"), "text"), count()],
        ),
        Box::new(retained::Stepped(Action::Find)),
        &["list", "number"],
    );

    register_row(registry, row("set", "Set", "Set", "Change", "✏️", "Adds or replaces a key", vec![source(), key(), any_default(("V", "Val", "value", "Value"))], vec![dictionary_out("UpdatedDictionary")]), Box::new(Set), &["dictionary"]);
    register_row(registry, row("remove", "Remove", "Rem", "Change", "🗑️", "Removes a key", vec![source(), key()], vec![dictionary_out("ReducedDictionary")]), Box::new(Remove), &["dictionary"]);
    register_row(registry, row("setPath", "Set Path", "SetP", "Change", "🖊️", "Writes a value at a dotted path", vec![source(), text_in(PATH, "key"), any_default(("V", "Val", "value", "Value"))], vec![dictionary_out("UpdatedDictionary")]), Box::new(retained::Stepped(Action::SetPath)), &["dictionary"]);
    register_row(registry, row("removePath", "Remove Path", "RemP", "Change", "✂️", "Removes what a dotted path leads to", vec![source(), text_in(PATH, "key")], vec![dictionary_out("ReducedDictionary")]), Box::new(retained::Stepped(Action::RemovePath)), &["dictionary"]);
    register_row(registry, row("rename", "Rename", "Ren", "Change", "🏷️", "Gives an entry another key", vec![source(), text_in(("F", "From", "from", "FromKey"), ""), text_in(("T", "To", "to", "ToKey"), "")], vec![dictionary_out("RenamedDictionary")]), Box::new(retained::Stepped(Action::Rename)), &["dictionary"]);
    register_row(registry, row("pick", "Pick", "Pick", "Change", "🫳️", "Keeps only the named keys", vec![source(), names_in(NAMES)], vec![dictionary_out("PickedDictionary")]), Box::new(retained::Stepped(Action::Pick)), &["dictionary"]);
    register_row(registry, row("omit", "Omit", "Omit", "Change", "🙅️", "Drops the named keys", vec![source(), names_in(NAMES)], vec![dictionary_out("RemainingDictionary")]), Box::new(retained::Stepped(Action::Omit)), &["dictionary"]);
    register_row(registry, Row { variadic: true, ..row("merge", "Merge", "Merg", "Change", "🔀️", "Merges dictionaries, later keys win", vec![], vec![dictionary_result("MergedDictionary")]) }, Box::new(retained::Stepped(Action::Merge)), &["dictionary"]);
    register_row(registry, Row { variadic: true, ..row("mergeDeep", "Merge Deep", "Deep", "Change", "🫧️", "Merges nested dictionaries, later values win", vec![], vec![dictionary_result("DeeplyMergedDictionary")]) }, Box::new(retained::Stepped(Action::MergeDeep)), &["dictionary"]);
    register_row(
        registry,
        row(
            "sortKeys",
            "Sort Keys",
            "Sort",
            "Change",
            "🔃️",
            "Lists keys and values in a chosen order",
            vec![source(), text_in(("O", "Ord", "order", "SortOrder"), "natural"), boolean_in(("I", "Case", "ignoreCase", "IgnoreCase"), false)],
            vec![list_of(("K", "Keys", "keys", "SortedKeys"), "text"), typed(("V", "Vals", "values", "SortedValues"), "list")],
        ),
        Box::new(retained::Stepped(Action::SortKeys)),
        &["list"],
    );
    register_row(
        registry,
        row(
            "mapKeys",
            "Map Keys",
            "MapK",
            "Change",
            "🔁️",
            "Changes the case and affixes of every key",
            vec![source(), text_in(("P", "Pre", "prefix", "Prefix"), ""), text_in(("S", "Suf", "suffix", "Suffix"), ""), text_in(("C", "Case", "case", "LetterCase"), "keep")],
            vec![dictionary_out("MappedDictionary")],
        ),
        Box::new(retained::Stepped(Action::MapKeys)),
        &["dictionary"],
    );

    register_row(registry, row("equal", "Equal", "Eq", "Compare", "🟰️", "Checks whether two dictionaries match", vec![dictionary_in(("L", "Left", "left", "Left")), dictionary_in(("R", "Rght", "right", "Right"))], vec![typed(("E", "Eq", "equal", "AreEqual"), "boolean")]), Box::new(retained::Stepped(Action::Equal)), &["boolean"]);
    register_row(
        registry,
        row(
            "difference",
            "Difference",
            "Diff",
            "Compare",
            "🔬️",
            "Lists the added, removed and changed paths",
            vec![dictionary_in(("B", "Bef", "before", "Before")), dictionary_in(("A", "Aft", "after", "After"))],
            vec![
                dictionary(("D", "Diff", "difference", "Difference")),
                list_of(("A", "Add", "added", "AddedPaths"), "text"),
                list_of(("R", "Rem", "removed", "RemovedPaths"), "text"),
                list_of(("C", "Chg", "changed", "ChangedPaths"), "text"),
            ],
        ),
        Box::new(retained::Stepped(Action::Difference)),
        &["dictionary", "list"],
    );
    register_row(registry, row("applyDifference", "Apply Difference", "Appl", "Compare", "⏩️", "Replays a difference on a dictionary", vec![source(), dictionary_in(("F", "Diff", "difference", "Difference"))], vec![dictionary_out("PatchedDictionary")]), Box::new(retained::Stepped(Action::ApplyDifference)), &["dictionary"]);

    register_row(registry, row("toTable", "To Table", "ToTb", "Tables", "↔️", "Turns rows into columns", vec![list_in(ROWS, "dictionary")], vec![dictionary(("T", "Tab", "table", "Table")), list_of(("C", "Cols", "columns", "ColumnNames"), "text")]), Box::new(retained::Stepped(Action::ToTable)), &["dictionary", "list"]);
    register_row(registry, row("fromTable", "From Table", "FrTb", "Tables", "↕️", "Turns columns into rows", vec![dictionary_in(("T", "Tab", "table", "Table"))], vec![rows_out()]), Box::new(retained::Stepped(Action::FromTable)), &["list"]);
    register_row(registry, row("column", "Column", "Col", "Tables", "🏛️", "Lists the cells of one column", vec![list_in(ROWS, "dictionary"), text_in(COLUMN, "")], vec![typed(("V", "Vals", "values", "Cells"), "list")]), Box::new(retained::Stepped(Action::Column)), &["list"]);
    register_row(registry, row("whereEquals", "Where Equals", "Whr", "Tables", "🎯️", "Keeps the rows whose column has a value", vec![list_in(ROWS, "dictionary"), text_in(COLUMN, ""), any_default(("V", "Val", "value", "Value"))], vec![list_of(("M", "Rows", "matches", "MatchingRows"), "dictionary"), count()]), Box::new(retained::Stepped(Action::WhereEquals)), &["list", "number"]);
    register_row(
        registry,
        row(
            "joinBy",
            "Join By",
            "Join",
            "Tables",
            "🔗️",
            "Joins two tables on a shared column",
            vec![list_in(("L", "Left", "left", "LeftRows"), "dictionary"), list_in(("R", "Rght", "right", "RightRows"), "dictionary"), text_in(COLUMN, "id"), text_in(("M", "Mode", "mode", "JoinMode"), "inner")],
            vec![list_of(("J", "Rows", "rows", "JoinedRows"), "dictionary")],
        ),
        Box::new(retained::Stepped(Action::JoinBy)),
        &["list"],
    );

    register_row(registry, row("toJson", "To JSON", "Json", "Convert", "🧾️", "Writes a dictionary as JSON text", vec![source(), boolean_in(("I", "Ind", "indented", "Indented"), false)], vec![typed(("J", "JSON", "json", "JsonText"), "text")]), Box::new(retained::Stepped(Action::ToJson)), &["text"]);
    register_row(registry, row("fromJson", "From JSON", "Pars", "Convert", "📥️", "Reads JSON text", vec![text_in(("J", "JSON", "json", "JsonText"), "{}")], vec![channel(("P", "Val", "parsed", "ParsedValue"))]), Box::new(retained::Stepped(Action::FromJson)), &["value"]);
    register_row(
        registry,
        row(
            "toCsv",
            "To CSV",
            "Csv",
            "Convert",
            "📄️",
            "Writes rows as CSV text",
            vec![list_in(ROWS, "dictionary"), names_in(("C", "Cols", "columns", "ColumnOrder")), text_in(SEPARATOR, ","), text_in(QUOTE, "\""), boolean_in(DECIMAL_COMMA, false), boolean_in(HEADER, true)],
            vec![typed(("V", "CSV", "csv", "CsvText"), "text")],
        ),
        Box::new(retained::Stepped(Action::ToCsv)),
        &["text"],
    );
    register_row(
        registry,
        row(
            "fromCsv",
            "From CSV",
            "RCsv",
            "Convert",
            "📑️",
            "Reads CSV text as rows",
            vec![text_in(("V", "CSV", "csv", "CsvText"), ""), text_in(SEPARATOR, ","), text_in(QUOTE, "\""), boolean_in(DECIMAL_COMMA, false), boolean_in(HEADER, true), boolean_in(("T", "Type", "types", "DetectTypes"), true)],
            vec![rows_out(), list_of(("C", "Cols", "columns", "ColumnNames"), "text")],
        ),
        Box::new(retained::Stepped(Action::FromCsv)),
        &["list"],
    );
    registry.finalize();
}

// #region 🔖️Manifest
/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    use flow_extension_sdk::build_manifest_json;
    build_manifest_json(
        "dictionary",
        "Dictionary",
        env!("CARGO_PKG_VERSION"),
        &neural_engine::ColdOwner::new(module_registry()),
        vec!["onStartup".into()],
        vec![],
        vec![],
        vec![],
    )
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
/// 🧩️ Runtime-installable flow extension bundle for `dictionary`.
pub mod extension_guest {
    use super::{extension_manifest_json, module_registry};
    use flow_extension_sdk::{flow_extension_topic_contribution};
    use semio_framework::{Fault, FaultCode, FaultOrigin};
    use semio_plugin::{ExecutionMode, ExtensionBundle};

    const FLOW_APP_ID: &str = "flow-play";
    const PROCEDURAL3D_APP_ID: &str = "procedural3d-play";
    const EXTENSION_ID: &str = "dictionary";
    const EXTENSION_LABEL: &str = "Dictionary";

    // 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires
    // a plain sync fn). `.mode`/`.contributes_topic`/`.handler` are still `async fn` in
    // `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's
    // path_scope); bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request.
    // See R9.
    pub fn bundle() -> ExtensionBundle {
        let manifest_json = extension_manifest_json();
        let flow_topic = flow_extension_topic_contribution(FLOW_APP_ID, EXTENSION_ID, EXTENSION_LABEL, "dictionary", &manifest_json);
        let procedural3d_topic = flow_extension_topic_contribution(PROCEDURAL3D_APP_ID, EXTENSION_ID, EXTENSION_LABEL, "dictionary", &manifest_json);
        let bundle = ExtensionBundle::new("flow-extension-dictionary", semio_plugin::LocalizedLabel::native(EXTENSION_LABEL, "Wörterbuch"), env!("CARGO_PKG_VERSION")).extends("flow").depends_on("flow", semio_framework::tree_pin!());
        let bundle = bundle.mode(ExecutionMode::Linked);
        let bundle = bundle.contributes_topic(flow_topic.topic, flow_topic.payload);
        let bundle = bundle.contributes_topic(procedural3d_topic.topic, procedural3d_topic.payload);
        bundle.resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate")
    }

    #[cfg(test)]
    include!("🧪️tests/🔬️extension-guest-standalone/🦀️.rs");

}
// #endregion 🔖️ExtensionGuest
