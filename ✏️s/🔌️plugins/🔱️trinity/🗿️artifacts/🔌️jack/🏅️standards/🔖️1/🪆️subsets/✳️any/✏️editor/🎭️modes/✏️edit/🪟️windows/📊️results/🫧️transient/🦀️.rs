//! 📊️ Ephemeral execution output for one concrete Jack results window.

pub const WINDOW_KIND_ID: &str = "trinity-jack-results";

#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
pub use schema::{JackResultsWindowTransient, JackResultsWindowTransientDiff};

impl pack::snapshot::ArtifactDsl for JackResultsWindowTransient {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, rest)| rest);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for JackResultsWindowTransient {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for JackResultsWindowTransient {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
mod mutations;
pub use mutations::*;

/// 📏️ Heap bytes one property value retains (inline enum size plus every owned string/key), the
/// same walk for a table cell and for a fixture node's property bag.
fn property_value_retained_bytes(value: &semio_framework_graph_manifest::PropertyValue) -> usize {
    let inline = size_of::<semio_framework_graph_manifest::PropertyValue>();
    match value {
        semio_framework_graph_manifest::PropertyValue::Null | semio_framework_graph_manifest::PropertyValue::Bool(_) | semio_framework_graph_manifest::PropertyValue::Number(_) => inline,
        semio_framework_graph_manifest::PropertyValue::String(text)
        | semio_framework_graph_manifest::PropertyValue::Integer(text)
        | semio_framework_graph_manifest::PropertyValue::Ref(text) => inline.saturating_add(text.len()),
        semio_framework_graph_manifest::PropertyValue::Bytes(bytes) => inline.saturating_add(bytes.len()),
        semio_framework_graph_manifest::PropertyValue::Array(items) => items.iter().fold(inline, |bytes, item| bytes.saturating_add(property_value_retained_bytes(item))),
        semio_framework_graph_manifest::PropertyValue::Object(entries) => entries.iter().fold(inline, |bytes, (key, item)| bytes.saturating_add(key.len()).saturating_add(property_value_retained_bytes(item))),
    }
}

/// 📏️ Bytes a published query result actually retains — counted, never the executor's 1 MiB
/// admission ceiling: adding that ceiling to the transient's own header overran the one-item
/// envelope (`ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES`, the same 1 MiB) for EVERY result, so no query
/// output could ever be published. The executor already refuses results past its ceiling, so this
/// count is bounded by it.
fn query_result_retained_bytes(result: &crate::standards::v1::subsets::any::schema::ast::QueryResult) -> Result<usize, semio_framework_value::ValueError> {
    let mut bytes = size_of::<crate::standards::v1::subsets::any::schema::ast::QueryResult>();
    for column in &result.columns {
        bytes = bytes.saturating_add(size_of::<String>()).saturating_add(column.len());
    }
    for row in &result.rows {
        bytes = bytes.saturating_add(size_of::<Vec<semio_framework_graph_manifest::PropertyValue>>());
        for cell in row {
            bytes = bytes.saturating_add(property_value_retained_bytes(cell));
        }
    }
    if let Some(fixture) = result.graph_snapshot.as_deref() {
        bytes = bytes.saturating_add(size_of::<crate::standards::v1::subsets::any::schema::ast::JackQueryGraphSnapshot>()).saturating_add(fixture.name.len()).saturating_add(fixture.manifest_id.len());
        for node in &fixture.nodes {
            bytes = bytes.saturating_add(size_of::<crate::standards::v1::subsets::any::schema::graph::Node>()).saturating_add(node.id.len()).saturating_add(node.kind.len()).saturating_add(node.name.len());
            bytes = node.properties.iter().fold(bytes, |bytes, (key, value)| bytes.saturating_add(key.len()).saturating_add(property_value_retained_bytes(value)));
            bytes = node.ports.iter().fold(bytes, |bytes, port| bytes.saturating_add(size_of::<crate::standards::v1::subsets::any::schema::graph::Port>()).saturating_add(port.id.len()).saturating_add(port.kind.len()));
        }
        for edge in &fixture.edges {
            bytes = bytes.saturating_add(size_of::<crate::standards::v1::subsets::any::schema::graph::Edge>()).saturating_add(edge.id.len()).saturating_add(edge.kind.len()).saturating_add(edge.source.len()).saturating_add(edge.target.len());
            bytes = edge.properties.iter().fold(bytes, |bytes, (key, value)| bytes.saturating_add(key.len()).saturating_add(property_value_retained_bytes(value)));
        }
    }
    Ok(bytes)
}

fn results_window_transient_footprint(mutation: &JackResultsWindowTransientMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    let JackResultsWindowTransientMutation::ReplaceQueryResult(value) = mutation;
    let result_bytes = match value.result.as_ref() { Some(result) => query_result_retained_bytes(result).map_err(semio_framework_value::ValueError::into_message)?, None => 0 };
    let retained_bytes = size_of::<JackResultsWindowTransient>()
        .checked_add(value.execution_id.as_ref().map_or(0, String::len))
        .and_then(|bytes| bytes.checked_add(value.error.as_ref().map_or(0, String::len)))
        .and_then(|bytes| bytes.checked_add(result_bytes))
        .ok_or_else(|| "Jack results-window footprint overflowed".to_string())?;
    let footprint = store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(retained_bytes);
    footprint.is_admissible().then_some(footprint).ok_or_else(|| "Jack results-window transient exceeds its retained publication envelope".into())
}

fn results_window_transient_transfer(mutation: JackResultsWindowTransientMutation) -> JackResultsWindowTransient {
    let JackResultsWindowTransientMutation::ReplaceQueryResult(value) = mutation;
    JackResultsWindowTransient { query_execution_id: value.execution_id, result: value.result, query_error: value.error }
}



pub struct JackResultsWindowTransientOwner;

impl semio_plugin::WindowTransientOwner for JackResultsWindowTransientOwner {
    const WINDOW_KIND_ID: &'static str = WINDOW_KIND_ID;
    type State = JackResultsWindowTransient;
    type Mutation = JackResultsWindowTransientMutation;

    fn owners_birth_demands()->semio_framework_value::RetirementDemand{semio_plugin::transfer_owners_birth_demands::<Self::State,Self::Mutation>()}
    fn build_owners() -> semio_plugin::WindowTransientOwnerBundle<Self::State, Self::Mutation> {
        let state = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::State>::default());
        let mutation = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::Mutation>::default());
        let preparation = std::sync::Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(results_window_transient_footprint, results_window_transient_transfer, state.clone(), mutation.clone()));
        semio_plugin::WindowTransientOwnerBundle::new(preparation, state, mutation)
    }
}

pub fn register(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<JackResultsWindowTransientOwner>()
}

pub fn addressed(window_id: &str, view: &semio_plugin::ViewModel, mutation: JackResultsWindowTransientMutation) -> Result<semio_plugin::WindowTransientMutation, semio_plugin::Fault> {
    use semio_plugin::{Fault, FaultCode, FaultOrigin, WindowTransientMutation};
    let kind = view.window_instances.iter().find(|window| window.id == window_id).map(|window| window.window_kind_id.as_str());
    if kind != Some(WINDOW_KIND_ID) {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("jack.results-window-required"), "Jack query output requires the explicit attached results window"));
    }
    Ok(WindowTransientMutation::of::<JackResultsWindowTransientOwner>(window_id, mutation))
}

#[path = "🚪️io/🦀️.rs"]
pub mod io;
