//! 🛠️ Table-driven operator declaration: channel specifications, argument reading with the declared defaults and the engine boundary.

use super::model::{Data, NODE_LIMIT};
use super::retained::Stepped;
use flow_extension_sdk::authoring::support::{Dictionary, EvalError, Operator, OperatorPlanAdmission, RetainedCloneGrant, RetainedCloneProgress, ValueError};
use neural_engine::{Atom, ChannelSpec, ColdDictionaryBuilder, OperatorImpl, OperatorInfo, Registry, Value, VariadicSpec};
use std::future::Future;
use std::pin::Pin;

pub const ELEMENTS: &[&str] = &["material", "space", "wall", "slab", "column", "window", "beam", "door", "opening", "roof", "stair", "railing", "curtainWall", "foundation", "furniture"];
pub const MODELS: &[&str] = &["site", "building", "story", "space", "wall", "slab", "column", "window", "beam", "door", "opening", "roof", "stair", "railing", "curtainWall", "foundation", "furniture"];
pub const ANY: &[&str] = &["material", "space", "wall", "slab", "column", "window", "beam", "door", "opening", "roof", "stair", "railing", "curtainWall", "foundation", "furniture", "site", "building", "story", "zone", "group"];
pub const SCALARS: &[&str] = &["number", "text", "boolean"];

/// 🔌️ The declared type and default of one channel.
#[derive(Clone, Copy)]
pub enum Type {
    Number(f64),
    Text(&'static str),
    Scalar(&'static str),
    Element(&'static [&'static str]),
    Optional(&'static [&'static str]),
    List(&'static [&'static str]),
    Variadic(&'static [&'static str]),
}

pub type Outputs = Result<Vec<(&'static str, Data)>, String>;

pub type Task = Pin<Box<dyn Future<Output = Outputs> + Send>>;

/// 🏃️ How an operator runs: at once when its work is bounded, or as a stepped job when it grows with the model.
#[derive(Clone, Copy)]
pub enum Run {
    Bounded(fn(&Arguments) -> Outputs),
    Growing(fn(Arguments) -> Task),
}

/// 🪜️ Wraps an async operator function as a growing run.
macro_rules! growing {
    ($run:ident) => {
        super::operator::Run::Growing(|args| Box::pin(async move { $run(&args, &mut super::model::Pace::default()).await }))
    };
}
pub(crate) use growing;

/// 📇️ One operator: its catalogue data, channels and pure function.
pub struct Definition {
    pub id: &'static str,
    pub name: &'static str,
    pub abbreviation: &'static str,
    pub icon: &'static str,
    pub summary: &'static str,
    pub group: &'static str,
    pub inputs: &'static [(&'static str, Type)],
    pub outputs: &'static [(&'static str, &'static [&'static str])],
    pub run: Run,
}

impl Definition {
    /// 🧾️ The arguments of one evaluation: the connected values with the declared defaults filled in.
    pub fn arguments(&self, mut values: Data) -> Arguments {
        for (name, kind) in self.inputs {
            if values.get(name).is_none() {
                match kind {
                    Type::Number(default) => values.set(name, Data::Number(*default)),
                    Type::Text(default) | Type::Scalar(default) => values.set(name, Data::text(*default)),
                    _ => {}
                }
            }
        }
        Arguments { values }
    }
}

