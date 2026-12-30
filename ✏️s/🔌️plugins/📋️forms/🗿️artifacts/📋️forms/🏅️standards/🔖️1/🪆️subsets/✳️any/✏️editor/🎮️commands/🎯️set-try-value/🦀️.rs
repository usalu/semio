//! 🎯️ Bounded Try-value work addressed to one exact Forms Try window lease.

use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::answering::{self, Change, Edit};
use crate::editor::forms::modes::blueprint::windows::try_wizard::transient::{try_value_content_id, FormsTryBoundNotice, FormsTryValues, FormsTryWindowLease, FormsTryWindowTransient, MAX_TRY_VALUE_ENTRIES};
use crate::{op::FormMutation, FormsSnapshot};
use semio_framework_pack_json::{Object, Value};
use semio_framework_value::SharedUtf8;
use semio_framework::kernel::{Effect, UiDirtyScope};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, RequestId};
use semio_framework_value_derive::{FromValue, ToValue};
#[cfg(any(test, feature = "serde-oracle"))]
use serde::de::Deserializer;
#[cfg(any(test, feature = "serde-oracle"))]
use serde::ser::Serializer;
#[cfg(any(test, feature = "serde-oracle"))]
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub const SET_TRY_VALUE_STEP_ACTION_ID: &str = "setTryValueStep";
pub const MAX_TRY_VALUE_BYTES_PER_STEP: usize = 4_096;
const MAX_COMMAND_INPUT_BYTES: usize = 131_072;
const MAX_COMMAND_INPUT_CHUNKS: u64 = 16_384;
const MAX_LIVE_TRY_VALUE_SESSIONS: usize = 64;
static NEXT_TRY_VALUE_REQUEST: AtomicU64 = AtomicU64::new(20_000);

#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct ChunkAddressableJson(SharedUtf8);

impl ChunkAddressableJson {
    pub fn owner(&self) -> Arc<str> { Arc::from(self.0.as_str()) }
}

impl std::ops::Deref for ChunkAddressableJson {
    type Target = str;
    fn deref(&self) -> &Self::Target { self.0.as_str() }
}

impl From<String> for ChunkAddressableJson {
    fn from(value: String) -> Self { Self(value.into()) }
}

impl From<&str> for ChunkAddressableJson {
    fn from(value: &str) -> Self { Self(value.into()) }
}

#[cfg(any(test, feature = "serde-oracle"))]
impl Serialize for ChunkAddressableJson {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { serializer.serialize_str(self) }
}

#[cfg(any(test, feature = "serde-oracle"))]
impl<'de> Deserialize<'de> for ChunkAddressableJson {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = ChunkAddressableJson;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str("a JSON chunk of at most 4,096 UTF-8 bytes") }
            fn visit_borrowed_str<E: serde::de::Error>(self, value: &'de str) -> Result<Self::Value, E> { self.visit_str(value) }
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                if value.len() > MAX_TRY_VALUE_BYTES_PER_STEP { return Err(E::custom("Forms command JSON chunks are limited to 4,096 UTF-8 bytes")); }
                Ok(value.into())
            }
            fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Self::Value, E> {
                if value.len() > MAX_TRY_VALUE_BYTES_PER_STEP { return Err(E::custom("Forms command JSON chunks are limited to 4,096 UTF-8 bytes")); }
                Ok(value.into())
            }
        }
        deserializer.deserialize_str(Visitor)
    }
}

impl semio_framework_value::ToValue for ChunkAddressableJson {
    fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::DslValue::String(self.to_string()) }
}

impl semio_framework_value::FromValue for ChunkAddressableJson {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        let semio_framework_value::DslValue::String(value) = value else { return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected a JSON chunk string")) };
        if value.len() > MAX_TRY_VALUE_BYTES_PER_STEP { return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit, "Forms command JSON chunks are limited to 4,096 UTF-8 bytes")); }
        Ok(value.into())
    }
}

impl semio_framework_dsl_record::BorrowedDslField for ChunkAddressableJson {
 const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Text;
}

