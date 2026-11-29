//! 🎞️ Replays one browser guest trace (`semio.plugin.guest-trace/v1`) against the same component bytes under wasmtime: every recorded
//! export is called in order with its recorded arguments, every import the guest makes is answered from the trace (its arguments
//! checked against the recording), and the first divergence, trap or reported guest fault ends the replay with a [`ReplayFault`] that
//! names the call. The component's own types drive the value projection, so one replayer serves every export of the actor world.
//!
//! @see ../../../🧬️schema/🎞️guest-trace/🔣️.json — the trace schema
//! @see ../../../🧬️schema/🎞️guest-trace/🟦️.ts — the browser recorder

use crate::wasm;
use crate::wasm::component::types::{ComponentFunc, ComponentItem, Type};
use crate::wasm::component::{Component, Linker, ResourceTable, Val};
use crate::wasm::wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// 🏷️ The schema id this replayer reads.
pub const GUEST_TRACE_SCHEMA: &str = "semio.plugin.guest-trace/v1";

/// 🧬️ The value types a trace can carry, read from the component's own types.
#[derive(Clone, Debug, PartialEq)]
pub enum TraceType {
    Bool, S8, U8, S16, U16, S32, U32, S64, U64, F32, F64, Char, String,
    List(Box<TraceType>),
    Record(Vec<(String, TraceType)>),
    Tuple(Vec<TraceType>),
    Variant(Vec<(String, Option<TraceType>)>),
    Enum(Vec<String>),
    Option(Box<TraceType>),
    Result(Option<Box<TraceType>>, Option<Box<TraceType>>),
    Flags(Vec<String>),
    Unsupported(&'static str),
}

impl TraceType {
    /// 🧬️ The trace type of one component value type; maps, resources, futures, streams and error contexts are unsupported.
    pub fn of(ty: &Type) -> Self {
        match ty {
            Type::Bool => Self::Bool, Type::S8 => Self::S8, Type::U8 => Self::U8, Type::S16 => Self::S16, Type::U16 => Self::U16,
            Type::S32 => Self::S32, Type::U32 => Self::U32, Type::S64 => Self::S64, Type::U64 => Self::U64,
            Type::Float32 => Self::F32, Type::Float64 => Self::F64, Type::Char => Self::Char, Type::String => Self::String,
            Type::List(list) => Self::List(Box::new(Self::of(&list.ty()))),
            Type::Record(record) => Self::Record(record.fields().map(|field| (field.name.to_owned(), Self::of(&field.ty))).collect()),
            Type::Tuple(tuple) => Self::Tuple(tuple.types().map(|ty| Self::of(&ty)).collect()),
            Type::Variant(variant) => Self::Variant(variant.cases().map(|case| (case.name.to_owned(), case.ty.as_ref().map(Self::of))).collect()),
            Type::Enum(cases) => Self::Enum(cases.names().map(str::to_owned).collect()),
            Type::Option(option) => Self::Option(Box::new(Self::of(&option.ty()))),
            Type::Result(result) => Self::Result(result.ok().map(|ty| Box::new(Self::of(&ty))), result.err().map(|ty| Box::new(Self::of(&ty)))),
            Type::Flags(flags) => Self::Flags(flags.names().map(str::to_owned).collect()),
            Type::Map(_) => Self::Unsupported("map"),
            Type::Own(_) | Type::Borrow(_) => Self::Unsupported("resource"),
            Type::Future(_) => Self::Unsupported("future"),
            Type::Stream(_) => Self::Unsupported("stream"),
            Type::ErrorContext => Self::Unsupported("error-context"),
        }
    }
}

/// 🐪️ jco's name of a WIT identifier: `deadline-us` → `deadlineUs`.
pub fn jco_name(kebab: &str) -> String {
    let mut name = String::with_capacity(kebab.len());
    for (index, word) in kebab.split('-').enumerate() {
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            if index == 0 { name.push(first) } else { name.extend(first.to_uppercase()) }
            name.extend(characters);
        }
    }
    name
}