/// 🏷️ Code, abbreviation and full name of every channel, unique across the extension.
pub fn labels(channel: &str) -> (&'static str, &'static str, &'static str) {
    match channel {
        "across" => ("Ac", "Acr", "Across"),
        "along" => ("Al", "Alng", "Along"),
        "ancestors" => ("An", "Anc", "Ancestors"),
        "angle" => ("Ag", "Ang", "Angle"),
        "area" => ("Ar", "Area", "Area"),
        "base" => ("Bs", "Base", "Base"),
        "beam" => ("Bm", "Beam", "Beam"),
        "building" => ("B", "Bld", "Building"),
        "buildings" => ("Bg", "Blds", "Buildings"),
        "category" => ("Ca", "Cat", "Category"),
        "children" => ("Ch", "Chld", "Children"),
        "code" => ("Cd", "Code", "Code"),
        "column" => ("C", "Col", "Column"),
        "conductivity" => ("Cn", "Cond", "Conductivity"),
        "count" => ("Ct", "Cnt", "Count"),
        "counts" => ("Cs", "Cnts", "Counts"),
        "curtainWall" => ("CW", "CWal", "CurtainWall"),
        "density" => ("Dn", "Dens", "Density"),
        "depth" => ("Dp", "Dpt", "Depth"),
        "door" => ("Do", "Door", "Door"),
        "element" => ("E", "Elm", "Element"),
        "elements" => ("Es", "Elms", "Elements"),
        "elevation" => ("Ev", "Elev", "Elevation"),
        "elevations" => ("El", "Elvs", "Elevations"),
        "extension" => ("Ex", "Ext", "Extension"),
        "findings" => ("Fi", "Find", "Findings"),
        "floorArea" => ("A", "FlA", "FloorArea"),
        "found" => ("Fd", "Fnd", "Found"),
        "foundation" => ("Fn", "Fdn", "Foundation"),
        "function" => ("Fc", "Fun", "Function"),
        "furniture" => ("Fu", "Furn", "Furniture"),
        "grid" => ("Gd", "Grid", "Grid"),
        "gross" => ("Gr", "Grs", "Gross"),
        "grossTotal" => ("GT", "GrsT", "GrossTotal"),
        "grossVolume" => ("V", "GrV", "GrossVolume"),
        "group" => ("Gp", "Grp", "Group"),
        "height" => ("H", "Hgt", "Height"),
        "heights" => ("Hs", "Hgts", "Heights"),
        "host" => ("Ho", "Host", "Host"),
        "hosted" => ("Hd", "Hstd", "Hosted"),
        "id" => ("Id", "Id", "Id"),
        "labels" => ("Lb", "Lbls", "Labels"),
        "language" => ("Ln", "Lang", "Language"),
        "latitude" => ("La", "Lat", "Latitude"),
        "layer" => ("Ly", "Lyr", "Layer"),
        "layers" => ("Ls", "Lyrs", "Layers"),
        "leaves" => ("Lv", "Leaf", "Leaves"),
        "length" => ("L", "Len", "Length"),
        "longitude" => ("Lo", "Lon", "Longitude"),
        "masses" => ("Ms", "Mass", "Masses"),
        "material" => ("M", "Mat", "Material"),
        "materials" => ("Mt", "Mats", "Materials"),
        "maxRiser" => ("MR", "MaxR", "MaxRiser"),
        "model" => ("Md", "Mdl", "Model"),
        "name" => ("N", "Name", "Name"),
        "names" => ("Ns", "Nams", "Names"),
        "net" => ("Nt", "Net", "Net"),
        "netTotal" => ("NT", "NetT", "NetTotal"),
        "nodes" => ("Nd", "Node", "Nodes"),
        "number" => ("Nr", "No", "Number"),
        "offset" => ("Of", "Off", "Offset"),
        "opening" => ("Op", "Opng", "Opening"),
        "overhang" => ("Oh", "Ovhg", "Overhang"),
        "passed" => ("Pa", "Pass", "Passed"),
        "pitch" => ("Pi", "Pit", "Pitch"),
        "placed" => ("Pl", "Plcd", "Placed"),
        "points" => ("Pt", "Pts", "Points"),
        "populated" => ("Po", "Pop", "Populated"),
        "postSpacing" => ("PS", "Post", "PostSpacing"),
        "prefix" => ("Px", "Pre", "Prefix"),
        "railing" => ("Rl", "Rail", "Railing"),
        "ratio" => ("Ra", "Rat", "Ratio"),
        "rise" => ("Ri", "Rise", "Rise"),
        "roof" => ("R", "Roof", "Roof"),
        "set" => ("St", "Set", "Set"),
        "shape" => ("Sh", "Shp", "Shape"),
        "sill" => ("Si", "Sill", "Sill"),
        "site" => ("Se", "Site", "Site"),
        "slab" => ("S", "Slb", "Slab"),
        "space" => ("Sp", "Spc", "Space"),
        "spaces" => ("Ss", "Spcs", "Spaces"),
        "specificHeat" => ("SH", "Heat", "SpecificHeat"),
        "stair" => ("Sa", "Step", "Stair"),
        "stories" => ("Sr", "Stys", "Stories"),
        "story" => ("So", "Sty", "Story"),
        "strength" => ("Sg", "Str", "Strength"),
        "system" => ("Sy", "Sys", "System"),
        "text" => ("Tx", "Text", "Text"),
        "thickness" => ("T", "Thk", "Thickness"),
        "tread" => ("Td", "Trd", "Tread"),
        "trueNorth" => ("TN", "Nrth", "TrueNorth"),
        "type" => ("Ty", "Type", "Type"),
        "typeName" => ("Tn", "TyNm", "TypeName"),
        "types" => ("Ts", "Typs", "Types"),
        "up" => ("Up", "Up", "Up"),
        "updated" => ("U", "Upd", "Updated"),
        "uSpacing" => ("US", "USpc", "USpacing"),
        "usage" => ("Ug", "Use", "Usage"),
        "value" => ("Va", "Val", "Value"),
        "values" => ("Vs", "Vals", "Values"),
        "volumes" => ("Vm", "Vols", "Volumes"),
        "vSpacing" => ("VS", "VSpc", "VSpacing"),
        "wall" => ("W", "Wal", "Wall"),
        "width" => ("Wd", "Wid", "Width"),
        "window" => ("Wi", "Win", "Window"),
        "windowArea" => ("WA", "WinA", "WindowArea"),
        "x" => ("X", "X", "X"),
        "xSpacings" => ("XS", "XSpc", "XSpacings"),
        "y" => ("Y", "Y", "Y"),
        "ySpacings" => ("YS", "YSpc", "YSpacings"),
        "z" => ("Z", "Z", "Z"),
        "zone" => ("Zn", "Zone", "Zone"),
        _ => ("?", "?", "?"),
    }
}