impl semio_framework_dsl_record::DslField for ChunkAddressableJson {
    fn shape() -> semio_framework_dsl_record::Shape { semio_framework_dsl_record::Shape::Text }
    fn to_value(&self) -> semio_framework_dsl_record::FieldValue { semio_framework_dsl_record::FieldValue::Text(self.to_string()) }
    fn from_value(value: &semio_framework_dsl_record::FieldValue) -> Result<Self, String> {
        let semio_framework_dsl_record::FieldValue::Text(value) = value else { return Err(format!("expected Text, found {value:?}")) };
        if value.len() > MAX_TRY_VALUE_BYTES_PER_STEP { return Err("Forms command JSON chunks are limited to 4,096 UTF-8 bytes".into()); }
        Ok(value.as_str().into())
    }
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "try-value")]
pub struct SetTryValue {
    pub key: String,
    pub facet: Option<String>,
    pub value_json: Option<ChunkAddressableJson>,
    pub value_json_chunks: Option<Vec<String>>,
    pub input_id: Option<String>,
    pub input_index: Option<u64>,
    pub input_count: Option<u64>,
    pub option_value: Option<String>,
    pub vector_index: Option<u64>,
    pub param_key: Option<String>,
    pub initial_value_json_chunks: Option<Vec<String>>,
    pub operation: Option<String>,
    pub payload: Option<String>,
    pub name: Option<String>,
    pub media_type: Option<String>,
    pub size: Option<u64>,
    pub text: Option<String>,
    pub window_id: String,
    pub window_kind_id: String,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "try-value-step")]
pub struct SetTryValueStep {
    pub app_id: String,
    pub document_id: String,
    pub operation_id: String,
    pub generation: u64,
    pub cursor: u64,
    pub target_index: u64,
    pub window_id: String,
    pub window_kind_id: String,
    pub window_generation: u64,
    pub document_generation: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct FormsInputKey {
    app_id: String,
    document_id: String,
    operation_id: u64,
    generation: u64,
    semantic_id: String,
    input_id: String,
    window_id: String,
    window_kind_id: String,
    window_generation: u64,
    document_generation: u64,
}

#[derive(Default)]
struct FormsInputBuffer {
    chunks: BTreeMap<u64, Arc<str>>,
    chunk_count: u64,
    retained_bytes: usize,
}

#[derive(Default)]
pub struct FormsInputRegistry {
    buffers: BTreeMap<FormsInputKey, FormsInputBuffer>,
}

static INPUT_REGISTRY: OnceLock<Mutex<FormsInputRegistry>> = OnceLock::new();

pub fn input_registry() -> &'static Mutex<FormsInputRegistry> { INPUT_REGISTRY.get_or_init(|| Mutex::new(FormsInputRegistry::default())) }

#[derive(Clone)]
pub struct StagedCommandInput {
    pub operation: semio_plugin::AppOperationContext,
    pub source: Arc<str>,
}

pub fn stage_command_input(
    operation: &semio_plugin::AppOperationContext,
    lease: &FormsTryWindowLease,
    semantic_id: &str,
    input_id: &str,
    index: u64,
    chunk_count: u64,
    chunk: Arc<str>,
) -> Result<Option<StagedCommandInput>, Fault> {
    if chunk_count == 0 || chunk_count > MAX_COMMAND_INPUT_CHUNKS || index >= chunk_count || chunk.len() > MAX_TRY_VALUE_BYTES_PER_STEP {
        return Err(fault("forms.try-value.input-invalid", "the bounded Forms input identity or chunk extent is invalid"));
    }
    let key = FormsInputKey {
        app_id: operation.app_instance_id.to_string(),
        document_id: operation.parent_document_id.clone(),
        operation_id: operation.operation_id,
        generation: operation.generation,
        semantic_id: semantic_id.into(),
        input_id: input_id.into(),
        window_id: lease.window_id.clone(),
        window_kind_id: lease.window_kind_id.clone(),
        window_generation: lease.window_generation,
        document_generation: lease.document_generation,
    };
    let mut registry = locked(input_registry())?;
    if !registry.buffers.contains_key(&key) && registry.buffers.len() >= MAX_LIVE_TRY_VALUE_SESSIONS {
        return Err(fault("forms.try-value.input-busy", "the bounded Forms input pool is full"));
    }
    let buffer = registry.buffers.entry(key.clone()).or_insert_with(|| FormsInputBuffer { chunk_count, ..Default::default() });
    if buffer.chunk_count != chunk_count || buffer.chunks.contains_key(&index) {
        registry.buffers.remove(&key);
        return Err(fault("forms.try-value.input-stale", "the Forms input sequence is stale"));
    }
    buffer.retained_bytes = buffer.retained_bytes.saturating_add(chunk.len());
    if buffer.retained_bytes > MAX_COMMAND_INPUT_BYTES {
        registry.buffers.remove(&key);
        return Err(fault("forms.try-value.input-too-large", "the bounded Forms input exceeds 16,384 UTF-8 bytes"));
    }
    buffer.chunks.insert(index, chunk);
    if buffer.chunks.len() as u64 != chunk_count { return Ok(None); }
    let Some(buffer) = registry.buffers.remove(&key) else { return Err(fault("forms.try-value.input-stale", "the Forms input sequence is stale")) };
    let mut source = String::with_capacity(buffer.retained_bytes);
    for index in 0..chunk_count {
        let Some(chunk) = buffer.chunks.get(&index) else { return Err(fault("forms.try-value.input-order", "the Forms input sequence has a missing chunk")) };
        source.push_str(chunk);
    }
    Ok(Some(StagedCommandInput { operation: operation.clone(), source: Arc::from(source) }))
}

fn cancel_inputs(operation: &semio_plugin::AppOperationContext, lease: &FormsTryWindowLease) -> Result<(), Fault> {
    locked(input_registry())?.buffers.retain(|key, _| {
        key.app_id != operation.app_instance_id.to_string()
            || key.document_id != operation.parent_document_id
            || key.window_id != lease.window_id
            || key.window_kind_id != lease.window_kind_id
            || key.window_generation != lease.window_generation
            || key.document_generation != lease.document_generation
    });
    Ok(())
}

fn locked<T>(mutex: &Mutex<T>) -> Result<std::sync::MutexGuard<'_, T>, Fault> {
    mutex.lock().map_err(|_| fault("forms.try-value.unavailable", "the Forms answer staging is unavailable after a failed operation"))
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct FormsWindowKey {
    app_id: String,
    document_id: String,
    window_id: String,
    window_kind_id: String,
    window_generation: u64,
    document_generation: u64,
}

enum TryValueWork {
    Single { payload: SetTryValue, source: Arc<str> },
    Bulk { source: Arc<str> },
}

impl TryValueWork {
    fn question(&self) -> Option<&str> {
        match self {
            Self::Single { payload, .. } if payload.facet.is_none() => Some(&payload.key),
            Self::Single { .. } => None,
            Self::Bulk { .. } => None,
        }
    }