fn integer(value: &Value) -> Result<i128, String> {
    match value {
        Value::Number(number) => number.as_i64().map(i128::from).or_else(|| number.as_u64().map(i128::from)).ok_or_else(|| format!("{number} is not an integer")),
        Value::Object(fields) => fields.get("$int").and_then(Value::as_str).ok_or("an integer is a number or {$int}")?.parse::<i128>().map_err(|error| error.to_string()),
        other => Err(format!("{other} is not an integer")),
    }
}

fn ranged<T: TryFrom<i128>>(value: &Value) -> Result<T, String> {
    let wide = integer(value)?;
    T::try_from(wide).map_err(|_| format!("{wide} is out of range"))
}

fn float(value: &Value) -> Result<f64, String> {
    match value {
        Value::Number(number) => number.as_f64().ok_or_else(|| format!("{number} is not a float")),
        Value::Object(fields) => match fields.get("$float").and_then(Value::as_str) {
            Some("NaN") => Ok(f64::NAN),
            Some("Infinity") => Ok(f64::INFINITY),
            Some("-Infinity") => Ok(f64::NEG_INFINITY),
            _ => Err("a float is a number or {$float}".into()),
        },
        other => Err(format!("{other} is not a float")),
    }
}

fn float_json(value: f64) -> Value {
    if value.is_nan() { serde_json::json!({ "$float": "NaN" }) } else if value.is_infinite() { serde_json::json!({ "$float": if value > 0.0 { "Infinity" } else { "-Infinity" } }) } else { serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number) }
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_decode(text: &str) -> Result<Vec<u8>, String> {
    let digits = text.trim_end_matches('=').bytes().map(|byte| BASE64.iter().position(|&digit| digit == byte).map(|index| index as u32).ok_or("not base64")).collect::<Result<Vec<_>, _>>()?;
    let mut bytes = Vec::with_capacity(digits.len() * 3 / 4);
    for chunk in digits.chunks(4) {
        let word = chunk.iter().enumerate().fold(0u32, |word, (index, digit)| word | digit << (18 - 6 * index));
        bytes.extend(word.to_be_bytes()[1..].iter().take(chunk.len().saturating_sub(1)));
    }
    Ok(bytes)
}

fn base64_encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().enumerate().fold(0u32, |word, (index, &byte)| word | u32::from(byte) << (16 - 8 * index));
        for index in 0..4 { text.push(if index <= chunk.len() { BASE64[(word >> (18 - 6 * index) & 63) as usize] as char } else { '=' }) }
    }
    text
}

fn tagged<'a>(value: &'a Value) -> Result<(&'a str, Option<&'a Value>), String> {
    let fields = value.as_object().ok_or_else(|| format!("{value} is not a {{tag, val}}"))?;
    Ok((fields.get("tag").and_then(Value::as_str).ok_or_else(|| format!("{value} has no tag"))?, fields.get("val")))
}

fn payload(ty: Option<&TraceType>, value: Option<&Value>) -> Result<Option<Box<Val>>, String> {
    match (ty, value) {
        (Some(ty), Some(value)) => Ok(Some(Box::new(json_to_val(ty, value)?))),
        (Some(_), None) => Err("a case with a payload needs its val".into()),
        (None, _) => Ok(None),
    }
}