fn flattened(items: Vec<&Data>) -> Vec<&Data> {
    items.into_iter().flat_map(|item| if item.kind() == "list" { flattened(item.items()) } else { vec![item] }).collect()
}

/// 📥️ The inputs of one evaluation with the declared defaults filled in.
pub struct Arguments {
    values: Data,
}

impl Arguments {
    pub fn get(&self, key: &str) -> Option<&Data> {
        self.values.get(key)
    }

    fn required(&self, key: &str) -> Result<&Data, String> {
        self.get(key).ok_or_else(|| format!("{key} is missing"))
    }

    /// ⚛️ The atom of a scalar input, written bare or wrapped.
    pub fn scalar(&self, key: &str) -> Result<&Data, String> {
        let value = self.required(key)?;
        match value {
            Data::Map(_) => value.get("value").filter(|inner| !matches!(inner, Data::Map(_))).ok_or_else(|| format!("{key} expects a single value")),
            _ => Ok(value),
        }
    }

    pub fn number(&self, key: &str) -> Result<f64, String> {
        self.scalar(key)?.as_f64().filter(|value| value.is_finite()).ok_or_else(|| format!("{key} expects a finite number"))
    }

    pub fn positive(&self, key: &str) -> Result<f64, String> {
        let value = self.number(key)?;
        if value > 0.0 { Ok(value) } else { Err(format!("{key} must be greater than zero")) }
    }

    pub fn non_negative(&self, key: &str) -> Result<f64, String> {
        let value = self.number(key)?;
        if value >= 0.0 { Ok(value) } else { Err(format!("{key} must not be negative")) }
    }

    pub fn text(&self, key: &str) -> Result<&str, String> {
        self.scalar(key)?.as_str().ok_or_else(|| format!("{key} expects a text"))
    }

    pub fn choice<'a>(&'a self, key: &str, options: &[&str]) -> Result<&'a str, String> {
        let value = self.text(key)?;
        if options.contains(&value) { Ok(value) } else { Err(format!("{key} must be one of {}", options.join(", "))) }
    }

    pub fn element(&self, key: &str, kinds: &[&str]) -> Result<&Data, String> {
        let value = self.required(key)?;
        if kinds.contains(&value.kind()) { Ok(value) } else { Err(format!("{key} expects {}", kinds.join(" or "))) }
    }

    pub fn optional(&self, key: &str, kinds: &[&str]) -> Result<Option<&Data>, String> {
        self.get(key).map(|_| self.element(key, kinds)).transpose()
    }

    /// 📃️ The items of a list or variadic input, each of one of the kinds.
    pub fn elements(&self, key: &str, kinds: &[&str]) -> Result<Vec<&Data>, String> {
        let single = self.get(key).filter(|value| value.kind() != "list");
        let items = flattened(single.map_or_else(|| self.values.list_at(key), |value| vec![value]));
        if items.len() > NODE_LIMIT {
            return Err(format!("{key} has more than {NODE_LIMIT} items"));
        }
        if items.iter().any(|item| !kinds.contains(&item.kind())) {
            return Err(format!("{key} expects {}", kinds.join(" or ")));
        }
        Ok(items)
    }

    /// 🔢️ A list of numbers, or the fallback when nothing is connected.
    pub fn numbers(&self, key: &str, fallback: &[f64]) -> Result<Vec<f64>, String> {
        if self.get(key).is_none() {
            return Ok(fallback.to_vec());
        }
        self.values
            .list_at(key)
            .into_iter()
            .map(|item| item.get("value").unwrap_or(item).as_f64().filter(|value| value.is_finite()).ok_or_else(|| format!("{key} expects a list of numbers")))
            .collect()
    }
}

pub fn number(value: f64) -> Data {
    Data::record("number", [("value", Data::Number(value))])
}

pub fn text(value: impl Into<String>) -> Data {
    Data::record("text", [("value", Data::text(value))])
}

pub fn boolean(value: bool) -> Data {
    Data::record("boolean", [("value", Data::Boolean(value))])
}