    /// 🔁️ The question whose whole answer this is; only such a newer value may replace queued edits of the same question.
    fn replaces(&self) -> Option<&str> {
        match self {
            Self::Single { payload, .. } if payload.facet.is_none() && payload.option_value.is_none() && payload.operation.is_none() && payload.vector_index.is_none() && payload.param_key.is_none() => Some(&payload.key),
            _ => None,
        }
    }
}

/// 📌️ Answers computed for the window but not yet visible in the transient they were computed from.
struct TryHead {
    baseline_root_token: usize,
    baseline_revision: u64,
    baseline_view_root: usize,
    baseline_view_revision: u64,
    baseline_notice: Option<FormsTryBoundNotice>,
    values: FormsTryWindowTransient,
}

impl TryHead {
    fn working(head: Option<&Self>, transient: &FormsTryWindowTransient) -> Option<FormsTryWindowTransient> {
        head.filter(|head| head.baseline_root_token == transient.try_values.root_token() && head.baseline_revision == transient.try_values.revision() && head.baseline_view_root == transient.view_values.root_token() && head.baseline_view_revision == transient.view_values.revision() && head.baseline_notice == transient.notice).map(|head| head.values.clone())
    }
}

/// 📥️ The edits of one Try window in the order they were made.
#[derive(Default)]
struct TryQueue {
    pending: Vec<TryValueWork>,
    head: Option<TryHead>,
}

impl TryQueue {
    fn take(&mut self, transient: &FormsTryWindowTransient) -> (Vec<TryValueWork>, Option<FormsTryWindowTransient>) {
        let work = std::mem::take(&mut self.pending);
        let head = TryHead::working(self.head.as_ref(), transient);
        if work.is_empty() && head.is_none() { self.head = None; }
        (work, head)
    }
}

static QUEUES: OnceLock<Mutex<BTreeMap<FormsWindowKey, TryQueue>>> = OnceLock::new();

fn queues() -> &'static Mutex<BTreeMap<FormsWindowKey, TryQueue>> { QUEUES.get_or_init(|| Mutex::new(BTreeMap::new())) }

pub fn cancel_pending_generations(operation: &semio_plugin::AppOperationContext, lease: &FormsTryWindowLease) -> Result<(), Fault> {
    cancel_inputs(operation, lease)?;
    locked(queues())?.remove(&window_key(operation, lease));
    Ok(())
}

fn window_key(operation: &semio_plugin::AppOperationContext, lease: &FormsTryWindowLease) -> FormsWindowKey {
    FormsWindowKey {
        app_id: operation.app_instance_id.to_string(),
        document_id: operation.parent_document_id.clone(),
        window_id: lease.window_id.clone(),
        window_kind_id: lease.window_kind_id.clone(),
        window_generation: lease.window_generation,
        document_generation: lease.document_generation,
    }
}

fn continuation(operation: &semio_plugin::AppOperationContext, lease: &FormsTryWindowLease, bulk: bool) -> SetTryValueStep {
    SetTryValueStep {
        app_id: operation.app_instance_id.to_string(),
        document_id: operation.parent_document_id.clone(),
        operation_id: operation.operation_id.to_string(),
        generation: operation.generation,
        cursor: 0,
        target_index: if bulk { u64::MAX } else { 0 },
        window_id: lease.window_id.clone(),
        window_kind_id: lease.window_kind_id.clone(),
        window_generation: lease.window_generation,
        document_generation: lease.document_generation,
    }
}

fn queue(payload: &SetTryValueStep) -> Effect {
    Effect::DispatchAction { req: RequestId(NEXT_TRY_VALUE_REQUEST.fetch_add(1, Ordering::Relaxed)), action: SET_TRY_VALUE_STEP_ACTION_ID.into(), args: Some(semio_framework_value::ToValue::to_value(payload)), delay_ms: 0 }
}

pub struct TryWindowCommandOutput {
    pub emit: Emit<FormMutation, FormsConfigMutation>,
    pub transient: Option<FormsTryWindowTransient>,
}

impl TryWindowCommandOutput {
    fn emit(emit: Emit<FormMutation, FormsConfigMutation>) -> Self { Self { emit, transient: None } }
    fn transient(transient: FormsTryWindowTransient) -> Self {
        Self { emit: Emit { ui_scope: UiDirtyScope::Full, ..Default::default() }, transient: Some(transient) }
    }
}

fn validate_target(window_id: &str, window_kind_id: &str, lease: &FormsTryWindowLease) -> Result<(), Fault> {
    if !lease.matches(window_id, window_kind_id, lease.window_generation, lease.document_generation) {
        return Err(fault("forms.try-value.window-stale", "the Forms Try command does not address the captured window lease"));
    }
    Ok(())
}

fn start(
    operation: &semio_plugin::AppOperationContext,
    lease: &FormsTryWindowLease,
    work: TryValueWork,
) -> Result<TryWindowCommandOutput, Fault> {
    let key = window_key(operation, lease);
    let next = continuation(operation, lease, matches!(work, TryValueWork::Bulk { .. }));
    let mut live = locked(queues())?;
    if !live.contains_key(&key) && live.len() >= MAX_LIVE_TRY_VALUE_SESSIONS {
        live.retain(|_, queue| !queue.pending.is_empty());
        if live.len() >= MAX_LIVE_TRY_VALUE_SESSIONS {
            return Err(fault("forms.try-value.busy", "the bounded Forms Try window pool is full"));
        }
    }
    let waiting = live.entry(key).or_default();
    if let Some(question) = work.replaces() { waiting.pending.retain(|queued| queued.question() != Some(question)); }
    if waiting.pending.len() >= MAX_TRY_VALUE_ENTRIES {
        return Err(fault("forms.try-value.busy", "too many Forms Try edits are waiting"));
    }
    waiting.pending.push(work);
    Ok(TryWindowCommandOutput::emit(Emit { effects: vec![queue(&next)], ui_scope: UiDirtyScope::None, ..Default::default() }))
}

pub fn start_window(
    payload: &SetTryValue,
    operation: &semio_plugin::AppOperationContext,
    transient: &FormsTryWindowTransient,
    lease: &FormsTryWindowLease,
) -> Result<TryWindowCommandOutput, Fault> {
    if payload.key.is_empty() || payload.key.len() > 512 || payload.window_id.is_empty() || payload.window_id.len() > 512 || payload.window_kind_id != "forms-try" || payload.input_id.as_ref().is_some_and(|value| value.is_empty() || value.len() > 512) || payload.param_key.as_ref().is_some_and(|value| value.is_empty() || value.len() > 128) || payload.option_value.as_ref().is_some_and(|value| value.len() > 512) || payload.facet.as_deref().is_some_and(|facet| !matches!(facet, "filter" | "offset" | "columnOffset")) { return Err(fault("forms.try-value.target-invalid", "the Forms answer target exceeds its bounded metadata")); }
    validate_target(&payload.window_id, &payload.window_kind_id, lease)?;
    if payload.vector_index.is_some() && payload.option_value.is_some() { return Err(fault("forms.try-value.input-invalid", "a partial answer cannot mix vector and option changes")); }
    if let Some(chunks) = &payload.initial_value_json_chunks {
        if chunks.is_empty() || chunks.len() > semio_ui_contract::UI_VALUE_MAX_ITEMS || chunks.iter().any(|chunk| chunk.len() > semio_ui_contract::UI_TEXT_MAX_BYTES) || chunks.iter().try_fold(0usize, |bytes, chunk| bytes.checked_add(chunk.len())).is_none_or(|bytes| bytes > MAX_COMMAND_INPUT_BYTES) { return Err(fault("forms.try-value.input-too-large", "the initial Forms answer exceeds its bounded UTF-8 chunks")); }
    }
    if payload.key.len() > 512 { return Err(fault("forms.try-value.key-too-large", "the Forms Try-value key exceeds 512 UTF-8 bytes")); }
    if let Some(chunks) = &payload.value_json_chunks {
        if payload.value_json.is_some() || payload.input_id.is_some() || payload.input_index.is_some() || payload.input_count.is_some() { return Err(fault("forms.try-value.input-invalid", "a complete chunked answer cannot mix input transports")); }
        let Ok(source) = semio_ui_contract::UiValue::join_text_chunks(chunks.iter().map(String::as_str), MAX_COMMAND_INPUT_BYTES) else { return Ok(TryWindowCommandOutput::transient(bound_reached(&working_transient(operation, lease, transient)?, &payload.key, "answerBytes", MAX_COMMAND_INPUT_BYTES)?)) };
        return start(operation, lease, TryValueWork::Single { payload: payload.clone(), source: Arc::from(source) });
    }
    if payload.payload.is_some() || payload.text.is_some() || (payload.value_json.is_none() && (payload.option_value.is_some() || payload.operation.is_some())) {
        return start(operation, lease, TryValueWork::Single { payload: payload.clone(), source: Arc::from("null") });
    }
    let Some(value_json) = &payload.value_json else { return Err(fault("forms.try-value.input-missing", "the Forms answer command carries no change")) };
    let input_count = payload.input_count.unwrap_or(1);
    if input_count > 1 && payload.input_id.is_none() { return Err(fault("forms.try-value.input-id-required", "multi-chunk Forms input requires an explicit input id")); }
    let input_id = payload.input_id.as_deref().unwrap_or(&payload.key);
    let Some(input) = stage_command_input(operation, lease, "setTryValue", input_id, payload.input_index.unwrap_or(0), input_count, value_json.owner())? else {
        return Ok(TryWindowCommandOutput::emit(Emit::default()));
    };
    start(&input.operation, lease, TryValueWork::Single { payload: payload.clone(), source: input.source })
}

/// 🚧️ Keeps the previous answer and records which bound the field has to report.
fn bound_reached(transient: &FormsTryWindowTransient, key: &str, code: &str, limit: usize) -> Result<FormsTryWindowTransient, Fault> {
    let notice = FormsTryBoundNotice { question_id: key.to_owned(), code: code.to_owned(), limit: limit.to_string() };
    Ok(FormsTryWindowTransient { notice: Some(notice), ..transient.clone() })
}

fn set_view(state: &FormsTryWindowTransient, question: &str, facet: &str, value: Option<Value>, choice_filter: bool) -> Result<FormsTryWindowTransient, Fault> {
    let mut fields = match state.view_values.value(question) { Some(Value::Object(fields)) => fields, _ => Object::new() };
    if choice_filter && fields.get("filter").and_then(Value::as_str).unwrap_or("") != value.as_ref().and_then(Value::as_str).unwrap_or("") { fields.remove("offset"); }
    let value = if choice_filter && value.as_ref().and_then(Value::as_str) == Some("") { None } else { value };
    if let Some(value) = value { fields.insert(facet.to_string(), value); } else { fields.remove(facet); }
    let view_values = if fields.is_empty() { state.view_values.without(question) } else { stored(&state.view_values, question, &semio_framework_pack_json::to_string(&Value::Object(fields)))? };
    let next = FormsTryWindowTransient { view_values, ..state.clone() };
    if next.try_values.len() + next.view_values.len() > MAX_TRY_VALUE_ENTRIES || retained_bytes(&next.try_values) + retained_bytes(&next.view_values) > answering::MAX_ANSWERS_BYTES { return Err(fault("forms.try-value.too-many-entries", "Forms Try state exceeds its bounded capacity")); }
    Ok(next)
}

fn retained_bytes(values: &FormsTryValues) -> usize {
    values.iter_chunks().iter().map(|(key, chunks)| key.len() + chunks.iter().map(|chunk| chunk.len()).sum::<usize>()).sum()
}

fn stored(values: &FormsTryValues, key: &str, raw: &str) -> Result<FormsTryValues, Fault> {
    if values.get_json(key).is_none() && values.len() >= MAX_TRY_VALUE_ENTRIES {
        return Err(fault("forms.try-value.too-many-entries", "Forms Try values are limited to 4,096 entries"));
    }
    Ok(with_raw(values, key, raw))
}

pub fn start_bulk_window(
    source: Arc<str>,
    operation: &semio_plugin::AppOperationContext,
    transient: &FormsTryWindowTransient,
    lease: &FormsTryWindowLease,
) -> Result<TryWindowCommandOutput, Fault> {
    let _ = transient;
    start(operation, lease, TryValueWork::Bulk { source })
}

fn apply_single(snapshot: &FormsSnapshot, state: &FormsTryWindowTransient, payload: &SetTryValue, source: &str) -> Result<FormsTryWindowTransient, Fault> {
    let incoming = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| fault("forms.try-value.input-invalid", "the complete Forms answer must be valid JSON"))?;
    if let Some(facet) = payload.facet.as_deref() {
        let question = answering::question(&snapshot.definition, &payload.key).ok_or_else(|| fault("forms.try-value.target-invalid", "the Forms view target names no question"))?;
        let value = match (facet, payload.operation.as_deref()) {
            ("offset" | "columnOffset", Some("offset")) => Value::from(payload.option_value.as_deref().and_then(|offset| offset.parse::<u32>().ok()).ok_or_else(|| fault("forms.try-value.input-invalid", "the window offset is not an unsigned integer"))? as f64),
            ("filter", _) if incoming.as_str().is_some() && source.len() <= answering::MAX_ANSWER_BYTES => incoming,
            _ => return Err(fault("forms.try-value.target-invalid", "the Forms answer target names no known view state")),
        };
        return set_view(state, &payload.key, facet, Some(value), facet == "filter" && matches!(question.kind.as_str(), "single" | "multi"));
    }
    let values = &state.try_values;
    let question = answering::question(&snapshot.definition, &payload.key);
    if question.is_none() { return Err(fault("forms.try-value.target-invalid", "the Forms answer target names no question")); }
    let current = values.value(&payload.key);
    let imported = match (&payload.payload, &payload.media_type) {
        (Some(source), None) => Some(semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| fault("forms.try-value.input-invalid", "the complete Forms answer must be valid JSON"))?),
        _ => None,
    };
    let incoming = imported.clone().or_else(|| payload.text.clone().map(Value::from)).unwrap_or(incoming);
    let value = if let Some(index) = payload.vector_index {
        let index = usize::try_from(index).map_err(|_| fault("forms.try-value.vector-index-invalid", "the vector component is outside its question"))?;
        let fields = question.and_then(|question| question.fields.as_deref()).unwrap_or(&[]);
        if index >= fields.len() { return Err(fault("forms.try-value.vector-index-invalid", "the vector component is outside its question")); }
        let current = current.or_else(|| question.map(answering::initial_answer)).unwrap_or(Value::Null);
        let mut array: Vec<_> = fields.iter().enumerate().map(|(position, field)| current.as_array().and_then(|array| array.get(position)).cloned().unwrap_or_else(|| Value::from(field.value.unwrap_or(0.0)))).collect();
        array[index] = incoming;
        Value::Array(array)
    } else if let Some(encoded) = payload.payload.as_ref().filter(|_| imported.is_none()) {
        let mut file = Object::new();
        let name = payload.name.clone().unwrap_or_default();
        if name.is_empty() {
            Value::Null
        } else {
            file.insert("name".to_string(), Value::from(name));
            file.insert("mediaType".to_string(), Value::from(payload.media_type.clone().unwrap_or_default()));
            file.insert("size".to_string(), Value::from(payload.size.unwrap_or(0) as f64));
            file.insert("content".to_string(), Value::from(encoded.clone()));
            Value::Object(file)
        }
    } else if let Some(question) = question {
        let current = current.or_else(|| match &payload.initial_value_json_chunks {
            Some(_) => None,
            None if payload.param_key.is_some() && crate::playbook::is_extension_block_kind(&question.kind) => Some(semio_framework_pack_json::from_dsl_value(&crate::playbook::default_value_for_block(question))),
            None => Some(answering::initial_answer(question)),
        });
        let current = match current {
            Some(value) => value,
            None => {
                let chunks = payload.initial_value_json_chunks.as_deref().unwrap_or(&[]);
                let raw = semio_ui_contract::UiValue::join_text_chunks(chunks.iter().map(String::as_str), MAX_COMMAND_INPUT_BYTES).map_err(|_| fault("forms.try-value.initial-value-invalid", "the initial parameter answer has invalid UTF-8 chunks"))?;
                let value = semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| fault("forms.try-value.initial-value-invalid", "the initial parameter answer must be a JSON object"))?;
                if !matches!(value, Value::Object(_)) { return Err(fault("forms.try-value.initial-value-invalid", "the initial parameter answer must be a JSON object")); }
                value
            }
        };
        let mut change = Change { value: Some(incoming), option: payload.option_value.clone(), param_key: payload.param_key.clone(), operation: payload.operation.clone() };
        let stale = || fault("forms.try-value.stale-option", "the selected Forms option no longer matches the current question");
        let resolve = |reference: &str, options: &[crate::playbook::PlaybookBlockOption]| answering::resolve_option_reference(options, reference).map(str::to_string).ok_or_else(stale);
        match change.operation.as_deref() {
            Some("selectRef") => {
                let token = change.value.as_ref().and_then(Value::as_str).ok_or_else(stale)?;
                if token != answering::OTHER && !token.is_empty() {
                    change.value = Some(Value::from(resolve(token, question.options.as_deref().unwrap_or(&[]))?));
                    change.operation = Some("selectExact".into());
                } else { change.operation = None; }
            }
            Some("chooseRef" | "toggleRef" | "rankUpRef" | "rankDownRef") => {
                let token = change.option.as_deref().ok_or_else(stale)?;
                let other = token == answering::OTHER && matches!(change.operation.as_deref(), Some("chooseRef" | "toggleRef"));
                if !other { change.option = Some(resolve(token, question.options.as_deref().unwrap_or(&[]))?); }
                change.operation = match change.operation.as_deref() {
                    Some("chooseRef") if other => Some("choose".into()),
                    Some("chooseRef") => Some("chooseExact".into()),
                    Some("toggleRef") if !other => Some("toggleExact".into()),
                    Some("rankUpRef") => Some("rankUp".into()),
                    Some("rankDownRef") => Some("rankDown".into()),
                    _ => None,
                };
            }
            Some("matrixRef" | "clearRowRef") => {
                let token = change.param_key.as_deref().ok_or_else(stale)?;
                change.param_key = Some(resolve(token, question.rows.as_deref().unwrap_or(&[]))?);
                if change.operation.as_deref() == Some("matrixRef") {
                    let token = change.value.as_ref().and_then(Value::as_str).ok_or_else(stale)?;
                    change.value = Some(Value::from(resolve(token, question.options.as_deref().unwrap_or(&[]))?));
                    change.operation = None;
                } else { change.operation = Some("clearRow".into()); }
            }
            _ => {}
        }
        match answering::apply_answer(question, current, change) {
            Edit::Value(value) => value,
            Edit::Bound { code, limit } => return Ok(bound_reached(state, &payload.key, code, limit)?),
        }
    } else {
        incoming
    };
    let raw = semio_framework_pack_json::to_string(&value);
    if raw.len() > answering::MAX_ANSWER_BYTES { return Ok(bound_reached(state, &payload.key, "answerBytes", answering::MAX_ANSWER_BYTES)?); }
    let next = stored(values, &payload.key, &raw)?;
    let total = retained_bytes(&next) + retained_bytes(&state.view_values);
    if total > answering::MAX_ANSWERS_BYTES { return Ok(bound_reached(state, &payload.key, "totalBytes", answering::MAX_ANSWERS_BYTES)?); }
    let notice = state.notice.clone().filter(|notice| notice.question_id != payload.key);
    Ok(FormsTryWindowTransient { try_values: next, notice, ..state.clone() })
}

