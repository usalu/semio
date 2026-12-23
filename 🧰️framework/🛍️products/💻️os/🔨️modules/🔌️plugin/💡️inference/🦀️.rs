//! 💡️ Artifact inference services: metadata, registry, cancellation and the cold wire entry points.
use semio_plugin_plugin_program::ARTIFACT_INFERENCE_WIRE_VERSION;
use semio_plugin_decl_registry::ArtifactInferenceExecution;
use semio_plugin_decl_registry::ArtifactInferenceExecutionError;
use semio_plugin_decl_registry::ArtifactInferenceExecutionRequest;
use semio_plugin_decl_registry::ArtifactInferenceRegistrationConflict;
use semio_plugin_decl_registry::ArtifactInferenceRegistrationError;
use semio_plugin_decl_registry::ArtifactInferenceStepContext;
use semio_plugin_decl_registry::WireArtifactInferenceBudget;
use semio_plugin_decl_registry::WireArtifactInferenceCacheMode;
use semio_plugin_plugin_program::WireArtifactInferenceRequest;
use semio_plugin_plugin_program::WireArtifactInferenceResult;
use semio_plugin_plugin_program::artifact_inference_service_registry;
use semio_plugin_plugin_program::inference_child_dependency_parts;
use semio_plugin_plugin_program::validate_wire_request_resources;
#[cfg(test)]
use semio_plugin_plugin_program::inference_gateway::wire_artifact_infer_from_cold;
#[cfg(test)]
use semio_plugin_plugin_program::wire_artifact_infer_cold;
#[cfg(test)]
use crate::inference_gateway::cancel_artifact_inference;
use protocol::{OpBinary, OpText};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
#[cfg(test)]
use semio_plugin_decl_views::NoConfig;

pub use protocol::{inference_child, InferenceChildren};

pub fn register_artifact_inference_service(service: ArtifactInferenceService) -> Result<(), ArtifactInferenceRegistrationError> {
    artifact_inference_service_registry().write().map_err(|_| ArtifactInferenceRegistrationError::Unavailable)?.register(service)
}

/// 🔬️ Verifies native inference services against the established registry without mutation.
pub fn preflight_artifact_inference_services(services: &[ArtifactInferenceService]) -> Result<(), ArtifactInferenceRegistrationError> {
    let mut proposed = ArtifactInferenceServiceRegistry::new();
    for service in services {
        proposed.register(*service)?;
    }
    let registry = artifact_inference_service_registry().read().map_err(|_| ArtifactInferenceRegistrationError::Unavailable)?;
    for service in services {
        let key = ArtifactInferenceServiceKey::from(service.metadata());
        if let Some(existing) = registry.by_key.get(&key) {
            if !existing.identical_to(service) {
                return Err(ArtifactInferenceRegistrationError::Conflict(Box::new(ArtifactInferenceRegistrationConflict { key, existing: existing.metadata(), incoming: service.metadata() })));
            }
        }
    }
    Ok(())
}

/// 📌️ Registers native inference services only after the whole candidate set is conflict-free.
pub fn register_artifact_inference_services(services: Vec<ArtifactInferenceService>) -> Result<(), ArtifactInferenceRegistrationError> {
    preflight_artifact_inference_services(&services)?;
    let mut registry = artifact_inference_service_registry().write().map_err(|_| ArtifactInferenceRegistrationError::Unavailable)?;
    for service in services {
        registry.register(service)?;
    }
    Ok(())
}

pub fn artifact_inference_service(artifact_kind: &str, inference_schema: &str) -> Result<Option<ArtifactInferenceService>, ValueError> {
    Ok(artifact_inference_service_registry().read().map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"artifact inference registry is poisoned"))?.get(artifact_kind, inference_schema).copied())
}

pub fn list_artifact_inference_services() -> Result<Vec<ArtifactInferenceServiceMetadata>, ArtifactInferenceExecutionError> {
    Ok(artifact_inference_service_registry().read().map_err(|_| ArtifactInferenceExecutionError::new("artifact-inference.unavailable", "artifact inference registry is poisoned"))?.metadata())
}

/// 💡️ Runs one bounded native inference through its immutable request contract.
pub async fn infer_artifact(artifact_kind: &str, inference_schema: &str, request: &ArtifactInferenceExecutionRequest<'_>,cx:&mut ArtifactInferenceStepContext<'_>) -> Result<ArtifactInferenceExecutionStep, ArtifactInferenceExecutionError> {
    let service =
        artifact_inference_service(artifact_kind, inference_schema).map_err(|error|ArtifactInferenceExecutionError::native(error,true))?.ok_or_else(|| ArtifactInferenceExecutionError::new("artifact-inference.not-registered", format!("no native inference service for {artifact_kind}/{inference_schema}")))?;
    service.infer(request,cx)
}

