//! 🧬️ IfcSnapshot schema — OWN typed model of the IFC4 EXPRESS-schema data (ticket
//! 26/08/10/ARTIFACT-SYSTEM-OVERHAUL-REAL-CODECS-RUNTIME-REUSE-EVOLUTION, W0 §7's most severe
//! finding: the prior `IfcSnapshot.document: semio_s_artifact_stdio_contract::part21::Part21Document` used STEP's
//! own persisted type verbatim as this artifact's snapshot). IFC4 rides the same ISO 10303-21
//! Part-21 EXCHANGE-STRUCTURE grammar as STEP (both real, both documented on
//! `semio_s_artifact_stdio_contract::part21`'s own module doc as a legitimate shared low-level tokenizer — same
//! spirit as OPC being shared by the OOXML trio), but the DATA MODEL is IFC4's own EXPRESS
//! schema, semantically unrelated to AP214 — so this snapshot declares its OWN
//! `IfcEntity`/`IfcValue`/`IfcHeader` types (a near-duplicate of STEP's value grammar shape,
//! which is CORRECT per the plan's specific-over-generic mandate) and converts to/from the
//! shared `Part21Document` only at the parse/write boundary, never storing it.
//! https://www.iso.org/standard/70303.html (IFC4) / https://www.iso.org/standard/63141.html (Part 21)

/// 🏷️ Document schema / DSL envelope id.
pub const STDIO_IFC_DOCUMENT_SCHEMA: &str = "stdio.ifc";

use framework_schema::ArtifactSchema;
use semio_s_artifact_stdio_contract::part21::{Part21Document, Part21Header, Part21Instance, Part21Value};
#[cfg(test)] use semio_s_artifact_stdio_contract::part21::{parse_part21};

//#region 🔖️Value
/// 🔤️ One typed value in IFC4's Part-21 argument-list syntax — own enum, mirrors
/// `semio_s_artifact_stdio_contract::part21::Part21Value`'s shape but is IFC's own type (never shared cross-artifact).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", content = "value", rename_all = "camelCase")]
#[derive(Default)]
pub enum IfcValue {
    /// 🎛️ `$` — attribute explicitly unset.
    #[default]
    Unset,
    /// 🔖️ `*` — attribute derived from a supertype, not stored here.
    Derived,
    Integer(i64),
    Real(f64),
    String(String),
    Binary(String),
    /// 🔀️ `.EDGE.` style enumeration literal (name kept without the surrounding dots).
    Enum(String),
    /// 🔗️ `#N` — a reference to another entity's id.
    Reference(u64),
    /// 🤝️ `(a, b, c)` — a parenthesized list of values (SET/LIST/ARRAY, all indistinguishable at the
    /// Part-21 syntax level).
    Aggregate(Vec<IfcValue>),
    /// 📜️ `IFCLENGTHMEASURE(3000.)` — a "defined type" wrapper: EXPRESS keyword + its own arg list.
    TypedValue(IfcTypedValue),
}

/// 🏷️ The payload record of [`IfcValue::TypedValue`]: the EXPRESS keyword plus its own argument list.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct IfcTypedValue {
    pub name: String,
    pub items: Vec<IfcValue>,
}

