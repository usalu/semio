//! 🧰️ Bim domain model: the engine-independent data tree, stable ids, containment and the face rules shared by all operators.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub const NODE_LIMIT: usize = 20_000;
pub const DEPTH_LIMIT: usize = 32;
pub const TOLERANCE: f64 = 1e-9;
/// 🍰️ Items processed between two yields of a job.
pub const SLICE: usize = 256;
pub const OPENINGS: [&str; 3] = ["window", "door", "opening"];
const CHILD_KEYS: [&str; 6] = ["buildings", "stories", "slab", "elements", "spaces", "hosted"];

/// ⏸️ Yields after every slice of work so a job can report progress and observe cancellation.
#[derive(Default)]
pub struct Pace {
    used: usize,
}

struct Yield(bool);

impl Future for Yield {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        Poll::Pending
    }
}

impl Pace {
    /// 👣️ Counts one item of work.
    pub async fn tick(&mut self) {
        self.used += 1;
        if self.used >= SLICE {
            self.used = 0;
            Yield(false).await;
        }
    }
}

/// 🌳️ One value of a model, free of engine ownership rules.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Data {
    #[default]
    Null,
    Boolean(bool),
    Integer(i64),
    Number(f64),
    Text(String),
    Map(BTreeMap<String, Data>),
}

impl Data {
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    pub fn record<'a>(kind: &str, fields: impl IntoIterator<Item = (&'a str, Data)>) -> Self {
        let mut map: BTreeMap<String, Data> = fields.into_iter().map(|(key, value)| (key.to_string(), value)).collect();
        map.insert("$schema".into(), Self::text(kind));
        Self::Map(map)
    }

    pub fn list(items: impl IntoIterator<Item = Data>) -> Self {
        let mut map: BTreeMap<String, Data> = items.into_iter().enumerate().map(|(index, item)| (index.to_string(), item)).collect();
        map.insert("$schema".into(), Self::text("list"));
        Self::Map(map)
    }

    pub fn get(&self, key: &str) -> Option<&Data> {
        match self {
            Self::Map(map) => map.get(key).filter(|value| **value != Self::Null),
            _ => None,
        }
    }

    pub fn set(&mut self, key: &str, value: Data) {
        if let Self::Map(map) = self {
            map.insert(key.into(), value);
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Integer(value) => Some(*value as f64),
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Text(value) => Some(value),
            _ => None,
        }
    }

    pub fn kind(&self) -> &str {
        self.get("$schema").and_then(Data::as_str).unwrap_or("")
    }

    pub fn number(&self, key: &str) -> f64 {
        self.get(key).and_then(Data::as_f64).unwrap_or(0.0)
    }

    pub fn string(&self, key: &str) -> &str {
        self.get(key).and_then(Data::as_str).unwrap_or("")
    }

    pub fn entries(&self) -> Vec<(&str, &Data)> {
        match self {
            Self::Map(map) => map.iter().filter(|(key, _)| *key != "$schema").map(|(key, value)| (key.as_str(), value)).collect(),
            _ => Vec::new(),
        }
    }

    pub fn items(&self) -> Vec<&Data> {
        let mut entries = self.entries();
        entries.sort_by_key(|(key, _)| (key.parse::<usize>().unwrap_or(usize::MAX), *key));
        entries.into_iter().map(|(_, value)| value).collect()
    }

    pub fn list_at(&self, key: &str) -> Vec<&Data> {
        self.get(key).map(Data::items).unwrap_or_default()
    }

    /// 🪞️ A deep copy that yields between values.
    pub fn copy<'a>(&'a self, pace: &'a mut Pace) -> Pin<Box<dyn Future<Output = Data> + Send + 'a>> {
        Box::pin(async move {
            pace.tick().await;
            match self {
                Self::Map(map) => {
                    let mut copied = BTreeMap::new();
                    for (key, value) in map {
                        copied.insert(key.clone(), value.copy(pace).await);
                    }
                    Self::Map(copied)
                }
                atom => atom.clone(),
            }
        })
    }
}

/// 🪞️ Copies borrowed values into an owned list, yielding between values.
pub async fn copies(values: Vec<&Data>, pace: &mut Pace) -> Vec<Data> {
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        out.push(value.copy(pace).await);
    }
    out
}

/// 📏️ Writes a length for a message with at most three decimals.
pub fn shown(value: f64) -> String {
    format!("{}", (value * 1000.0).round() / 1000.0 + 0.0)
}

fn canonical(value: &Data, out: &mut String) {
    match value {
        Data::Null => out.push('z'),
        Data::Boolean(value) => out.push_str(if *value { "b1" } else { "b0" }),
        Data::Integer(value) => canonical(&Data::Number(*value as f64), out),
        Data::Number(value) => out.push_str(&format!("n{:016x}", (value + 0.0).to_bits())),
        Data::Text(value) => out.push_str(&format!("s{}:{value}", value.len())),
        Data::Map(map) => {
            out.push('{');
            for (key, value) in map {
                canonical(&Data::Text(key.clone()), out);
                canonical(value, out);
            }
            out.push('}');
        }
    }
}

/// 🔑️ The stable id of content: its kind and the FNV-1a hash of its canonical form.
pub fn derived_id(content: &Data) -> String {
    let mut text = String::new();
    canonical(content, &mut text);
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3));
    format!("{}-{hash:016x}", content.kind())
}