/// 🔁️ Reads one projected jco value as the component value of `ty`.
pub fn json_to_val(ty: &TraceType, value: &Value) -> Result<Val, String> {
    Ok(match ty {
        TraceType::Bool => Val::Bool(value.as_bool().ok_or_else(|| format!("{value} is not a bool"))?),
        TraceType::S8 => Val::S8(ranged(value)?), TraceType::U8 => Val::U8(ranged(value)?),
        TraceType::S16 => Val::S16(ranged(value)?), TraceType::U16 => Val::U16(ranged(value)?),
        TraceType::S32 => Val::S32(ranged(value)?), TraceType::U32 => Val::U32(ranged(value)?),
        TraceType::S64 => Val::S64(ranged(value)?), TraceType::U64 => Val::U64(ranged(value)?),
        TraceType::F32 => Val::Float32(float(value)? as f32), TraceType::F64 => Val::Float64(float(value)?),
        TraceType::Char => { let text = value.as_str().ok_or_else(|| format!("{value} is not a char"))?; let mut characters = text.chars(); match (characters.next(), characters.next()) { (Some(character), None) => Val::Char(character), _ => return Err(format!("{text:?} is not one char")) } }
        TraceType::String => Val::String(value.as_str().ok_or_else(|| format!("{value} is not a string"))?.to_owned()),
        TraceType::List(element) => match (element.as_ref(), value.get("$bytes").and_then(Value::as_str)) {
            (TraceType::U8, Some(text)) => Val::List(base64_decode(text)?.into_iter().map(Val::U8).collect()),
            _ => Val::List(value.as_array().ok_or_else(|| format!("{value} is not a list"))?.iter().map(|item| json_to_val(element, item)).collect::<Result<_, _>>()?),
        },
        TraceType::Record(fields) => { let object = value.as_object().ok_or_else(|| format!("{value} is not a record"))?; Val::Record(fields.iter().map(|(name, ty)| object.get(&jco_name(name)).ok_or_else(|| format!("record field {name} is missing")).and_then(|field| json_to_val(ty, field)).map(|field| (name.clone(), field))).collect::<Result<_, _>>()?) }
        TraceType::Tuple(types) => { let items = value.as_array().filter(|items| items.len() == types.len()).ok_or_else(|| format!("{value} is not a {}-tuple", types.len()))?; Val::Tuple(types.iter().zip(items).map(|(ty, item)| json_to_val(ty, item)).collect::<Result<_, _>>()?) }
        TraceType::Variant(cases) => { let (tag, val) = tagged(value)?; let (name, ty) = cases.iter().find(|(name, _)| name == tag).ok_or_else(|| format!("{tag} is no case of this variant"))?; Val::Variant(name.clone(), payload(ty.as_ref(), val)?) }
        TraceType::Enum(cases) => { let name = value.as_str().ok_or_else(|| format!("{value} is not an enum case"))?; if !cases.iter().any(|case| case == name) { return Err(format!("{name} is no case of this enum")) } Val::Enum(name.to_owned()) }
        TraceType::Option(inner) => match (inner.as_ref(), value) {
            (TraceType::Option(_), _) => { let (tag, val) = tagged(value)?; match tag { "some" => Val::Option(payload(Some(inner), val)?), "none" => Val::Option(None), other => return Err(format!("{other} is no option case")) } }
            (_, Value::Object(fields)) if fields.get("$none") == Some(&Value::Bool(true)) => Val::Option(None),
            _ => Val::Option(Some(Box::new(json_to_val(inner, value)?))),
        },
        TraceType::Result(ok, err) => { let (tag, val) = tagged(value)?; match tag { "ok" => Val::Result(Ok(payload(ok.as_deref(), val)?)), "err" => Val::Result(Err(payload(err.as_deref(), val)?)), other => return Err(format!("{other} is no result case")) } }
        TraceType::Flags(names) => { let object = value.as_object().ok_or_else(|| format!("{value} is not flags"))?; Val::Flags(names.iter().filter(|name| object.get(&jco_name(name)).and_then(Value::as_bool).unwrap_or(false)).cloned().collect()) }
        TraceType::Unsupported(kind) => return Err(format!("a {kind} cannot ride a guest trace")),
    })
}

fn case_json(name: &str, value: Option<Value>) -> Value {
    let mut fields = Map::new();
    fields.insert("tag".into(), Value::from(name));
    if let Some(value) = value { fields.insert("val".into(), value); }
    Value::Object(fields)
}