fn with_raw(values: &FormsTryValues, key: &str, raw: &str) -> FormsTryValues {
    let chunks = split_chunks(raw);
    let content_id = try_value_content_id(&chunks);
    values.with_chunks(key, content_id, Arc::new(chunks))
}

fn split_chunks(raw: &str) -> Vec<SharedUtf8> {
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < raw.len() {
        let mut end = start.saturating_add(MAX_TRY_VALUE_BYTES_PER_STEP).min(raw.len());
        while end > start && !raw.is_char_boundary(end) { end -= 1; }
        if end == start { end += raw[start..].chars().next().map(char::len_utf8).unwrap_or(1); }
        chunks.push(SharedUtf8::from(&raw[start..end]));
        start = end;
    }
    if chunks.is_empty() { chunks.push(SharedUtf8::from("")); }
    chunks
}

fn apply_bulk(state: &FormsTryWindowTransient, source: &str) -> Result<FormsTryWindowTransient, Fault> {
    let Value::Object(entries) = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| fault("forms.try-values.invalid", "Forms Try values must be a JSON object"))? else {
        return Err(fault("forms.try-values.invalid", "Forms Try values must be a JSON object"));
    };
    let result = entries.into_iter().try_fold(state.try_values.clone(), |values, (key, value)| {
        if key.len() > 512 { return Err(fault("forms.try-values.key-too-large", "a Forms Try-values key exceeds 512 UTF-8 bytes")); }
        stored(&values, &key, &semio_framework_pack_json::to_string(&value))
    });
    let try_values = result?;
    if try_values.len() + state.view_values.len() > MAX_TRY_VALUE_ENTRIES || retained_bytes(&try_values) + retained_bytes(&state.view_values) > answering::MAX_ANSWERS_BYTES { return Err(fault("forms.try-value.too-many-entries", "Forms Try state exceeds its bounded capacity")); }
    Ok(FormsTryWindowTransient { try_values, ..state.clone() })
}