impl IfcValue {
    /// 🛡️ Reports whether every nested Part 21 binary literal has valid leading padding-bit and hexadecimal content.
    pub fn binary_literals_admitted(&self) -> bool {
        let mut frontier = vec![self];
        while let Some(value) = frontier.pop() {
            match value {
                IfcValue::Binary(text) if !semio_s_artifact_stdio_contract::part21::is_part21_binary(text) => return false,
                IfcValue::Aggregate(items) => frontier.extend(items),
                IfcValue::TypedValue(typed) => frontier.extend(&typed.items),
                _ => {}
            }
        }
        true
    }
    pub fn as_reference(&self) -> Option<u64> {
        if let IfcValue::Reference(id) = self {
            Some(*id)
        } else {
            None
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let IfcValue::String(s) = self {
            Some(s.as_str())
        } else {
            None
        }
    }
    pub fn as_enum(&self) -> Option<&str> {
        if let IfcValue::Enum(s) = self {
            Some(s.as_str())
        } else {
            None
        }
    }
    pub fn as_real(&self) -> Option<f64> {
        match self {
            IfcValue::Real(r) => Some(*r),
            IfcValue::Integer(i) => Some(*i as f64),
            _ => None,
        }
    }
    pub fn as_aggregate(&self) -> Option<&[IfcValue]> {
        if let IfcValue::Aggregate(items) = self {
            Some(items.as_slice())
        } else {
            None
        }
    }
    pub fn as_typed(&self) -> Option<(&str, &[IfcValue])> {
        if let IfcValue::TypedValue(IfcTypedValue { name, items }) = self {
            Some((name.as_str(), items.as_slice()))
        } else {
            None
        }
    }
}
/// 🔍️ Compare retained value identity, including every binary64 bit, with depth-sized traversal storage.
pub fn ifc_arguments_identical(left: &[IfcValue], right: &[IfcValue]) -> bool {
    if left.len() != right.len() { return false; }
    let mut frames = vec![(left.iter(), right.iter())];
    while let Some((left, right)) = frames.last_mut() {
        let Some((left, right)) = left.next().zip(right.next()) else { frames.pop(); continue };
        let pair = match (left, right) {
            (IfcValue::Real(left), IfcValue::Real(right)) => {
                if left.to_bits() != right.to_bits() { return false; }
                continue;
            }
            (IfcValue::Aggregate(left), IfcValue::Aggregate(right)) => Some((left.as_slice(), right.as_slice())),
            (IfcValue::TypedValue(left), IfcValue::TypedValue(right)) if left.name == right.name => Some((left.items.as_slice(), right.items.as_slice())),
            _ if left == right => None,
            _ => return false,
        };
        if let Some((left, right)) = pair {
            if left.len() != right.len() { return false; }
            frames.push((left.iter(), right.iter()));
        }
    }
    true
}

/// 🧩️ Compare complete retained partial records without treating positive and negative zero as identical.
pub fn ifc_complex_identical(left: &[IfcComplexType], right: &[IfcComplexType]) -> bool {
    left.len() == right.len() && left.iter().zip(right).all(|(left, right)| left.name == right.name && ifc_arguments_identical(&left.args, &right.args))
}
//#endregion 🔖️Value

//#region 🔖️Entity
/// 🧩️ One additional `(TYPE(args...) ...)` member of an IFC4 Part-21 COMPLEX instance — beyond
/// the primary `name`/`args` carried on [`IfcEntity`] itself. Ordinary (non-complex) instances
/// carry an empty `complex` vec; nothing about a real complex instance's extra type members is
/// ever silently dropped (typed raw-retention, per the recipe).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct IfcComplexType {
    pub name: String,
    pub args: Vec<IfcValue>,
}

/// 📦️ One `#N = TYPE(args...);` IFC4 instance — id-keyed strong entity (per the recipe: numeric
/// id key, like STEP's own `#id` and PDF's `(id,gen)`). `name` is the EXPRESS entity type keyword
/// (e.g. `"IFCWALL"`, `"IFCPROJECT"`) — the generic `{id, name, args}` shape uniformly covers every
/// IFC4 entity type, matching how the format itself is structured; a derived analyzer view can
/// filter by `name` for domain-specific queries (see `engine::spatial`) without this snapshot
/// needing a hand-modeled Rust type per IFC entity kind.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct IfcEntity {
    pub id: u64,
    pub name: String,
    pub args: Vec<IfcValue>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub complex: Vec<IfcComplexType>,
}
//#endregion 🔖️Entity

//#region 🔖️Header
/// 📇️ The three standard `HEADER;` records (`FILE_DESCRIPTION`/`FILE_NAME`/`FILE_SCHEMA`), typed
/// via IFC's own [`IfcValue`] — kept as their raw tuple-of-values shape (not schema-interpreted
/// into named sub-fields), matching the recipe's "typed HEADER section" completeness target.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct IfcHeader {
    pub file_description: Vec<IfcValue>,
    pub file_name: Vec<IfcValue>,
    pub file_schema: Vec<IfcValue>,
}

