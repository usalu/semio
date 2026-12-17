//! 🔐️ Prepares the verified Layout codec and request for the native actor relay.
use super::*;
use semio_plugin_guest_contract::original_query_wire::{OriginalQueryWire, HEADER_BYTES};
use semio_plugin_guest_contract::{PluginHostError, TurnFault};
use semio_plugin_host::{CompiledHandle, GuestRelayBytes, GuestRelayOperationCaps, GuestRelayOperationRequest, GuestRelayOperationStatus, GuestRelayOwnedQueryCall, GuestRelayQueryRecoveryPermit, GuestRuntimes};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

const LAYOUT_QUERY_KIND: &str = "layout.original-query";
const PAIR_KIND: &str = "2d.layout";
const PAIR_SCHEMA: &str = "layout.layout";

/// 📦️ A folded request whose verified package remains resident through native execution.
pub struct PreparedOriginalQuery {
    runtime: Arc<GuestRuntimes>,
    compiled: Arc<CompiledHandle>,
    frame: OriginalQueryFrame,
    actor: semio_plugin_host::RuntimeActorId,
    serial: u64,
    caps: GuestRelayOperationCaps,
    permit: GuestRelayQueryRecoveryPermit,
}

fn policy() -> Result<GuestRelayOperationCaps, AuthorityError> {
    static POLICY: OnceLock<Result<GuestRelayOperationCaps, serde_json::Error>> = OnceLock::new();
    POLICY.get_or_init(|| serde_json::from_str(include_str!("original-query-relay.json")))
        .as_ref()
        .copied()
        .map_err(catalog_error)
}

struct OriginalQueryFrame {
    header: [u8; HEADER_BYTES],
    document: Box<str>,
    link: Box<str>,
    pair: ArtifactPair,
}

impl OriginalQueryFrame {
    fn parts(&self) -> [&[u8]; 5] {
        let wire = OriginalQueryWire { document: &self.document, link: &self.link, pack: &self.pair.pack, spr: &self.pair.spr };
        let [document, link, pack, spr] = wire.fields();
        [&self.header, document, link, pack, spr]
    }
}

fn query_frame(pair: ArtifactPair, document: &str, link: &str) -> Result<OriginalQueryFrame, AuthorityError> {
    let source = OriginalQueryWire { document, link, pack: &pair.pack, spr: &pair.spr };
    let header = source.header().ok_or_else(|| catalog("invalid original query frame"))?;
    Ok(OriginalQueryFrame { header, document: document.into(), link: link.into(), pair })
}

impl VerifiedNativeArtifactCodec {
    /// 🛡️ This declared artifact requires the authenticated retained query job.
    pub fn requires_protected_original_query(&self) -> bool {
        self.identity.artifact_kind == PAIR_KIND && self.identity.artifact_schema == PAIR_SCHEMA
    }

    /// 📥️ Verifies the package and seals the exact query frame before obtaining live Hub gates.
    pub async fn prepare_protected_original_query(&self, pair: ArtifactPair, document: &str, link: &str, context: &OperationContext<'_>) -> Result<PreparedOriginalQuery, AuthorityError> {
        if !self.requires_protected_original_query() { return Err(catalog("artifact has no protected original query")); }
        semio_hub_artifact_authority::validate_pair_budget(&pair, context.limits(), ArtifactValidationStage::Input)?;
        context.checkpoint()?;
        self.guest.prepare_native_original_query(pair, document, link, context).await
    }
}

impl GuestArtifactCodecBinding {
    async fn prepare_native_original_query(&self, pair: ArtifactPair, document: &str, link: &str, context: &OperationContext<'_>) -> Result<PreparedOriginalQuery, AuthorityError> {
        let caps = policy()?;
        let request = query_request(caps, context)?;
        caps.admitted_request(request).map_err(catalog_error)?;
        self.component.verified(context).await?;
        let compiled = self.component.compiled(context).await?;
        let runtime = Arc::clone(&self.component.runtime);
        if !matches!(runtime.as_ref(), GuestRuntimes::Owned(_)) {
            return Err(catalog("protected original query requires the native owned guest"));
        }
        let plugin = self.component.position.checked_add(1).and_then(|value| u16::try_from(value).ok())
            .ok_or(AuthorityError::ResourceLimit("native query plugin ordinal"))?;
        let serial = context.serial();
        let generation = u16::try_from(serial >> 32).ok().filter(|value| *value < (1 << 14))
            .ok_or(AuthorityError::ResourceLimit("native query actor ordinal"))?;
        let actor = semio_plugin_host::RuntimeActorId::new(plugin, 0, serial as u32, generation).await;
        let permit = reserve_query_capacity(context).await?;
        let frame = query_frame(pair, document, link)?;
        context.checkpoint()?;
        Ok(PreparedOriginalQuery { runtime, compiled, frame, actor, serial, caps, permit })
    }
}