fn validate_continuation(payload: &SetTryValueStep, operation: &semio_plugin::AppOperationContext, lease: &FormsTryWindowLease) -> Result<(), Fault> {
    if payload.app_id != operation.app_instance_id.to_string()
        || payload.document_id != operation.parent_document_id
        || !lease.matches(&payload.window_id, &payload.window_kind_id, payload.window_generation, payload.document_generation)
    {
        return Err(fault("forms.try-value.checkpoint-invalid", "the Forms continuation identity or window lease is invalid"));
    }
    Ok(())
}

pub fn advance_window(
    snapshot: &FormsSnapshot,
    payload: &SetTryValueStep,
    operation: &semio_plugin::AppOperationContext,
    transient: &FormsTryWindowTransient,
    lease: &FormsTryWindowLease,
) -> Result<TryWindowCommandOutput, Fault> {
    advance_restored(snapshot, payload, operation, transient, lease, &Object::new())
}

/// 💾️ [`advance_window`] after a reload: the persisted answers become the working copy before the edit applies.
pub fn advance_restored(
    snapshot: &FormsSnapshot,
    payload: &SetTryValueStep,
    operation: &semio_plugin::AppOperationContext,
    transient: &FormsTryWindowTransient,
    lease: &FormsTryWindowLease,
    restored: &Object,
) -> Result<TryWindowCommandOutput, Fault> {
    validate_continuation(payload, operation, lease)?;
    Ok(match drain(snapshot, operation, lease, transient, restored)? {
        Some(next) => TryWindowCommandOutput::transient(next),
        None => TryWindowCommandOutput::emit(Emit::default()),
    })
}

