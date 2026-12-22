//! 📸️ The generic executable of a declared snapshot inference: the artifact's canonical pack in, the inference value out, admitted, budgeted and cancellable between work units. See [`super`].

use super::{ArtifactInferenceExecution, ArtifactInferenceExecutionError, ArtifactInferenceExecutionRequest, ArtifactInferenceExecutionStep, ArtifactInferencePayloadContract, ArtifactInferenceService, ArtifactInferenceServiceMetadata, ArtifactInferenceStepContext, WireArtifactInferenceCacheMode};
use pack::snapshot::ArtifactPack;
use semio_framework_schema_composition::{ArtifactCompositionFields, ChildRefFields, ChildRefVisitor};
use semio_framework_schema_registry::ArtifactInferenceDescriptor;
use semio_framework_value::{FromValue, RetirementDemand, ValueError, ValueRefusalKind};

/// 💡️ The service of `I` over the artifact kind `artifact_kind`: identity and versions from the declaration, the artifact schema being the inference id `<artifact schema>.<inference name>` without its name, the descriptor's JSON schema as output schema, the artifact's pack as the whole request. The owner is the plugin segment of the kind (`s.<plugin>.<artifact>`).
pub fn snapshot_inference_service<I, S>(artifact_kind: &'static str, descriptor: &ArtifactInferenceDescriptor) -> ArtifactInferenceService
where
    S: ArtifactPack + ArtifactCompositionFields + ::semio_framework_value::FromValue,
    I: protocol::InferenceSpec<S>,
{
    debug_assert_eq!(descriptor.id, I::inference_schema_id(), "inference descriptor and inference type must name one schema");
    let segments = artifact_kind.strip_prefix("s.").unwrap_or(artifact_kind);
    ArtifactInferenceService::new(
        ArtifactInferenceServiceMetadata {
            owner: segments.split('.').next().unwrap_or(segments),
            artifact_kind,
            artifact_schema: descriptor.id.rsplit_once('.').map_or(descriptor.id, |(schema, _)| schema),
            artifact_schema_version: 1,
            inference_schema: descriptor.id,
            inference_schema_version: I::schema_version(),
            algorithm_version: I::schema_version(),
            policy_version: 1,
            payload: Some(ArtifactInferencePayloadContract::pack_bound(descriptor.id, descriptor.inference.json_schema, "step")),
        },
        infer_snapshot::<I, S>,
        no_retained_demands,
    )
}

/// 🧒️ The owned children one request carries, read from its `dependencies` under [`super::inference_child_dependency`].
pub struct RequestChildren<'r>(pub &'r [(String, Vec<u8>)]);

impl protocol::InferenceChildren for RequestChildren<'_> {
    fn child_pack(&self, slot: &str, child_id: &str) -> Option<&[u8]> {
        let key = super::inference_child_dependency(slot, child_id);
        self.0.iter().find(|(name, _)| *name == key).map(|(_, pack)| pack.as_slice())
    }
}

/// 🔍️ Remembers the first lookup of a child the request does not carry, so the refusal keeps its own code.
struct TrackedChildren<'r> {
    carried: RequestChildren<'r>,
    missing: std::cell::RefCell<Option<(String, String)>>,
}

impl protocol::InferenceChildren for TrackedChildren<'_> {
    fn child_pack(&self, slot: &str, child_id: &str) -> Option<&[u8]> {
        let pack = self.carried.child_pack(slot, child_id);
        if pack.is_none() {
            self.missing.borrow_mut().get_or_insert_with(|| (slot.to_string(), child_id.to_string()));
        }
        pack
    }
}

/// 🚫️ The typed refusal naming an owned child the request does not carry.
fn child_missing(slot: &str, child_id: &str) -> ArtifactInferenceExecutionError {
    refusal("artifact-inference.child-missing", format!("the request carries no owned child {slot}/{child_id}"))
}