const LAYOUT_EDGE_QUERY_KIND: &str = "layout.post-apply-edge-query";

struct EdgeQueryFrame {
    header: [u8; semio_plugin_guest_contract::edge_query_wire::HEADER_BYTES],
    query: Box<[u8]>,
    pair: Arc<ArtifactPair>,
}
impl EdgeQueryFrame {
    fn parts(&self) -> [&[u8]; 4] { [&self.header, &self.query, &self.pair.pack, &self.pair.spr] }
}
fn edge_query_frame(pair: Arc<ArtifactPair>, query: Vec<u8>) -> Result<EdgeQueryFrame, AuthorityError> {
    let mut cursor = semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataCursor::new(&query);
    loop { match cursor.advance(&query) { Some(true) => break, Some(false) => {}, None => return Err(catalog("invalid edge query metadata")) } }
    let value = cursor.view(&query).ok_or_else(|| catalog("incomplete edge query metadata"))?;
    if value.pack_sha256 != &Sha256::digest(&pair.pack) || value.spr_sha256 != &Sha256::digest(&pair.spr) { return Err(catalog("edge query names a different candidate pair")); }
    let wire = semio_plugin_guest_contract::edge_query_wire::EdgeQueryWire { query: &query, pack: &pair.pack, spr: &pair.spr };
    let header = wire.header().ok_or_else(|| catalog("invalid edge query frame"))?;
    Ok(EdgeQueryFrame { header, query: query.into_boxed_slice(), pair })
}

/// 🧷️ Immutable identity of a candidate produced by this verified codec. It grants no authority.
pub struct PreparedEdgeBinding { parent: String, operation: String, generation: u64, pack: [u8; 32], spr: [u8; 32] }
impl PreparedEdgeBinding {
    /// 📍️ Borrows the candidate parent identity.
    pub fn parent(&self) -> &str { &self.parent }
    /// 🪪️ Borrows the proposed mutation identity.
    pub fn operation(&self) -> &str { &self.operation }
    /// 🔢️ Returns the checked expected actor generation.
    pub fn generation(&self) -> u64 { self.generation }
    /// 🧬️ Borrows the exact retained candidate Pack digest.
    pub fn pack_sha256(&self) -> &[u8; 32] { &self.pack }
    /// 📜️ Borrows the exact retained candidate SPR digest.
    pub fn spr_sha256(&self) -> &[u8; 32] { &self.spr }
}