/// 🧵️ The window's answers as far as they are computed, ahead of the published transient when that lags.
fn working_transient(operation: &semio_plugin::AppOperationContext, lease: &FormsTryWindowLease, transient: &FormsTryWindowTransient) -> Result<FormsTryWindowTransient, Fault> {
    let live = locked(queues())?;
    let head = live.get(&window_key(operation, lease)).and_then(|queue| queue.head.as_ref());
    Ok(TryHead::working(head, transient).unwrap_or_else(|| transient.clone()))
}

/// 🚰️ Applies every waiting edit of the window in the order it was made and returns the answers still to publish, or `None`
/// when the published transient already holds them. A refused edit is left out without losing the others.
pub fn drain(
    snapshot: &FormsSnapshot,
    operation: &semio_plugin::AppOperationContext,
    lease: &FormsTryWindowLease,
    transient: &FormsTryWindowTransient,
    restored: &Object,
) -> Result<Option<FormsTryWindowTransient>, Fault> {
    let key = window_key(operation, lease);
    let (work, head) = {
        let mut live = locked(queues())?;
        let Some(waiting) = live.get_mut(&key) else { return Ok(None) };
        waiting.take(transient)
    };
    if work.is_empty() { return Ok(head); }
    let ahead = head.is_some();
    let mut values = head.unwrap_or_else(|| transient.clone());
    if values.try_values.is_empty() {
        for (key, value) in restored.iter() {
            values.try_values = stored(&values.try_values, key, &semio_framework_pack_json::to_string(value))?;
        }
    }
    let (mut applied, mut refused) = (false, None);
    for edit in work {
        let next = match edit {
            TryValueWork::Single { payload, source } => apply_single(snapshot, &values, &payload, &source),
            TryValueWork::Bulk { source } => apply_bulk(&values, &source),
        };
        match next {
            Ok(next) => (values, applied) = (next, true),
            Err(fault) => refused = Some(fault),
        }
    }
    if !applied {
        if let Some(fault) = refused { return Err(fault); }
    }
    if applied || ahead {
        if let Some(waiting) = locked(queues())?.get_mut(&key) {
            waiting.head = Some(TryHead { baseline_root_token: transient.try_values.root_token(), baseline_revision: transient.try_values.revision(), baseline_view_root: transient.view_values.root_token(), baseline_view_revision: transient.view_values.revision(), baseline_notice: transient.notice.clone(), values: values.clone() });
        }
    }
    Ok(Some(values))
}

pub fn handle(_payload: &SetTryValue, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Err(fault("forms.try-value.window-required", "a Forms answer is set through its Try window"))
}

pub fn handle_step(_payload: &SetTryValueStep, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Err(fault("forms.try-value.window-required", "a Forms answer continues in its Try window"))
}

fn fault(code: &'static str, message: &'static str) -> Fault { Fault::new(FaultOrigin::App, FaultCode::new(code), message) }



#[cfg(test)]
#[path = "🧪️tests/🔬️addresses/🦀️.rs"]
mod address_tests;