#[cfg(test)]
include!("../🧪️tests/🔬️app-artifact-inference-service/🦀️.rs");

#[cfg(test)]
include!("../🧪️tests/🔬️app-artifact-inference-wire/🦀️.rs");

/// ⚠️ Original typed causes cross the recipient without display allocation.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub enum ArtifactInferenceGatewayFailure{Native(ValueError),Json(semio_framework_pack_json::JsonError),Execution(ArtifactInferenceExecutionError),Literal(&'static str)}

/// 🧾️ Holds the original semantic cause and a distinct original receipt refusal.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct ArtifactInferenceGatewayRefusal{pub primary:ArtifactInferenceGatewayFailure,pub receipt_refusal:Option<ValueError>}
impl From<ArtifactInferenceGatewayFailure> for ArtifactInferenceGatewayRefusal{fn from(primary:ArtifactInferenceGatewayFailure)->Self{Self{primary,receipt_refusal:None}}}
impl From<ValueError> for ArtifactInferenceGatewayRefusal{fn from(primary:ValueError)->Self{ArtifactInferenceGatewayFailure::Native(primary).into()}}

impl From<ValueError> for ArtifactInferenceGatewayFailure{fn from(value:ValueError)->Self{Self::Native(value)}}

impl ArtifactInferenceGatewayFailure {
 pub fn fault_wire_fields(&self)->(&str,&str,RetainedCloneProgress){
  match self{
   Self::Native(error)=>(error.kind.as_str(),&error.message,error.retained_progress()),
   Self::Execution(error)=>(error.code,error.cause.as_ref().map_or(error.message.as_str(),|cause|cause.primary.message()),error.retained_progress),
   Self::Literal(message)=>("inference.gateway.refusal",message,Default::default()),
   Self::Json(error)=>{use semio_framework_pack_json::JsonError;match error{
    JsonError::Native(error)=>(error.kind.as_str(),&error.message,error.retained_progress()),
    JsonError::DuplicateMember{name,..}=>("json.duplicateMember",name,Default::default()),
    JsonError::UnexpectedEof=>("json.unexpectedEof","unexpectedEof",Default::default()),JsonError::UnexpectedByte{..}=>("json.unexpectedByte","unexpectedByte",Default::default()),JsonError::InvalidNumber(_)=>("json.invalidNumber","invalidNumber",Default::default()),JsonError::InvalidEscape(_)=>("json.invalidEscape","invalidEscape",Default::default()),JsonError::InvalidUnicodeEscape(_)=>("json.invalidUnicodeEscape","invalidUnicodeEscape",Default::default()),JsonError::UnpairedSurrogate(_)=>("json.unpairedSurrogate","unpairedSurrogate",Default::default()),JsonError::ControlCharacterInString{..}=>("json.controlCharacterInString","controlCharacterInString",Default::default()),JsonError::InvalidUtf8=>("json.invalidUtf8","invalidUtf8",Default::default()),JsonError::TrailingData(_)=>("json.trailingData","trailingData",Default::default()),JsonError::MaxDepthExceeded(_)=>("json.maxDepthExceeded","maxDepthExceeded",Default::default()),
   }}
  }
 }
 /// 🧭️ Borrows scalar JSON positions from the same retained grammar refusal.
 pub fn fault_source(&self)->Option<semio_framework_diagnostic::FaultSource>{
  use semio_framework_pack_json::JsonError;use semio_framework_diagnostic::FaultSource;let Self::Json(error)=self else{return None};Some(match error{
   JsonError::UnexpectedByte{found,offset}|JsonError::ControlCharacterInString{byte:found,offset}=>FaultSource{offset:Some(*offset as u64),byte:Some(*found),depth:None},
   JsonError::InvalidNumber(offset)|JsonError::InvalidEscape(offset)|JsonError::InvalidUnicodeEscape(offset)|JsonError::UnpairedSurrogate(offset)|JsonError::TrailingData(offset)|JsonError::DuplicateMember{offset,..}=>FaultSource{offset:Some(*offset as u64),..Default::default()},
   JsonError::MaxDepthExceeded(depth)=>FaultSource{depth:Some(u64::from(*depth)),..Default::default()},_=>return None,
  })
 }
 pub fn source_identity(&self)->usize{self.fault_wire_fields().1.as_ptr()as usize}
}

pub use semio_plugin_decl_registry::artifact_inference::*;

pub use semio_plugin_plugin_program::artifact_inference::*;