/// 🪆️ Retains the exact applied candidate through a protected guest query. This is not a membership grant.
pub struct PreparedEdgeQuery {
    runtime: Arc<GuestRuntimes>, compiled: Arc<CompiledHandle>, frame: EdgeQueryFrame,
    actor: semio_plugin_host::RuntimeActorId, serial: u64, caps: GuestRelayOperationCaps, permit: GuestRelayQueryRecoveryPermit, binding: PreparedEdgeBinding,
}
impl VerifiedNativeArtifactCodec {
    /// 🧷️ Previews exact admitted parent envelopes through this verified replay codec and prepares its exact resulting pair for the protected edge job. The caller must retain and recheck the authenticated parent owner.
    pub async fn stage_protected_edge_query(&self, baseline: ArtifactPair, encoded_envelopes: &[u8], query: semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataRef<'_>, context: &OperationContext<'_>) -> Result<PreparedEdgeQuery, AuthorityError> {
        if !self.requires_protected_original_query() { return Err(catalog("artifact has no protected edge query")); }
        if !query.is_well_formed() || encoded_envelopes.is_empty() || u64::try_from(encoded_envelopes.len()).map_or(true, |length| length > context.limits().max_operation_bytes) { return Err(AuthorityError::ResourceLimit("edge preview input")); }
        semio_hub_artifact_authority::validate_pair_budget(&baseline, context.limits(), ArtifactValidationStage::Input)?;
        self.validate_pair(&baseline, ArtifactValidationStage::Input, context).await?;
        let candidate = Arc::new(self.replay_envelopes(baseline, encoded_envelopes, context).await?);
        semio_hub_artifact_authority::validate_pair_budget(&candidate, context.limits(), ArtifactValidationStage::Output)?;
        let pack_hash = Sha256::digest(&candidate.pack);
        let spr_hash = Sha256::digest(&candidate.spr);
        let expected = semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataRef { pack_sha256: &pack_hash, spr_sha256: &spr_hash, ..query };
        let query = semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataFrame::new(&expected).ok_or_else(|| catalog("invalid expected edge metadata"))?.as_bytes().to_vec();
        let binding = PreparedEdgeBinding { parent: expected.parent.to_owned(), operation: expected.operation.to_owned(), generation: expected.generation, pack: pack_hash, spr: spr_hash };
        let frame = edge_query_frame(candidate, query)?;
        let caps = policy()?;
        let request = query_request(caps, context)?;
        caps.admitted_request(request).map_err(catalog_error)?;
        self.guest.component.verified(context).await?;
        let compiled = self.guest.component.compiled(context).await?;
        let runtime = Arc::clone(&self.guest.component.runtime);
        if !matches!(runtime.as_ref(), GuestRuntimes::Owned(_)) { return Err(catalog("protected edge query requires the native owned guest")); }
        let plugin = self.guest.component.position.checked_add(1).and_then(|value| u16::try_from(value).ok()).ok_or(AuthorityError::ResourceLimit("native query plugin ordinal"))?;
        let serial = context.serial();
        let generation = u16::try_from(serial >> 32).ok().filter(|value| *value < (1 << 14)).ok_or(AuthorityError::ResourceLimit("native query actor ordinal"))?;
        let actor = semio_plugin_host::RuntimeActorId::new(plugin, 0, serial as u32, generation).await;
        let permit = reserve_query_capacity(context).await?;
        context.checkpoint()?;
        Ok(PreparedEdgeQuery { runtime, compiled, frame, actor, serial, caps, permit, binding })
    }
}
impl PreparedEdgeQuery {
    /// 🧷️ Borrows the exact candidate identity for the held parent owner.
    pub fn binding(&self) -> &PreparedEdgeBinding { &self.binding }
    /// ▶️ Runs the protected typed comparison and returns the same retained candidate; matching alone is not authorization.
    pub async fn run(self, context: &OperationContext<'_>, mut acquire: impl FnMut(&mut semio_framework_job::StepContext<'_>) -> Result<Option<Box<dyn semio_plugin_host::OriginalHostLease>>, semio_framework_job::OriginalTurnFailure> + Send + 'static) -> Result<(bool, Arc<ArtifactPair>), AuthorityError> {
        if context.serial() != self.serial { return Err(catalog("native edge query context changed")); }
        let request = query_request(self.caps, context)?;
        let candidate = Arc::clone(&self.frame.pair);
        let answer = interpret_off_worker(context, move |handle, progress, cancellation| {
            let settled = Arc::new(AtomicU64::new(0));
            handle.block_on(async {
                let mut heartbeat = tokio::time::interval(std::time::Duration::from_millis(25));
                heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                let mut published = 0;
                let run = async {
                    let parts = self.frame.parts();
                    let input = GuestRelayBytes::from_slices(&parts).ok_or_else(|| TurnFault::Host(PluginHostError::Plugin("invalid edge query input extent".into())))?;
                    let child = cancellation.clone();
                    let mut driver = self.caps.issue(request, semio_framework_job::default_now_us, Box::new(move || child.is_cancelled())).map_err(|error| TurnFault::Host(PluginHostError::NativeIo(error)))?;
                    driver.set_progress_observer(Arc::clone(&settled));
                    let mut call = GuestRelayOwnedQueryCall::new(driver, self.actor);
                    let output = call.run(&self.runtime, &self.compiled, LAYOUT_EDGE_QUERY_KIND, input, &mut acquire).await;
                    drop(acquire); drop(self.frame);
                    close_query_call(call, self.runtime, self.compiled, self.permit, &settled, output).await.map_err(TurnFault::Host)
                };
                tokio::pin!(run);
                loop { tokio::select! {
                    output = &mut run => break output,
                    _ = heartbeat.tick() => { let completed = settled.load(Ordering::Relaxed); if completed > published { progress(completed); published = completed; } }
                } }
            })
        }).await?;
        context.checkpoint()?;
        let output = answer.map_err(|error| AuthorityError::Codec { stage: ArtifactValidationStage::Output, message: bounded_message(error) })?;
        match output.as_slice() { [0] => Ok((false, candidate)), [1] => Ok((true, candidate)), _ => Err(catalog("invalid native edge query result")) }
    }
}