/// 🔎️ Borrows an engine value into the data tree.
pub fn decode(value: &Value) -> Data {
    match value {
        Value::Atom(Atom::Null) => Data::Null,
        Value::Atom(Atom::Boolean(value)) => Data::Boolean(*value),
        Value::Atom(Atom::Integer(value)) => Data::Integer(*value),
        Value::Atom(Atom::Decimal(value)) => Data::Number(*value),
        Value::Atom(Atom::String(value)) => Data::Text(value.clone()),
        Value::Dictionary(dictionary) => decode_dictionary(dictionary),
    }
}

fn decode_dictionary(dictionary: &Dictionary) -> Data {
    Data::Map(dictionary.iter().map(|(key, value)| (key.clone(), decode(value))).collect())
}

pub const NOT_FINITE: &str = "the result is not a finite number";

fn finite(value: &Data) -> bool {
    match value {
        Data::Number(value) => value.is_finite(),
        Data::Map(map) => map.values().all(finite),
        _ => true,
    }
}

fn encode(value: Data) -> Value {
    Value::Atom(match value {
        Data::Null => Atom::Null,
        Data::Boolean(value) => Atom::Boolean(value),
        Data::Integer(value) => Atom::Integer(value),
        Data::Number(value) => Atom::Decimal(value),
        Data::Text(value) => Atom::String(value),
        Data::Map(map) => {
            let mut builder = ColdDictionaryBuilder::new();
            for (key, value) in map {
                builder.insert(key, encode(value));
            }
            return Value::Dictionary(builder.finish());
        }
    })
}

struct Runner(&'static Definition, fn(&Arguments) -> Outputs);

impl Operator for Runner {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        let outputs = (self.1)(&self.0.arguments(decode_dictionary(input))).map_err(EvalError::InvalidInput)?;
        if outputs.iter().any(|(_, value)| !finite(value)) {
            return Err(EvalError::InvalidInput(NOT_FINITE.into()));
        }
        let mut builder = ColdDictionaryBuilder::new();
        for (name, value) in outputs {
            builder.insert(name.to_string(), encode(value));
        }
        Ok(builder.finish())
    }

    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        neural_engine::admit_direct(Box::new(Runner(self.0, self.1)), input, grant)
    }
    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> {
        Ok(neural_engine::direct_route_bytes(size_of::<Self>()))
    }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(1)
    }
}

fn channel(name: &str, value_types: &[&str]) -> ChannelSpec {
    let (code, abbreviation, full_name) = labels(name);
    ChannelSpec::named(code, abbreviation, name, full_name).with_value_types(value_types)
}

fn input_channel(name: &str, kind: Type) -> ChannelSpec {
    let wrapped = |value: Data| encode(value);
    match kind {
        Type::Number(default) => channel(name, &["number"]).with_default(wrapped(number(default))),
        Type::Text(default) => channel(name, &["text"]).with_default(wrapped(text(default))),
        Type::Scalar(default) => channel(name, SCALARS).with_default(wrapped(text(default))),
        Type::Element(kinds) | Type::Optional(kinds) => channel(name, kinds),
        Type::List(items) => channel(name, &["list"]).with_item_types(items).with_cardinality(neural_engine::Cardinality::ZeroOrMore),
        Type::Variadic(items) => channel(name, items),
    }
}

/// 📦️ Registers a table of operators.
pub fn register(registry: &mut Registry, definitions: &'static [Definition]) {
    for definition in definitions {
        let variadic = definition.inputs.iter().find(|(_, kind)| matches!(kind, Type::Variadic(_)));
        let info = OperatorInfo {
            id: definition.id.into(),
            extension: "bim".into(),
            name: definition.name.into(),
            abbreviation: definition.abbreviation.into(),
            icon: definition.icon.into(),
            summary: definition.summary.into(),
            inputs: definition.inputs.iter().filter(|(_, kind)| !matches!(kind, Type::Variadic(_))).map(|(name, kind)| input_channel(name, *kind)).collect(),
            outputs: definition
                .outputs
                .iter()
                .map(|(name, types)| {
                    let output = channel(name, types);
                    if *types == ["list"] { output.with_cardinality(neural_engine::Cardinality::ZeroOrMore) } else { output }
                })
                .collect(),
            variadic_input: variadic.map(|(name, _)| VariadicSpec { slot_key: (*name).into(), min: usize::from(*name == "stories"), max: None }),
            group: vec![definition.group.into()],
            ..Default::default()
        };
        let produces: Vec<&str> = definition.outputs.iter().flat_map(|(_, types)| types.iter().copied()).collect();
        let operator: Box<dyn Operator> = match definition.run {
            Run::Bounded(run) => Box::new(Runner(definition, run)),
            Run::Growing(run) => Box::new(Stepped(definition, run)),
        };
        registry.register_operator(info, vec![OperatorImpl { schemas: vec![], operator }], &produces);
    }
}
