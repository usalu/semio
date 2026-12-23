//! 🔒️ Exact live socket evidence for a query over a verified active checkpoint pair.
use super::*;
use semio_hub_lag_rebootstrap::{RebootstrapContext, VerifiedActiveCheckpointPair};
use semio_plugin_guest_contract::original_query_wire::OriginalQueryWire;

/// 🔐️ A verified checkpoint pair and the live actor guard authorizing one query handoff.
pub(super) struct OriginalQueryEvidence {
    state: HubState,
    actor: String,
    expected: os_directory::ArtifactFrontier,
    guard: member_query::OwnedMemberQueryFrontierGuard,
    pair: VerifiedActiveCheckpointPair,
    link: String,
}

fn matches_selection(expected:&os_directory::ArtifactFrontier, selected:&semio_hub_lag_rebootstrap::CanonicalCheckpointPairSelection, current:&os_directory::PublishedArtifactCheckpoint)->bool {
    selected.scope==current.scope && selected.active_checkpoint_id==current.checkpoint_id
        && selected.descriptor_digest_v1==current.descriptor_digest_v1 && selected.baseline_frontier==*expected
        && selected.baseline_frontier==current.baseline_frontier && selected.pack==current.pack && selected.spr==current.spr
        && selected.aggregate_sha256==current.aggregate_sha256
}

impl OriginalQueryEvidence {
    /// 📥️ Rechecks socket authority after reading the canonical pair and admits only its exact baseline.
    pub(super) async fn acquire(state:&HubState, live:&std::sync::Arc<SocketLiveLeaseV1>, handle:&db::ArtifactHandle, expected:&os_directory::ArtifactFrontier, link:String, context:&RebootstrapContext<'_>, deadline:tokio::time::Instant)->Option<Self> {
        let first=member_query::MemberQueryFrontierGuard::acquire_capture(state,live,handle,expected,deadline).await?;
        let snapshot=first.snapshot().clone();
        let scope=first.scope().clone();
        drop(first);
        let pair=tokio::time::timeout_at(deadline,state.rebootstrap.active_pair(&scope,context)).await.ok()?.ok()?;
        let guard=member_query::OwnedMemberQueryFrontierGuard::acquire_capture(state,std::sync::Arc::downgrade(live),handle,expected,deadline).await?;
        if *guard.snapshot()!=snapshot || guard.scope()!=&scope {return None}
        let current=tokio::time::timeout_at(deadline,state.directory.get_active_artifact_checkpoint(&scope)).await.ok()?.ok()??;
        if !matches_selection(expected,&pair.selection,&current) || !guard.is_current(deadline).await {return None}
        let evidence=Self {state:state.clone(),actor:live.record.actor_id.clone(),expected:expected.clone(),guard,pair,link};
        evidence.wire().header()?;
        Some(evidence)
    }
    /// 🧾️ Borrows the exact verified pair without copying it or accepting caller-provided bytes.
    pub(super) fn wire(&self)->OriginalQueryWire<'_> {
        OriginalQueryWire {document:&self.guard.scope().document_id,link:&self.link,pack:&self.pair.pair().pack,spr:&self.pair.pair().spr}
    }
    /// 🎟️ Issues a short-lived handoff witness after rechecking the actor and active pair.
    pub(super) async fn refresh(&self,deadline:tokio::time::Instant)->Option<FreshQueryEvidence<'_>> {
        self.is_current(deadline).await.then_some(FreshQueryEvidence(self))
    }
    /// 🔄️ Rechecks the guarded actor and session before transferring the query to a guest.
    pub(super) async fn is_current(&self,deadline:tokio::time::Instant)->bool {
        if !self.guard.is_current(deadline).await {return false}
        let Ok(Ok(Some(current)))=tokio::time::timeout_at(deadline,self.state.directory.get_active_artifact_checkpoint(self.guard.scope())).await else {return false};
        matches_selection(&self.expected,&self.pair.selection,&current) && self.guard.is_current(deadline).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_pair_evidence_refuses_every_changed_binding() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let scope=DocumentScope::new("space","doc");
        let frontier=os_directory::ArtifactFrontier{document_id:"doc".into(),head_edit_ordinal:0,head_edit_id:String::new(),last_commit_seq:0,chain_hash:os_directory::ArtifactHash([0;32])};
        let blob=os_directory::PublishedArtifactBlob{sha256:os_directory::ArtifactHash([4;32]),byte_length:3};
        let selection=semio_hub_lag_rebootstrap::CanonicalCheckpointPairSelection{scope:scope.clone(),descriptor_digest_v1:os_directory::ArtifactHash([1;32]),active_checkpoint_id:os_directory::ArtifactHash([2;32]),baseline_frontier:frontier.clone(),pack:blob.clone(),spr:blob.clone(),aggregate_sha256:os_directory::ArtifactHash([3;32])};
        for row in fixture["cases"].as_array().unwrap() {
            let mut expected=frontier.clone();
            let mut current=os_directory::PublishedArtifactCheckpoint{scope:scope.clone(),checkpoint_id:selection.active_checkpoint_id,parent_checkpoint_id:None,descriptor_digest_v1:selection.descriptor_digest_v1,baseline_frontier:frontier.clone(),pack:blob.clone(),spr:blob.clone(),aggregate_sha256:selection.aggregate_sha256,published_at_ms:0};
            match row["change"].as_str().unwrap() {"none"=>{},"expected-head"=>expected.head_edit_ordinal=1,"scope"=>current.scope.document_id="other".into(),"checkpoint"=>current.checkpoint_id.0[0]^=1,"descriptor"=>current.descriptor_digest_v1.0[0]^=1,"baseline"=>current.baseline_frontier.chain_hash.0[0]^=1,"pack"=>current.pack.sha256.0[0]^=1,"spr"=>current.spr.byte_length+=1,"aggregate"=>current.aggregate_sha256.0[0]^=1,_=>panic!("fixture")};
            assert_eq!(matches_selection(&expected,&selection,&current),row["accepted"].as_bool().unwrap(),"{}",row["change"]);
        }
    }
}