/// 🌱 ISO 10303-21 §8.2's conformant minimum HEADER, in IFC's own value type — the exact mirror of
/// [`Part21Header::default`] (`iso_10303_21_minimum`), with IFC4 declared in `FILE_SCHEMA`. A derived all-empty default is NOT a fixed
/// point of this artifact's own codec: `write_part21` pads every mandatory record to its full
/// attribute arity and spells an empty `LIST[1:?] OF STRING` `('')`, so an all-empty header would
/// come back from `parse_dsl`/`decode_pack` as this one anyway.
/// https://www.iso.org/standard/63141.html
impl Default for IfcHeader {
    fn default() -> Self {
        Self { file_schema: vec![IfcValue::Aggregate(vec![IfcValue::String("IFC4".into())])], ..ifc_header_from_part21(&Part21Header::default()) }
    }
}
//#endregion 🔖️Header

//#region 🔖️Snapshot
/// 📸️ Persisted `stdio.ifc` snapshot — the full, lossless IFC4 Part-21 graph in IFC's OWN typed
/// model (never `semio_s_artifact_stdio_contract::part21::Part21Document`). Spatial structure/placement
/// matrices/property sets stay a derived analyzer view (`engine::spatial::analyze_spatial`,
/// which is handed a `Part21Document` built on demand via [`to_part21_document`]), not stored here.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.stdio.ifc")]
pub struct IfcSnapshot {
    #[state(artifact)]
    pub schema: String,
    #[state(artifact)]
    #[value(default)]
    pub header: IfcHeader,
    /// 🆔️ Id-keyed, order-preserving — the strong collection this artifact's diff/mutations work
    /// against (see `schema::diff::IfcEntitiesDiff`).
    #[state(artifact)]
    #[value(default)]
    pub entities: Vec<IfcEntity>,
}