/// 🔣️ Projects one component value of `ty` the way the browser recorder projects its jco value.
pub fn val_to_json(ty: &TraceType, value: &Val) -> Result<Value, String> {
    let boxed = |ty: Option<&TraceType>, value: &Option<Box<Val>>| -> Result<Option<Value>, String> { match (ty, value) { (Some(ty), Some(value)) => val_to_json(ty, value).map(Some), _ => Ok(None) } };
    Ok(match (ty, value) {
        (TraceType::Bool, Val::Bool(value)) => Value::from(*value),
        (TraceType::S8, Val::S8(value)) => Value::from(*value), (TraceType::U8, Val::U8(value)) => Value::from(*value),
        (TraceType::S16, Val::S16(value)) => Value::from(*value), (TraceType::U16, Val::U16(value)) => Value::from(*value),
        (TraceType::S32, Val::S32(value)) => Value::from(*value), (TraceType::U32, Val::U32(value)) => Value::from(*value),
        (TraceType::S64, Val::S64(value)) => serde_json::json!({ "$int": value.to_string() }),
        (TraceType::U64, Val::U64(value)) => serde_json::json!({ "$int": value.to_string() }),
        (TraceType::F32, Val::Float32(value)) => float_json(f64::from(*value)), (TraceType::F64, Val::Float64(value)) => float_json(*value),
        (TraceType::Char, Val::Char(value)) => Value::from(value.to_string()),
        (TraceType::String, Val::String(value)) => Value::from(value.as_str()),
        (TraceType::List(element), Val::List(items)) if **element == TraceType::U8 => serde_json::json!({ "$bytes": base64_encode(&items.iter().map(|item| if let Val::U8(byte) = item { Ok(*byte) } else { Err("a list<u8> holds bytes") }).collect::<Result<Vec<_>, _>>()?) }),
        (TraceType::List(element), Val::List(items)) => Value::Array(items.iter().map(|item| val_to_json(element, item)).collect::<Result<_, _>>()?),
        (TraceType::Record(fields), Val::Record(values)) => Value::Object(fields.iter().zip(values).map(|((name, ty), (_, value))| val_to_json(ty, value).map(|value| (jco_name(name), value))).collect::<Result<_, _>>()?),
        (TraceType::Tuple(types), Val::Tuple(values)) => Value::Array(types.iter().zip(values).map(|(ty, value)| val_to_json(ty, value)).collect::<Result<_, _>>()?),
        (TraceType::Variant(cases), Val::Variant(name, value)) => { let ty = cases.iter().find(|(case, _)| case == name).ok_or_else(|| format!("{name} is no case"))?.1.as_ref(); case_json(name, boxed(ty, value)?) }
        (TraceType::Enum(_), Val::Enum(name)) => Value::from(name.as_str()),
        (TraceType::Option(inner), Val::Option(value)) => match (inner.as_ref(), value) {
            (TraceType::Option(_), Some(value)) => case_json("some", Some(val_to_json(inner, value)?)),
            (TraceType::Option(_), None) => case_json("none", None),
            (_, Some(value)) => val_to_json(inner, value)?,
            (_, None) => serde_json::json!({ "$none": true }),
        },
        (TraceType::Result(ok, _), Val::Result(Ok(value))) => case_json("ok", boxed(ok.as_deref(), value)?),
        (TraceType::Result(_, err), Val::Result(Err(value))) => case_json("err", boxed(err.as_deref(), value)?),
        (TraceType::Flags(names), Val::Flags(set)) => Value::Object(names.iter().map(|name| (jco_name(name), Value::from(set.contains(name)))).collect()),
        (ty, value) => return Err(format!("{value:?} is not a value of {ty:?}")),
    })
}

/// 🧯️ What ended a replay early.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayFaultKind {
    /// 🩹️ The guest reported its own typed fault (`pure.report-fault`, a panic).
    GuestFault,
    /// 💥️ The guest trapped without a typed fault.
    Trap,
    /// 🔀️ The guest asked for an import the recording does not hold, with other arguments, or returned another outcome.
    Divergence,
    /// 🚫️ The recording is truncated, names other component bytes, or carries a value the replayer cannot project.
    Refused,
}

/// 🧯️ The first fault of a replay: the export call it happened in (its `seq` in the trace), what it was, and whether the browser saw
/// the same call end in a trap (a reproduction).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayFault {
    pub call: u64,
    pub export: String,
    pub kind: ReplayFaultKind,
    pub detail: String,
    pub reproduces_recording: bool,
}

impl std::fmt::Display for ReplayFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "guest-trace.{:?} at call {} ({}){}: {}", self.kind, self.call, self.export, if self.reproduces_recording { ", reproducing the recording" } else { "" }, self.detail)
    }
}