impl semio_plugin_interpreter_imports::OriginalQueryActorAuthority for OriginalQueryEvidence {
    fn actor<'a>(&'a self, cx:&semio_framework_job::StepContext<'_>)->Result<&'a str,semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?;
        if !self.guard.socket_live() { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "original query socket is no longer live").into()); }
        Ok(&self.actor)
    }
}

/// 🎟️ Freshly rechecked evidence required for actor lease admission.
pub(super) struct FreshQueryEvidence<'e>(&'e OriginalQueryEvidence);

/// 🔗️ Keeps verified socket evidence borrowed until its Source-owned actor lease retires.
pub(super) struct GuardedQueryLease<'e> {
    evidence: &'e OriginalQueryEvidence,
    lease: Option<Box<dyn semio_plugin_interpreter_imports::OriginalHostLease>>,
}
impl<'e> GuardedQueryLease<'e> {
    /// 📥️ Admits the authenticated actor on the actual guest Source; blocked grants keep ownership unchanged.
    pub(super) fn admit(fresh:FreshQueryEvidence<'e>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<Self>,semio_framework_job::OriginalTurnFailure>{
        let evidence=fresh.0;
        let Some(lease)=semio_plugin_interpreter_imports::OriginalQueryHostLease::admit(evidence,cx)? else{return Ok(None)};
        Ok(Some(Self{evidence,lease:Some(lease)}))
    }
    /// 🧾️ Borrows the verified query frame only while this actor lease remains owned.
    pub(super) fn wire(&self)->Option<OriginalQueryWire<'_>>{self.lease.as_ref().map(|_|self.evidence.wire())}
    /// 🪪️ Borrows the actor only under the lease's same Source authority.
    pub(super) fn actor<'b>(&'b self,cx:&semio_framework_job::StepContext<'_>)->Option<Result<&'b str,semio_framework_job::OriginalTurnFailure>>{self.lease.as_ref().map(|lease|lease.actor(cx))}
    /// 🧹️ Retires the exact Source-owned lease before releasing its guarded evidence.
    pub(super) fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let Some(lease)=self.lease.as_mut() else{return Ok(true)};
        if !lease.close_step(cx)? {return Ok(false)}
        if !lease.terminal_is_empty(){return Ok(false)}
        self.lease.take();Ok(true)
    }
}