/// 📋️ The child refs of a snapshot the request has no content for.
struct Required<'c, 'r> {
    children: &'c RequestChildren<'r>,
    missing: Option<(&'static str, String)>,
}

impl<'a> ChildRefVisitor<'a> for Required<'_, '_> {
    type Error = std::convert::Infallible;
    fn step(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn child(&mut self, slot: &'static str, fields: ChildRefFields<'a>) -> Result<(), Self::Error> {
        if self.missing.is_none() && protocol::InferenceChildren::child_pack(self.children, slot, fields.child_id).is_none() {
            self.missing = Some((slot, fields.child_id.to_string()));
        }
        Ok(())
    }
}

/// ✅️ Refuses a composed snapshot unless the request carries every owned child it names: an inference never runs over an empty child.
pub fn require_inference_children<S: ArtifactCompositionFields>(snapshot: &S, children: &RequestChildren<'_>) -> Result<(), ArtifactInferenceExecutionError> {
    let mut required = Required { children, missing: None };
    let Ok(()) = snapshot.visit_child_refs(&mut required);
    required.missing.map_or(Ok(()), |(slot, child_id)| Err(child_missing(slot, &child_id)))
}

/// ♻️ A snapshot inference retains no child between invocations.
fn no_retained_demands(_request: &ArtifactInferenceExecutionRequest<'_>, _copy: usize) -> Result<RetirementDemand, ValueError> {
    Ok(RetirementDemand::default())
}

/// 🙅️ A terminal execution refusal.
fn refusal(code: &'static str, message: impl Into<String>) -> ArtifactInferenceExecutionError {
    ArtifactInferenceExecutionError::new(code, message)
}

/// 🚦️ Rejects invalid identities, cache modes and budgets before the snapshot is decoded, and yields the allocation bound.
fn admit_request(request: &ArtifactInferenceExecutionRequest<'_>) -> Result<usize, ArtifactInferenceExecutionError> {
    if request.cancellation_id.trim().is_empty() {
        return Err(refusal("artifact-inference.cancellation", "cancellation identity is required"));
    }
    if request.budgets.allocation_bytes == 0 || request.budgets.work_units == 0 || request.budgets.recursion_depth == 0 {
        return Err(refusal("artifact-inference.budget", "allocation, work, and recursion budgets must be non-zero"));
    }
    if request.requested_cache_mode == WireArtifactInferenceCacheMode::Incremental {
        return Err(refusal("artifact-inference.cache-mode", "a snapshot inference has no incremental algorithm"));
    }
    let request_bytes = request
        .policy
        .len()
        .saturating_add(request.canonical_payload.len())
        .saturating_add(request.previous_state.map_or(0, <[u8]>::len))
        .saturating_add(request.dependencies.iter().fold(0usize, |total, (owner, payload)| total.saturating_add(owner.len()).saturating_add(payload.len())));
    let allocation = usize::try_from(request.budgets.allocation_bytes).map_err(|_| refusal("artifact-inference.budget", "allocation budget exceeds this runtime's address space"))?;
    if request_bytes > allocation {
        return Err(refusal("artifact-inference.budget", format!("request consumes {request_bytes} bytes, above allocation limit {allocation}")));
    }
    Ok(allocation)
}

/// ⏱️ Admits one more work unit unless the operation was cancelled or its work budget is spent.
fn admit_work_unit(request: &ArtifactInferenceExecutionRequest<'_>, cancelled: bool, work: &mut u64) -> Result<(), ArtifactInferenceExecutionError> {
    if request.cancelled || cancelled {
        return Err(refusal("artifact-inference.cancelled", "inference was cancelled between work units"));
    }
    *work = work.saturating_add(1);
    if *work > request.budgets.work_units {
        return Err(refusal("artifact-inference.budget", "inference work budget exhausted"));
    }
    Ok(())
}

/// 🧽️ Zeroes an output that is refused after it was encoded.
struct OutputGuard(Vec<u8>);

impl Drop for OutputGuard {
    fn drop(&mut self) {
        let pointer = self.0.as_mut_ptr();
        for index in 0..self.0.capacity() {
            unsafe {
                std::ptr::write_volatile(pointer.add(index), 0);
            }
        }
        std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
    }
}

/// 🧠️ Decodes the pack, requires every owned child, infers with a checkpoint between work units, and encodes the value.
fn infer_snapshot<I, S>(request: &ArtifactInferenceExecutionRequest<'_>, cx: &mut ArtifactInferenceStepContext<'_>) -> Result<ArtifactInferenceExecutionStep, ArtifactInferenceExecutionError>
where
    S: ArtifactPack + ArtifactCompositionFields + ::semio_framework_value::FromValue,
    I: protocol::InferenceSpec<S>,
{
    let allocation = admit_request(request)?;
    let mut work = 0u64;
    admit_work_unit(request, cx.is_cancelled(), &mut work)?;
    let decoded = S::decode_pack(request.canonical_payload).map_err(|error| refusal("artifact-inference.snapshot-decode", format!("invalid canonical artifact pack: {error:?}")))?.guard_decoded();
    let snapshot = decoded.get();
    require_inference_children(snapshot, &RequestChildren(request.dependencies))?;
    let children = TrackedChildren { carried: RequestChildren(request.dependencies), missing: Default::default() };
    let mut stopped = None;
    let inferred = I::infer_composed(snapshot, &children, &mut || {
        admit_work_unit(request, cx.is_cancelled(), &mut work).map_err(|error| {
            stopped = Some(error);
            ValueError::literal(ValueRefusalKind::OwnershipLimit, "inference stopped between work units")
        })
    })
    .map_err(|error| stopped.take().or_else(|| children.missing.take().map(|(slot, child_id)| child_missing(&slot, &child_id))).unwrap_or_else(|| ArtifactInferenceExecutionError::native(error, true)))?;
    admit_work_unit(request, cx.is_cancelled(), &mut work)?;
    let mut canonical_payload = OutputGuard(semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&inferred)));
    if canonical_payload.0.len() > allocation {
        return Err(refusal("artifact-inference.budget", "inference result exceeds allocation budget"));
    }
    Ok(ArtifactInferenceExecution {
        retirement_progress: Default::default(),
        canonical_payload: Some(std::mem::take(&mut canonical_payload.0)),
        diagnostics: Vec::new(),
        validity: "valid".into(),
        quality: "exact".into(),
        complete: true,
        actual_cache_mode: request.requested_cache_mode.clone(),
    }
    .into_step(true))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