async fn reserve_query_capacity(context: &OperationContext<'_>) -> Result<GuestRelayQueryRecoveryPermit, AuthorityError> {
    loop {
        context.check_wait()?;
        if let Some(permit) = GuestRelayQueryRecoveryPermit::try_reserve() { return Ok(permit); }
        if GuestRelayQueryRecoveryPermit::counts().1 == GuestRelayQueryRecoveryPermit::capacity() {
            return Err(AuthorityError::ResourceLimit("native query recovery capacity"));
        }
        tokio::time::sleep(GUEST_CALL_CANCELLATION_POLL).await;
    }
}

fn query_request(caps: GuestRelayOperationCaps, context: &OperationContext<'_>) -> Result<GuestRelayOperationRequest, AuthorityError> {
    context.checkpoint()?;
    let maximum_elapsed_microseconds = context.deadline_ms()
        .map(|deadline| deadline.saturating_sub(context.now_ms()).saturating_mul(1000))
        .unwrap_or(caps.maximum_lifetime_microseconds)
        .min(caps.maximum_lifetime_microseconds);
    Ok(GuestRelayOperationRequest { work_units: GUEST_CODEC_BUDGET.fuel, maximum_elapsed_microseconds, retained: caps.operation })
}

impl PreparedOriginalQuery {
    /// ▶️ Runs on the native relay and returns the address after paid job and origin closure.
    pub async fn run(
        self,
        context: &OperationContext<'_>,
        mut acquire: impl FnMut(&mut semio_framework_job::StepContext<'_>) -> Result<Option<Box<dyn semio_plugin_host::OriginalHostLease>>, semio_framework_job::OriginalTurnFailure> + Send + 'static,
    ) -> Result<Option<directory::os_store::serialization::ArtifactOriginalQueryResult>, AuthorityError> {
        use directory::os_store::serialization::ArtifactOriginalQueryResult;
        use semio_plugin_host::OwnedOriginalQueryResult;
        if context.serial() != self.serial { return Err(catalog("native original query context changed")); }
        let request = query_request(self.caps, context)?;
        let answer = interpret_off_worker(context, move |handle, progress, cancellation| {
            let settled = Arc::new(AtomicU64::new(0));
            handle.block_on(async {
                let mut heartbeat = tokio::time::interval(std::time::Duration::from_millis(25));
                heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                let mut published = 0;
                let run = async {
                    let parts = self.frame.parts();
                    let input = GuestRelayBytes::from_slices(&parts)
                        .ok_or_else(|| TurnFault::Host(PluginHostError::Plugin("invalid original query input extent".into())))?;
                    let child = cancellation.clone();
                    let mut driver = self.caps.issue(request, semio_framework_job::default_now_us, Box::new(move || child.is_cancelled()))
                        .map_err(|error| TurnFault::Host(PluginHostError::NativeIo(error)))?;
                    driver.set_progress_observer(Arc::clone(&settled));
                    let mut call = GuestRelayOwnedQueryCall::new(driver, self.actor);
                    let output = call.run(&self.runtime, &self.compiled, LAYOUT_QUERY_KIND, input, &mut acquire).await;
                    drop(acquire);
                    drop(self.frame);
                    close_query_call(call, self.runtime, self.compiled, self.permit, &settled, output).await.map_err(TurnFault::Host)
                };
                tokio::pin!(run);
                loop {
                    tokio::select! {
                        output = &mut run => break output,
                        _ = heartbeat.tick() => {
                            let completed = settled.load(Ordering::Relaxed);
                            if completed > published {
                                progress(completed);
                                published = completed;
                            }
                        }
                    }
                }
            })
        }).await?;
        context.checkpoint()?;
        let output = answer.map_err(|error| AuthorityError::Codec { stage: ArtifactValidationStage::Output, message: bounded_message(error) })?;
        if output.len() > semio_plugin_guest_contract::original_query_wire::MAXIMUM_RESPONSE_BYTES {
            return Err(AuthorityError::ResourceLimit("native original query output bytes"));
        }
        let result = serde_json::from_slice::<OwnedOriginalQueryResult>(&output)
            .map_err(|error| AuthorityError::Codec { stage: ArtifactValidationStage::Output, message: bounded_message(error) })?;
        Ok(match result {
            OwnedOriginalQueryResult::Absent => None,
            OwnedOriginalQueryResult::Missing => Some(ArtifactOriginalQueryResult::Missing),
            OwnedOriginalQueryResult::Available { blake3 } => Some(ArtifactOriginalQueryResult::Available(blake3)),
        })
    }
}

async fn close_query_call(
    mut call: GuestRelayOwnedQueryCall,
    runtime: Arc<GuestRuntimes>,
    compiled: Arc<CompiledHandle>,
    permit: GuestRelayQueryRecoveryPermit,
    settled: &AtomicU64,
    outcome: Result<Vec<u8>, PluginHostError>,
) -> Result<Vec<u8>, PluginHostError> {
    let mut cleanup = None;
    let mut previous = settled.load(Ordering::Relaxed);
    let mut stalled = 0;
    let mut failed = false;
    while !call.terminal_is_empty() {
        match call.retire_refusal().await {
            Ok(Some(cause)) if cleanup.is_none() => cleanup = Some(cause),
            Err(error) => {
                cleanup = Some(error);
                break;
            }
            Ok(_) => {}
        }
        let status = call.close(&runtime, &compiled).await;
        if status == GuestRelayOperationStatus::Failed && failed { break; }
        failed = status == GuestRelayOperationStatus::Failed;
        let completed = settled.load(Ordering::Relaxed);
        if completed == previous {
            stalled += 1;
            if stalled == 64 { break; }
        } else {
            previous = completed;
            stalled = 0;
        }
        if status != GuestRelayOperationStatus::Complete { tokio::task::yield_now().await; }
    }
    if !call.terminal_is_empty() {
        permit.park(call, runtime, compiled);
        cleanup.get_or_insert_with(|| PluginHostError::Plugin("native original query cleanup stopped with its Source retained".into()));
    }
    match (outcome, cleanup) {
        (outcome, None) => outcome,
        (Ok(_), Some(cleanup)) => Err(cleanup),
        (Err(primary), Some(cleanup)) => Err(PluginHostError::WithCleanupFailure { primary: Box::new(primary), cleanup: Box::new(cleanup) }),
    }
}

#[cfg(test)]
#[test]
fn native_query_policy_reserves_cleanup() {
    let caps = policy().expect("native query relay cap is valid");
    let request = GuestRelayOperationRequest {
        work_units: GUEST_CODEC_BUDGET.fuel,
        maximum_elapsed_microseconds: caps.maximum_lifetime_microseconds,
        retained: caps.operation,
    };
    assert!(caps.admitted_request(request).is_ok());
}

#[cfg(test)]
#[test]
fn staged_edge_frame_binds_exact_candidate_pair() {
    use semio_plugin_guest_contract::edge_query_metadata::{EdgeQueryMetadataFrame, EdgeQueryMetadataRef};
    let pair = Arc::new(ArtifactPair { pack: vec![1, 2], spr: vec![3] });
    let pack = Sha256::digest(&pair.pack); let spr = Sha256::digest(&pair.spr);
    let expected = EdgeQueryMetadataRef { parent: "parent", owner: "", slot: "pages", entry: "page", child: "child", artifact: "drawing", kind: "s.draw.drawing", standard: "1", subset: "*", operation: "op", pack_sha256: &pack, spr_sha256: &spr, generation: 0, entry_index: 0 };
    let query = EdgeQueryMetadataFrame::new(&expected).unwrap().as_bytes().to_vec();
    let frame = edge_query_frame(Arc::clone(&pair), query.clone()).unwrap();
    assert!(Arc::ptr_eq(&frame.pair, &pair));
    assert!(edge_query_frame(Arc::new(ArtifactPair { pack: vec![1, 2], spr: vec![4] }), query).is_err());
}