/// 🪪️ The id an element carries, or the one derived from its content when it has none.
pub fn id_of(element: &Data) -> String {
    match element.string("id") {
        "" => derived_id(element),
        id => id.to_string(),
    }
}

/// 👶️ The direct parts of a node: what it contains or hosts.
pub fn children(node: &Data) -> Vec<&Data> {
    CHILD_KEYS
        .iter()
        .filter_map(|key| node.get(key))
        .flat_map(|value| if value.kind() == "list" { value.items() } else { vec![value] })
        .filter(|value| !value.kind().is_empty())
        .collect()
}

/// 🚶️ One node met while walking a model, with the position of its parent in the walk.
pub struct Visit<'a> {
    pub node: &'a Data,
    pub parent: Option<usize>,
    pub depth: usize,
}

/// 🚶️ Lists a model depth first, parents before children; refuses models beyond the size limits.
pub async fn walk<'a>(root: &'a Data, pace: &mut Pace) -> Result<Vec<Visit<'a>>, String> {
    let mut out = Vec::new();
    let mut pending = vec![(root, None, 0)];
    while let Some((node, parent, depth)) = pending.pop() {
        if out.len() >= NODE_LIMIT || depth > DEPTH_LIMIT {
            return Err(format!("the model has more than {NODE_LIMIT} elements or {DEPTH_LIMIT} levels"));
        }
        pace.tick().await;
        let index = out.len();
        out.push(Visit { node, parent, depth });
        pending.extend(children(node).into_iter().rev().map(|child| (child, Some(index), depth + 1)));
    }
    Ok(out)
}

/// 📐️ The host face of an element as extent along and across: wall length and height, slab width and depth.
pub fn face(element: &Data) -> Option<(f64, f64)> {
    let pair = |u: &str, v: &str| Some((element.number(u), element.number(v)));
    match element.kind() {
        "wall" | "curtainWall" => pair("length", "height"),
        "slab" | "foundation" => pair("width", "depth"),
        "roof" => Some((element.number("width") + 2.0 * element.number("overhang"), element.number("depth") + 2.0 * element.number("overhang"))),
        "window" | "door" | "opening" => pair("width", "height"),
        _ => None,
    }
}

/// ⛰️ Surface area per plan area: a pitched gable or hip roof is larger than its footprint.
pub fn slope(element: &Data) -> f64 {
    if element.kind() == "roof" && element.string("shape") != "flat" { 1.0 / element.number("pitch").to_radians().cos() } else { 1.0 }
}

pub fn gross_area(element: &Data) -> Option<f64> {
    match element.kind() {
        "space" => Some(element.number("area")),
        _ => face(element).map(|(u, v)| u * v * slope(element)),
    }
}

pub fn net_area(element: &Data) -> Option<f64> {
    let gross = gross_area(element)?;
    let openings: f64 = element.list_at("hosted").iter().filter(|child| OPENINGS.contains(&child.kind())).map(|child| child.number("width") * child.number("height")).sum();
    Some((gross - openings * slope(element)).max(0.0))
}

pub fn volume(element: &Data, area: fn(&Data) -> Option<f64>) -> Option<f64> {
    match element.kind() {
        "wall" | "slab" | "roof" | "foundation" | "curtainWall" => area(element).map(|area| area * element.number("thickness")),
        "column" => Some(element.number("width") * element.number("depth") * element.number("height")),
        "beam" => Some(element.number("length") * element.number("width") * element.number("depth")),
        "space" => Some(element.number("area") * element.number("height")),
        _ => None,
    }
}

/// 🪟️ An opening on a host face, from its position and size.
pub fn rectangle(opening: &Data) -> [f64; 4] {
    let (u, v) = (opening.number("offset"), opening.number("sill"));
    [u, v, u + opening.number("width"), v + opening.number("height")]
}

pub fn overlap(a: [f64; 4], b: [f64; 4]) -> bool {
    a[2].min(b[2]) - a[0].max(b[0]) > TOLERANCE && a[3].min(b[3]) - a[1].max(b[1]) > TOLERANCE
}

/// 🚫️ The extent of an opening that leaves its host face, along it or across it.
pub struct Overrun {
    pub across: bool,
    pub from: f64,
    pub to: f64,
    pub limit: f64,
}

impl Overrun {
    /// 💬️ The English sentence of this overrun for an opening and a host of the given kinds.
    pub fn sentence(&self, opening: &str, host: &str) -> String {
        let (way, extent) = if self.across { ("across", "height") } else { ("along", "length") };
        format!("{opening} does not fit in {host}: it spans {} to {} m {way} a {extent} of {} m", shown(self.from), shown(self.to), shown(self.limit))
    }
}

/// 🚫️ How an opening leaves its host, if it does.
pub fn outside(opening: &Data, host: &Data) -> Option<Overrun> {
    let (length, height) = face(host)?;
    let [from, low, to, high] = rectangle(opening);
    if from < -TOLERANCE || to > length + TOLERANCE {
        return Some(Overrun { across: false, from, to, limit: length });
    }
    (low < -TOLERANCE || high > height + TOLERANCE).then_some(Overrun { across: true, from: low, to: high, limit: height })
}