/// 📋️ What a replay did: how many export calls ran, and the fault that ended it, if any. A recording that ended inside a still-pending
/// export call (a browser stall) leaves `unsettled` naming that call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayReport {
    pub replayed: usize,
    pub fault: Option<ReplayFault>,
    pub unsettled: Option<u64>,
}

/// 💥️ The trap an import answer raises inside the guest when the replay must stop.
#[derive(Debug)]
struct ReplayTrap(String);

impl std::fmt::Display for ReplayTrap {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ReplayTrap {}

struct RecordedImport {
    seq: u64,
    function: String,
    args: Vec<Value>,
    outcome: Value,
}

#[derive(Default)]
struct Answers {
    imports: Vec<RecordedImport>,
    next: HashMap<String, usize>,
    fault: Option<(ReplayFaultKind, String)>,
}

impl Answers {
    fn answer(&mut self, name: &str, ty: &ComponentFunc, params: &[Val], results: &mut [Val]) -> wasm::Result<()> {
        match self.lookup(name, ty, params, results) {
            Ok(()) => Ok(()),
            Err((kind, detail)) => { let error = wasm::Error::new(ReplayTrap(detail.clone())); self.fault.get_or_insert((kind, detail)); Err(error) }
        }
    }

    fn lookup(&mut self, name: &str, ty: &ComponentFunc, params: &[Val], results: &mut [Val]) -> Result<(), (ReplayFaultKind, String)> {
        let function = jco_name(name);
        let start = self.next.get(&function).copied().unwrap_or(0);
        let index = (start..self.imports.len()).find(|&index| self.imports[index].function == function).ok_or_else(|| (ReplayFaultKind::Divergence, format!("the guest called import {function}, which the recording does not hold")))?;
        self.next.insert(function.clone(), index + 1);
        let recorded = &self.imports[index];
        let refused = |detail: String| (ReplayFaultKind::Refused, detail);
        let actual = ty.params().zip(params).map(|((_, ty), value)| val_to_json(&TraceType::of(&ty), value)).collect::<Result<Vec<_>, _>>().map_err(refused)?;
        if function == "reportFault" {
            let bytes = params.first().and_then(|value| if let Val::List(items) = value { items.iter().map(|item| if let Val::U8(byte) = item { Some(*byte) } else { None }).collect::<Option<Vec<u8>>>() } else { None }).unwrap_or_default();
            return Err((ReplayFaultKind::GuestFault, String::from_utf8_lossy(&bytes).into_owned()));
        }
        if actual != recorded.args { return Err((ReplayFaultKind::Divergence, format!("import {function} (recorded call {}) got {} but the browser passed {}", recorded.seq, Value::Array(actual), Value::Array(recorded.args.clone())))) }
        let result = ty.results().next().map(|ty| TraceType::of(&ty));
        let outcome = recorded.outcome.as_object().ok_or_else(|| refused(format!("import call {} has no outcome", recorded.seq)))?;
        let answered = match (outcome.iter().next(), result) {
            (Some((key, _)), _) if key == "pending" => return Err((ReplayFaultKind::Divergence, format!("the browser never answered import {function} (recorded call {})", recorded.seq))),
            (Some((key, value)), _) if key == "trap" => return Err((ReplayFaultKind::Trap, format!("import {function} trapped in the browser: {}", value.as_str().unwrap_or_default()))),
            (Some((key, value)), Some(TraceType::Result(ok, err))) => match key.as_str() { "ok" => Val::Result(Ok(payload(ok.as_deref(), Some(value)).map_err(refused)?)), _ => Val::Result(Err(payload(err.as_deref(), Some(value)).map_err(refused)?)) },
            (Some((_, value)), Some(ty)) => json_to_val(&ty, value).map_err(refused)?,
            (Some(_), None) => return Ok(()),
            (None, _) => return Err(refused(format!("import call {} has no outcome", recorded.seq))),
        };
        if let Some(slot) = results.first_mut() { *slot = answered }
        Ok(())
    }
}

struct ReplayState {
    wasi: WasiCtx,
    table: ResourceTable,
}

impl WasiView for ReplayState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx: &mut self.wasi, table: &mut self.table }
    }
}