impl Default for IfcSnapshot {
    fn default() -> Self {
        Self { schema: STDIO_IFC_DOCUMENT_SCHEMA.into(), header: IfcHeader::default(), entities: Vec::new() }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️Part21Conversion
/// 🔁️ `Part21Value` -> `IfcValue`, structurally 1:1 (own enum, recursive).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn ifc_value_from_part21(v: &Part21Value) -> IfcValue {
    match v {
        Part21Value::Ref(id) => IfcValue::Reference(*id),
        Part21Value::Str(s) => IfcValue::String(s.clone()),
        Part21Value::Binary(s) => IfcValue::Binary(s.clone()),
        Part21Value::Enum(s) => IfcValue::Enum(s.clone()),
        Part21Value::Int(i) => IfcValue::Integer(*i),
        Part21Value::Real(r) => IfcValue::Real(r.to_f64().unwrap_or_default()),
        Part21Value::List(items) => IfcValue::Aggregate(items.iter().map(ifc_value_from_part21).collect()),
        Part21Value::Typed { name, items } => IfcValue::TypedValue(IfcTypedValue { name: name.clone(), items: items.iter().map(ifc_value_from_part21).collect() }),
        Part21Value::Unset => IfcValue::Unset,
        Part21Value::Derived => IfcValue::Derived,
    }
}

/// 🔁️ `IfcValue` -> `Part21Value`, the exact inverse of [`ifc_value_from_part21`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn part21_value_from_ifc(v: &IfcValue) -> Part21Value {
    match v {
        IfcValue::Reference(id) => Part21Value::Ref(*id),
        IfcValue::String(s) => Part21Value::Str(s.clone()),
        IfcValue::Binary(s) => Part21Value::Binary(s.clone()),
        IfcValue::Enum(s) => Part21Value::Enum(s.clone()),
        IfcValue::Integer(i) => Part21Value::Int(*i),
        IfcValue::Real(r) => Part21Value::Real((*r).into()),
        IfcValue::Aggregate(items) => Part21Value::List(items.iter().map(part21_value_from_ifc).collect()),
        IfcValue::TypedValue(IfcTypedValue { name, items }) => Part21Value::Typed { name: name.clone(), items: items.iter().map(part21_value_from_ifc).collect() },
        IfcValue::Unset => Part21Value::Unset,
        IfcValue::Derived => Part21Value::Derived,
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn ifc_header_from_part21(h: &Part21Header) -> IfcHeader {
    IfcHeader { file_description: h.file_description.iter().map(ifc_value_from_part21).collect(), file_name: h.file_name.iter().map(ifc_value_from_part21).collect(), file_schema: h.file_schema.iter().map(ifc_value_from_part21).collect() }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn part21_header_from_ifc(h: &IfcHeader) -> Part21Header {
    Part21Header { file_description: h.file_description.iter().map(part21_value_from_ifc).collect(), file_name: h.file_name.iter().map(part21_value_from_ifc).collect(), file_schema: h.file_schema.iter().map(part21_value_from_ifc).collect() }
}

/// 🔁️ One `Part21Instance` -> `IfcEntity`: the first `(name, args)` pair becomes the entity's
/// primary `name`/`args`, any further pairs (real IFC4 COMPLEX instances, e.g.
/// `IfcQuantityArea`+`IfcPhysicalSimpleQuantity`) are retained verbatim in `complex`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn ifc_entity_from_instance(inst: &Part21Instance) -> IfcEntity {
    let mut pairs = inst.entities.iter();
    let (name, args) = match pairs.next() {
        Some((name, args)) => (name.clone(), args.iter().map(ifc_value_from_part21).collect()),
        None => (String::new(), Vec::new()),
    };
    let complex = pairs.map(|(name, args)| IfcComplexType { name: name.clone(), args: args.iter().map(ifc_value_from_part21).collect() }).collect();
    IfcEntity { id: inst.id, name, args, complex }
}

fn take_part21_values(values: Vec<Part21Value>) -> Vec<IfcValue> {
    values.into_iter().map(|value| match value {
        Part21Value::Str(value) => IfcValue::String(value),
        Part21Value::Binary(value) => IfcValue::Binary(value),
        Part21Value::Enum(value) => IfcValue::Enum(value),
        Part21Value::List(items) => IfcValue::Aggregate(take_part21_values(items)),
        Part21Value::Typed { name, items } => IfcValue::TypedValue(IfcTypedValue { name, items: take_part21_values(items) }),
        scalar => ifc_value_from_part21(&scalar),
    }).collect()
}

/// 🗂️ Moves the original Part 21 header strings into the IFC model.
pub fn into_ifc_header(header: Part21Header) -> IfcHeader {
    IfcHeader {
        file_description: take_part21_values(header.file_description),
        file_name: take_part21_values(header.file_name),
        file_schema: take_part21_values(header.file_schema),
    }
}

/// 📦️ Moves a fully parsed original Part 21 instance into the IFC model.
pub fn into_ifc_entity(instance: Part21Instance) -> IfcEntity {
    let mut components = instance.entities.into_iter();
    let (name, args) = components.next().unwrap_or_default();
    let complex = components.map(|(name, args)| IfcComplexType { name, args: take_part21_values(args) }).collect();
    IfcEntity { id: instance.id, name, args: take_part21_values(args), complex }
}

/// 🔁️ Exact inverse of [`ifc_entity_from_instance`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn instance_from_ifc_entity(e: &IfcEntity) -> Part21Instance {
    let mut entities = vec![(e.name.clone(), e.args.iter().map(part21_value_from_ifc).collect())];
    for c in &e.complex {
        entities.push((c.name.clone(), c.args.iter().map(part21_value_from_ifc).collect()));
    }
    Part21Instance { id: e.id, entities }
}

/// 📤️ Builds the shared generic Part-21 graph from `snapshot` — used at the parse/write boundary
/// (codecs below) and by the derived spatial analyzer (`engine::spatial::analyze_spatial`), which
/// still walks the generic graph shape for its relationship-graph traversal.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn to_part21_document(snapshot: &IfcSnapshot) -> Part21Document {
    Part21Document { header: part21_header_from_ifc(&snapshot.header), instances: snapshot.entities.iter().map(instance_from_ifc_entity).collect() }
}

/// 📥️ Builds an `IfcSnapshot` from a parsed generic Part-21 graph.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn from_part21_document(schema: impl Into<String>, doc: &Part21Document) -> IfcSnapshot {
    IfcSnapshot { schema: schema.into(), header: ifc_header_from_part21(&doc.header), entities: doc.instances.iter().map(ifc_entity_from_instance).collect() }
}
//#endregion 🔖️Part21Conversion

#[path = "step-emitter.rs"]
mod step_emitter;
pub use step_emitter::{Fragment as IfcStepFragment, IfcStepEmitCursor};
pub use semio_s_artifact_stdio_contract::part21::{IdentityFrontier as IfcStepIdentityFrontier, IdentityRow as IfcStepIdentityRow, PagedIdentityRows as IfcStepPagedIdentityRows};

//#region 🔖️NativeCodec



//#endregion 🔖️NativeCodec

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