fn export_outcome(func: &ComponentFunc, results: &[Val]) -> Result<Value, String> {
    let Some(ty) = func.results().next().map(|ty| TraceType::of(&ty)) else { return Ok(serde_json::json!({ "ok": { "$none": true } })) };
    let value = results.first().ok_or("the export returned no value")?;
    Ok(match (&ty, value) {
        (TraceType::Result(ok, _), Val::Result(Ok(value))) => serde_json::json!({ "ok": value.as_deref().zip(ok.as_deref()).map_or(Ok(serde_json::json!({ "$none": true })), |(value, ty)| val_to_json(ty, value))? }),
        (TraceType::Result(_, err), Val::Result(Err(value))) => serde_json::json!({ "err": value.as_deref().zip(err.as_deref()).map_or(Ok(serde_json::json!({ "$none": true })), |(value, ty)| val_to_json(ty, value))? }),
        _ => serde_json::json!({ "ok": val_to_json(&ty, value)? }),
    })
}

fn define_imports(engine: &wasm::Engine, component: &Component, linker: &mut Linker<ReplayState>, answers: &Arc<Mutex<Answers>>) -> wasm::Result<()> {
    for (name, item) in component.component_type().imports(engine) {
        if name.starts_with("wasi:") { continue }
        let ComponentItem::ComponentInstance(instance) = item.ty else { continue };
        let mut scope = linker.instance(name)?;
        for (function, item) in instance.exports(engine) {
            let ComponentItem::ComponentFunc(ty) = item.ty else { continue };
            let answers = Arc::clone(answers);
            let function = function.to_owned();
            if ty.async_() {
                scope.func_new_concurrent(&function.clone(), move |_, ty, params, results| { let answered = answers.lock().unwrap().answer(&function, &ty, params, results); Box::pin(std::future::ready(answered)) })?;
            } else {
                scope.func_new(&function.clone(), move |_, ty, params, results| answers.lock().unwrap().answer(&function, &ty, params, results))?;
            }
        }
    }
    Ok(())
}

fn interface_of(export: &str) -> String {
    jco_name(export.rsplit_once('/').map_or(export, |(_, name)| name).split('@').next().unwrap_or_default())
}

/// 🎞️ Replays `trace` against `component_bytes`. Refuses a truncated trace, a trace of another schema, and bytes whose sha256 is not
/// the trace's `wasmSha256` (when it names one).
pub async fn replay_guest_trace(component_bytes: &[u8], trace: &Value) -> Result<ReplayReport, ReplayFault> {
    let refusal = |detail: String| ReplayFault { call: 0, export: "none".into(), kind: ReplayFaultKind::Refused, detail, reproduces_recording: false };
    if trace["schema"] != GUEST_TRACE_SCHEMA { return Err(refusal(format!("{} is not a {GUEST_TRACE_SCHEMA}", trace["schema"]))) }
    if trace["truncated"] != Value::Bool(false) { return Err(refusal("a truncated trace cannot be replayed".into())) }
    if let Some(expected) = trace["wasmSha256"].as_str() { let actual = semio_framework_hash::sha256_hex(component_bytes); if actual != expected { return Err(refusal(format!("the component bytes hash to {actual}, the trace was recorded on {expected}"))) } }
    let calls = trace["calls"].as_array().ok_or_else(|| refusal("the trace has no calls".into()))?;
    let answers = Arc::new(Mutex::new(Answers { imports: calls.iter().filter(|call| call["side"] == "import").map(|call| RecordedImport { seq: call["seq"].as_u64().unwrap_or_default(), function: call["function"].as_str().unwrap_or_default().to_owned(), args: call["args"].as_array().cloned().unwrap_or_default(), outcome: call["outcome"].clone() }).collect(), ..Answers::default() }));
    let mut config = wasm::Config::new();
    config.wasm_component_model(true);
    config.wasm_component_model_async(true);
    let engine = wasm::Engine::new(&config).map_err(|error| refusal(error.to_string()))?;
    let component = Component::new(&engine, component_bytes).map_err(|error| refusal(error.to_string()))?;
    let mut linker = Linker::<ReplayState>::new(&engine);
    wasm::wasi::p2::add_to_linker_async(&mut linker).map_err(|error| refusal(error.to_string()))?;
    define_imports(&engine, &component, &mut linker, &answers).map_err(|error| refusal(error.to_string()))?;
    let mut store = wasm::Store::new(&engine, ReplayState { wasi: WasiCtxBuilder::new().inherit_stderr().build(), table: ResourceTable::new() });
    let instance = linker.instantiate_async(&mut store, &component).await.map_err(|error| refusal(error.to_string()))?;
    let interfaces: HashMap<String, String> = component.component_type().exports(&engine).map(|(name, _)| (interface_of(name), name.to_owned())).collect();
    let mut replayed = 0;
    for call in calls.iter().filter(|call| call["side"] == "export") {
        let seq = call["seq"].as_u64().unwrap_or_default();
        let (iface, function) = (call["interface"].as_str().unwrap_or_default(), call["function"].as_str().unwrap_or_default());
        let export = format!("{iface}.{function}");
        let fault = |kind: ReplayFaultKind, detail: String, reproduces_recording: bool| ReplayFault { call: seq, export: export.clone(), kind, detail, reproduces_recording };
        let scope = interfaces.get(iface).and_then(|name| instance.get_export_index(&mut store, None, name)).ok_or_else(|| fault(ReplayFaultKind::Refused, format!("the component exports no interface {iface}"), false))?;
        let func_index = component.component_type().exports(&engine).find(|(name, _)| interfaces.get(iface).map(String::as_str) == Some(*name)).and_then(|(_, item)| if let ComponentItem::ComponentInstance(instance) = item.ty { instance.exports(&engine).map(|(name, _)| name.to_owned()).find(|name| jco_name(name) == function) } else { None }).and_then(|name| instance.get_export_index(&mut store, Some(&scope), &name)).ok_or_else(|| fault(ReplayFaultKind::Refused, format!("interface {iface} exports no {function}"), false))?;
        let func = instance.get_func(&mut store, func_index).ok_or_else(|| fault(ReplayFaultKind::Refused, format!("{export} is not a function"), false))?;
        let ty = func.ty(&store);
        let args = call["args"].as_array().cloned().unwrap_or_default();
        let params = ty.params().zip(&args).map(|((_, ty), value)| json_to_val(&TraceType::of(&ty), value)).collect::<Result<Vec<_>, _>>().map_err(|detail| fault(ReplayFaultKind::Refused, detail, false))?;
        let mut results = vec![Val::Bool(false); ty.results().len()];
        let outcome = call["outcome"].as_object().and_then(|outcome| outcome.keys().next().cloned()).unwrap_or_default();
        let ran = func.call_async(&mut store, &params, &mut results).await;
        replayed += 1;
        match ran {
            Err(error) => {
                let (kind, detail) = answers.lock().unwrap().fault.take().unwrap_or((ReplayFaultKind::Trap, format!("{error:?}")));
                return Ok(ReplayReport { replayed, fault: Some(fault(kind, detail, outcome == "trap")), unsettled: (outcome == "pending").then_some(seq) });
            }
            Ok(()) => {
                if let Some((kind, detail)) = answers.lock().unwrap().fault.take() { return Ok(ReplayReport { replayed, fault: Some(fault(kind, detail, false)), unsettled: None }) }
                if outcome == "pending" { return Ok(ReplayReport { replayed, fault: None, unsettled: Some(seq) }) }
                let actual = export_outcome(&ty, &results).map_err(|detail| fault(ReplayFaultKind::Refused, detail, false))?;
                if actual != call["outcome"] { return Ok(ReplayReport { replayed, fault: Some(fault(ReplayFaultKind::Divergence, format!("the replay ended {actual} but the browser saw {}", call["outcome"]), false)), unsettled: None }) }
            }
        }
    }
    Ok(ReplayReport { replayed, fault: None, unsettled: None })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
