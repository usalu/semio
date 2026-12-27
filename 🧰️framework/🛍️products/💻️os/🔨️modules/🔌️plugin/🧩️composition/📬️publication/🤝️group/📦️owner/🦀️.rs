use semio_framework_value::ErasedSnapshotRetirement as _;
use semio_plugin_decl_views::child_view::PreparedChildContentSlot;
use semio_plugin_decl_views::child_view::PreparedChildContentEntry;
use semio_plugin_decl_views::child_view::PreparedChildContentIdentity;
use semio_plugin_decl_emission::ChildEmit;
use std::sync::Arc;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_app::ArtifactApp;
use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
use semio_plugin_decl_views::child_view::{ChildContentRetainers, ChildContentView, MemberKey, MemberKeyRef};
use semio_plugin_child::{ChildMemberAdmission, ChildMemberRegistry};
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_decl_emission::Emit;
use semio_framework::{Fault, FaultFrom};
use std::mem::ManuallyDrop;
use store::{MemberFactory, SpaceMember};
use semio_plugin_decl_emission::child_emit_preparation::OwnedChildEmit;
use semio_plugin_composition_emission::metadata::private_child_metadata::{PrivateChildMemberMetadata, PrivatePublicationMetadata, PrivatePublicationMetadataIssuer, PrivatePublicationMetadataParts, PrivatePublicationMetadataSource};
use crate::group::private_publication_group::child::PrivateChildPublicationInput;
use crate::group::private_publication_group::{PrivateOwnedPublicationLane, child, owner};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value::{FactoryAuthority, RetirementDemand, ValueError};
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_framework_job::{Generation, OperationId, StepContext};
use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
use store::MemberOpenOperation;

#[doc(hidden)]
pub const PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN: usize = 1_024;

/// 🚫️ The typed refusal of a member publication; the shell words it by its code.
fn publication_refused(message: impl Into<String>) -> Fault {
    let message = message.into();
    match message.split_once("app.command.rejected: ") {
        Some((_, reasons)) => Fault::new(semio_framework::FaultOrigin::App, semio_framework::FaultCode::new("app.command.rejected"), reasons.to_string()),
        None => Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new("plugin.publication.refused"), message),
    }
}

#[doc(hidden)]
pub struct PrivateChildGroupSource {
    pub parent: store::MemberStoreOwnedBatch,
    pub parent_touched: bool,
    pub children: Vec<OwnedChildEmit>,
    pub transaction: Option<protocol::TransactionRef>,
    pub group_id: String,
    pub origins:Option<Vec<Option<std::collections::VecDeque<protocol::MutationOrigin>>>>,
}

#[derive(Clone,Copy)]
pub struct PrivateChildPreparedReceiptIdentity {
    pub index: usize,
    pub publication: usize,
    pub edit: (usize,usize),
    pub group: (usize,usize),
}

struct PrivateChildPreparedReceipt<'a> {
    pub index: usize,
    pub edit_id: &'a str,
    pub reference: &'a ArtifactRef,
    pub key: Option<MemberKeyRef<'a>>,
    pub group_id: &'a str,
}

enum ChildOpeningStep { Complete, Changed, Pending }

struct PrivateChildGroupRow<M: SpaceMember + MemberFactory> {
    pub input: PrivateChildPublicationInput,
    pub source: ManuallyDrop<Option<OwnedChildEmit>>,
    pub metadata: Option<PrivateChildMemberMetadata>,
    pub request: ManuallyDrop<Option<store::MemberOpenRequest>>,
    opening_source: ManuallyDrop<Option<store::MemberOpenSourceAdmission>>,
    pub open: ManuallyDrop<Option<M::Open>>,
    pub member: ManuallyDrop<Option<M>>,
    pub raw: ManuallyDrop<Option<ChildEmit>>,
    pub lane: Option<PrivateOwnedPublicationLane>,
    pub identity: Option<PreparedChildContentIdentity>,
    pub entry: Option<PreparedChildContentEntry>,
    pub slot: Option<PreparedChildContentSlot>,
    pub admission: Option<ChildMemberAdmission>,
    input_ready: bool,
    new_member: bool,
    genesis_identity: Option<(u64, [u8; 32])>,
    receipt_copied: bool,
    qualified_sources:Option<[(u64,usize,usize,usize);3]>,
}

impl<M: SpaceMember + MemberFactory> PrivateChildGroupRow<M> {
    pub fn new(source: OwnedChildEmit) -> Self {
        let new_member = source.metadata().is_some_and(|metadata| metadata.genesis.is_some());
        Self { input: PrivateChildPublicationInput::new(source), source: ManuallyDrop::new(None), metadata: None, request: ManuallyDrop::new(None), opening_source: ManuallyDrop::new(None), open: ManuallyDrop::new(None), member: ManuallyDrop::new(None), raw: ManuallyDrop::new(None), lane: None, identity: None, entry: None, slot: None, admission: None, input_ready: false, new_member, genesis_identity: None, receipt_copied: false,qualified_sources:None }
    }
    pub fn key(&self) -> MemberKeyRef<'_> {
        if let Some(parts) = self.metadata.as_ref().and_then(PrivateChildMemberMetadata::parts) { return parts.key.borrowed(); }
        let source = self.input.source().expect("private row retains its original child address");
        MemberKeyRef { owner: &source.owner, slot: &source.slot, child_id: &source.child_id }
    }
    pub fn member<'a>(&'a self, registry: &'a ChildMemberRegistry<M>) -> Result<&'a M, Fault> {
        if let Some(member) = self.member.as_ref() { return Ok(member); }
        registry.member(self.key()).map(|entry| &entry.member).ok_or_else(|| plugin_sdk_fault("private row lost its exact retained existing member"))
    }
    pub fn existing<'a>(&'a self, registry: &'a ChildMemberRegistry<M>) -> Option<&'a ArtifactRef> {
        (!self.new_member).then(|| registry.member(self.key()).map(|entry| &entry.reference)).flatten()
    }
    fn input_capacity(&self, registry: &ChildMemberRegistry<M>, parent_id: &str, dialect: &ArtifactDialect, actor: &str, transaction: Option<&protocol::TransactionRef>, group_id: &str) -> Result<usize, ValueError> {
        self.input.next_capacity_byte_demand(parent_id, dialect, self.existing(registry), actor, transaction, Some(group_id))
    }
    fn advance_input(&mut self, registry: &ChildMemberRegistry<M>, parent_id: &str, dialect: &ArtifactDialect, actor: &str, transaction: Option<&protocol::TransactionRef>, group_id: &str, operation: OperationId, generation: Generation, expires_at_us: u64, now_us: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        if self.input_ready { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.input.ready() {
            let Some(parts) = self.input.take_ready(grant) else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            *self.source = Some(parts.source); self.metadata = Some(parts.metadata); *self.request = parts.request; self.input_ready = true;
            return Ok(group_structural());
        }
        let key = self.input.source().map(|source| MemberKeyRef { owner: &source.owner, slot: &source.slot, child_id: &source.child_id }).expect("private input source remains retained");
        let existing = registry.member(key).map(|entry| &entry.reference);
        self.input.advance(parent_id, dialect, if self.new_member { None } else { existing }, actor, transaction, Some(group_id), M::OPEN_DECLARATIONS, operation, generation, expires_at_us, now_us, effect)
    }
    pub fn open_birth_demand(&self) -> Result<store::RetainedCloneBirthDemand, Fault> {
        self.request.as_ref().or_else(||self.opening_source.as_ref().and_then(|source|source.request())).map_or(Ok(store::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }), |request| M::open_birth_demand(request).map_err(|_| plugin_sdk_fault("private child factory refused its original request birth")))
    }
    fn advance_open(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<ChildOpeningStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        if !self.new_member || self.member.is_some() { return Ok(ChildOpeningStep::Complete); }
        if let Some(request)=self.request.take(){*self.opening_source=Some(store::MemberOpenSourceAdmission::new(request));return Ok(ChildOpeningStep::Changed)}
        let parent=cx.original_source_parent()?;
        if let Some(source)=self.opening_source.as_mut(){
            cx.with_retained_loan(grant,|same|M::begin_open(source,&mut self.open,same,parent))?;
            if source.terminal_is_empty(){drop(self.opening_source.take());return Ok(ChildOpeningStep::Changed)}
            return Ok(ChildOpeningStep::Pending);
        }
        let open = self.open.as_mut().ok_or_else(|| plugin_sdk_fault("private child opening lost its admitted owner"))?;
        if !open.terminal_is_empty() {
            let mut result=None;cx.with_retained_loan(grant,|same|{result=Some(open.step(same,grant)?);Ok(())})?;
            match result.expect("original private member turn retains its owning result") {
                store::MemberOpenStep::Pending(_) => return Ok(ChildOpeningStep::Pending),
                store::MemberOpenStep::Rejected(diagnostic) => return Err(store::os_store::member_open::member_admission_diagnostic(diagnostic).into()),
                store::MemberOpenStep::Ready(member) => { *self.member = Some(member); return Ok(ChildOpeningStep::Changed); }
            }
        }
        Ok(ChildOpeningStep::Pending)
    }
    fn retire_open(&mut self,cx:&mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<RetainedCloneStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let Some(open) = self.open.as_mut() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !open.terminal_is_empty() {
            let parent=cx.original_source_parent()?;let step=cx.with_retained_loan(grant,|same|open.close_step(parent,same))?;
            semio_framework_value::retained_clone::admit_retained_clone_close(grant, step, open.terminal_is_empty(), "private member open")?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        let bytes = open.terminal_drop_byte_demand().ok_or_else(|| input_owner_error("terminal private open lost its original frame demand"))?;
        if grant.maximum_depth == 0 { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "private open frame requires admitted depth").into()); }
        if grant.maximum_release_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.open.take();
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }))
    }
    fn original_qualified_sources(&self)->Result<[(u64,usize,usize,usize);3],Fault>{let authority=self.source.as_ref().and_then(OwnedChildEmit::authority).ok_or_else(||plugin_sdk_fault("existing child edit lost its original source custody"))?;Ok([authority.parent_source_identity().ok_or_else(||plugin_sdk_fault("qualified parent source is closing"))?,authority.command_source_identity().ok_or_else(||plugin_sdk_fault("qualified original command source is closing"))?,authority.child_source_identity().ok_or_else(||plugin_sdk_fault("qualified original child source is closing"))?])}
    fn make_lane(&mut self, registry: &ChildMemberRegistry<M>, operation: OperationId, grant: RetainedCloneGrant) -> Result<bool, Fault> {
        if self.lane.is_some() || self.genesis_identity.is_some() { return Ok(true); }
        if grant.maximum_items == 0 { return Ok(false); }
        if !self.new_member&&self.qualified_sources!=Some(self.original_qualified_sources()?){return Err(plugin_sdk_fault("qualified original source issuer or projection changed before submission"))}
        let (expected_generation,current_revision)=self.member(registry)?.one_item_publication_identity();
        if self.new_member {
            if let Some(raw) = self.source.as_mut().and_then(OwnedChildEmit::take_empty_genesis) {
                *self.raw = Some(raw);
                let parts = self.metadata.as_mut().and_then(PrivateChildMemberMetadata::parts_mut).expect("private genesis retains prebuilt metadata");
                self.identity = Some(std::mem::replace(&mut parts.prepared_identity, PreparedChildContentIdentity { key: MemberKey { owner: String::new(), slot: String::new(), child_id: String::new() }, reference: ArtifactRef { artifact_id: String::new(), dialect: ArtifactDialect { artifact_kind: String::new(), standard: String::new(), subset: String::new() } } }));
                self.genesis_identity = Some((expected_generation, current_revision));
                return Ok(false);
            }
        }
        let expected_revision=if self.new_member{current_revision}else{let stamp=self.source.as_ref().and_then(OwnedChildEmit::authority).and_then(|authority|authority.stamp()).ok_or_else(||plugin_sdk_fault("existing child edit requires its retained original command authority"))?;if *stamp.child_revision()!=current_revision{return Err(plugin_sdk_fault("qualified child revision changed before original source submission"))}*stamp.child_revision()};
        let (raw, mutations) = self.source.as_mut().and_then(OwnedChildEmit::take_parts).ok_or_else(|| plugin_sdk_fault("private child lane requires its original typed source"))?;
        *self.raw = Some(raw);
        let parts = self.metadata.as_mut().and_then(PrivateChildMemberMetadata::parts_mut).expect("private lane retains prebuilt publication metadata");
        self.identity = Some(std::mem::replace(&mut parts.prepared_identity, PreparedChildContentIdentity { key: MemberKey { owner: String::new(), slot: String::new(), child_id: String::new() }, reference: ArtifactRef { artifact_id: String::new(), dialect: ArtifactDialect { artifact_kind: String::new(), standard: String::new(), subset: String::new() } } }));
        self.lane = Some(PrivateOwnedPublicationLane::new(store::MemberStoreOwnedBatchRequest { operation, expected_generation, expected_revision, actor: std::mem::take(&mut parts.publication_actor), group_id: parts.group_id.take(), transaction: parts.transaction.take(), mutations }));
        Ok(false)
    }
    fn advance_lane(&mut self, registry: &mut ChildMemberRegistry<M>, visibility: &Arc<vcs::ArtifactGroupVisibility>, body: usize, grant: store::os_store::one_item::ArtifactStoreOneItemGrant, receiving: &mut store::MemberNativeDecodeControl<'_>) -> Result<(bool, RetainedCloneProgress), Fault> {
        let key = self.metadata.as_ref().and_then(PrivateChildMemberMetadata::parts).expect("private lane retains its exact member key").key.borrowed();
        let member = if let Some(member) = self.member.as_mut() { member } else { &mut registry.member_mut(key).ok_or_else(|| plugin_sdk_fault("private lane lost its original member"))?.member };
        let lane = self.lane.as_mut().expect("private lane is admitted before preparation");
        if lane.staged() { return Ok((true, Default::default())); }
        if lane.prepared_for_staging() && !self.receipt_copied { return Ok((false, Default::default())); }
        let step = lane.advance(member, visibility, body, grant, receiving).map_err(|error|if matches!(error,store::VcsError::HistoryFull{..}){error.into_fault()}else{publication_refused(error.to_string())})?;
        Ok((false, step.ownership_progress()))
    }
    pub fn requires_native_source_close(&self)->bool{self.lane.as_ref().is_some_and(|lane|lane.requires_native_source_close())}
    pub fn terminal_is_empty(&self) -> bool { self.input.terminal_is_empty() && self.source.is_none() && self.metadata.is_none() && self.request.is_none() && self.opening_source.is_none() && self.open.is_none() && self.member.is_none() && self.raw.is_none() && self.lane.is_none() && self.identity.is_none() && self.entry.is_none() && self.slot.is_none() && self.admission.is_none() }
    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        use semio_framework_value::RetirementDemand;
        let release = |release_bytes| RetirementDemand { release_bytes, depth: 1, ..Default::default() };
        let mut demand = if !self.input.terminal_is_empty() { self.input.retirement_demands(body)? }
        else if let Some(request) = self.request.as_ref() { RetirementDemand { copy_bytes: request.next_copy_byte_demand()?, capacity_bytes: request.next_capacity_byte_demand(body)?, release_bytes: request.next_release_byte_demand()?, depth: request.next_depth_demand()? } }
        else if let Some(source)=self.opening_source.as_ref(){source.retirement_demands(body)?}
        else if let Some(open) = self.open.as_ref() { if open.terminal_is_empty() { release(open.terminal_drop_byte_demand().ok_or_else(|| input_owner_error("terminal open lost original frame"))?) } else { RetirementDemand { copy_bytes: open.next_copy_byte_demand()?, capacity_bytes: open.next_capacity_byte_demand(body)?, release_bytes: open.next_release_byte_demand()?, depth: open.next_depth_demand()? } } }
        else if self.admission.is_some() { release(0) }
        else if let Some(entry) = self.entry.as_ref() { release(entry.next_close_byte_demand()) }
        else if self.slot.is_some() { release(ChildContentView::prepared_entry_release_bytes()) }
        else if let Some(lane) = self.lane.as_ref() { lane.retirement_demands(body)? }
        else if let Some(source) = self.source.as_ref() { source.retirement_demands(body)? }
        else if let Some(member) = self.member.as_ref() { if member.close_owned_terminal_is_empty() { release(member.member_frame_bytes()) } else { member.close_owned_demands(body)? } }
        else if let Some(raw) = self.raw.as_ref() { raw.retirement_demands()? }
        else if self.identity.is_some() { release(0) }
        else if let Some(metadata) = self.metadata.as_ref() { release(metadata.next_close_byte_demand()) }
        else { return Ok(Default::default()); };
        demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "private row owner depth overflow"))?;
        Ok(demand)
    }
    pub fn close(&mut self, registry: &mut ChildMemberRegistry<M>,cx:&mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<RetainedCloneStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let empty = RetainedCloneProgress::default();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(empty)); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
        if grant.maximum_depth < demand.depth { return Err(plugin_sdk_fault("private row close exceeds admitted owner depth").into()); }
        if grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes { return Ok(RetainedCloneStep::Progress(empty)); }
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        if !self.input.terminal_is_empty() { return self.input.close_granted(cx, child).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from); }
        if let Some(request) = self.request.as_mut() {
            if request.terminal_is_empty() { self.request.take(); return Ok(group_structural()); }
            let step = request.close_step(child).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            semio_framework_value::retained_clone::admit_retained_clone_close(child, step, request.terminal_is_empty(), "private row request").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(source)=self.opening_source.as_mut(){if source.terminal_is_empty(){drop(self.opening_source.take());return Ok(group_structural())}let parent=cx.original_source_parent()?;let step=cx.with_retained_loan(child,|same|source.close_step(parent,same))?;return Ok(RetainedCloneStep::Progress(step.progress()))}
        if self.open.is_some() { return self.retire_open(cx,child).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from); }
        if self.admission.is_some() { registry.cancel_admission(self.admission.as_ref().unwrap()); self.admission.take(); return Ok(group_structural()); }
        if self.entry.is_some() || self.slot.is_some() { return Err(plugin_sdk_fault("private row must reclaim original prepared entry through its retained future view").into()); }
        if let Some(lane) = self.lane.as_mut() {
            let key = self.metadata.as_ref().and_then(PrivateChildMemberMetadata::parts).unwrap().key.borrowed();
            let member = if let Some(member) = self.member.as_mut() { member } else { &mut registry.member_mut(key).ok_or_else(|| plugin_sdk_fault("private cancellation lost exact member owner"))?.member };
            let lane_grant=if lane.requires_native_source_close(){RetainedCloneGrant{maximum_depth:child.maximum_depth,..grant}}else{child};
            let step = lane.close_step(member,cx,lane_grant).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            semio_framework_value::retained_clone::admit_retained_clone_close(lane_grant, step, lane.terminal_is_empty(), "private row publication lane").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            if lane.terminal_is_empty() { self.lane = None; }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(source) = self.source.as_mut() {
            let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx, child, |effect| source.close_step(effect)).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            semio_framework_value::retained_clone::admit_retained_clone_close(child, step, source.terminal_is_empty(), "private row source").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            if source.terminal_is_empty() { self.source.take(); }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(member) = self.member.as_mut() {
            if !member.close_owned_terminal_is_empty() {
                let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx, child, |effect| semio_plugin_ownership::bounded_ownership::plugin_settle_value(member.close_owned_step(effect))).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
                semio_framework_value::retained_clone::admit_retained_clone_close(child, step, member.close_owned_terminal_is_empty(), "private row member").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            let bytes = member.member_frame_bytes();
            self.member.take();
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..empty }));
        }
        if let Some(raw) = self.raw.as_mut() { let step = raw.close_one(child).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?; let step = semio_framework_value::retained_clone::admit_retained_clone_close(child, step, raw.terminal_is_empty(), "private row original child").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?; if raw.terminal_is_empty() { self.raw.take(); } return Ok(RetainedCloneStep::Progress(step.progress())); }
        if self.identity.is_some() { self.metadata.as_mut().and_then(PrivateChildMemberMetadata::parts_mut).unwrap().prepared_identity = self.identity.take().unwrap(); return Ok(group_structural()); }
        if let Some(metadata) = self.metadata.as_mut() { let step = metadata.close_granted(child).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?; if metadata.terminal_is_empty() { self.metadata = None; } return Ok(RetainedCloneStep::Progress(step.progress())); }
        Ok(RetainedCloneStep::Complete(empty))
    }
}

fn input_owner_error(message: &str) -> ValueError { ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated, message) }
fn group_structural() -> RetainedCloneStep { RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }) }

impl<M: SpaceMember + MemberFactory> Drop for PrivateChildGroupRow<M> { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "private child row retains all original and prepared owners until bounded terminal close"); } }

#[doc(hidden)]
pub struct PrivateChildPublicationGroup<M: SpaceMember + MemberFactory> {
    pub parent_source: ManuallyDrop<Option<store::MemberStoreOwnedBatch>>,
    pub parent_touched: bool,
    parent_identity: Option<(u64, [u8; 32])>,
    qualified_cursor:usize,
    pending_failure:ManuallyDrop<Option<super::failure::OriginalMemberPublicationFailure>>,
    failure_close:semio_framework_value::retained_clone::RetainedCloneClose,
    pub sources: ManuallyDrop<Option<std::collections::VecDeque<OwnedChildEmit>>>,
    origins:ManuallyDrop<Option<Vec<Option<std::collections::VecDeque<protocol::MutationOrigin>>>>>,
    origins_retirement:semio_framework_value::retained_clone::RetainedCloneClose,
    original_metadata: Option<PrivatePublicationMetadata>,
    pub parent_issuer: PrivatePublicationMetadataIssuer,
    pub parent_metadata: Option<PrivatePublicationMetadata>,
    parent_lane: Option<PrivateOwnedPublicationLane>,
    parent_receipt_copied: bool,
    pub rows: ManuallyDrop<[Option<Box<PrivateChildGroupRow<M>>>; PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN]>,
    pub count: usize,
    pub input_cursor: usize,
    open_cursor: usize,
    lane_cursor: usize,
    entry_cursor: usize,
    graph_cursor: usize,
    visibility_owner: Option<vcs::ArtifactGroupVisibilityOwner>,
    pub visibility: Option<Arc<vcs::ArtifactGroupVisibility>>,
    visibility_retirement: Option<FactoryAuthority>,
    pub graph: Option<store::GroupOwnsPreparation>,
    parent_read: ManuallyDrop<Option<store::os_store::snapshot_read::ErasedSnapshotRead>>,
    projection_cursor: usize,
    projection_row: usize,
    projection_matched: bool,
    pub projection_ready: bool,
    pub future: ManuallyDrop<Option<ChildContentView>>,
    pub displaced: ManuallyDrop<[Option<ChildContentView>; PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN]>,
    pub committed: bool,
    pub closing: bool,
    pub complete: bool,
}

impl<M: SpaceMember + MemberFactory> PrivateChildPublicationGroup<M> {
    pub fn parent_touched(&self) -> bool { self.parent_touched }
    /// 🪆️ Each member's share of this committed group: its address, the content it was born from when the group created
    /// it, and whether the group gave it an edit of its own.
    pub fn member_shares(&self) -> Vec<(protocol::MemberEvent, bool)> {
        self.rows[..self.count].iter().flatten().map(|row| {
            let key = row.key();
            let genesis = if row.new_member { row.raw.as_ref().and_then(|raw| raw.genesis.as_ref()).map(|genesis| genesis.initial_pack.clone()) } else { None };
            (protocol::MemberEvent { owner: key.owner.to_string(), slot: key.slot.to_string(), child_id: key.child_id.to_string(), genesis, ..Default::default() }, row.lane.is_some())
        }).collect()
    }
    /// 📨️ The parent's publication of this group, to announce over its backbone once the group committed.
    pub fn parent_publication_mut(&mut self) -> Option<&mut (dyn store::os_store::one_item_publication::ErasedMemberStoreOneItemPublication + 'static)> { self.parent_lane.as_mut()?.publication_mut() }


    pub fn frame_birth_bytes() -> usize { size_of::<Self>() }
    pub fn row_birth_bytes() -> usize { size_of::<PrivateChildGroupRow<M>>() }
    /// 📦️ Moves exact source backing and original transaction owners into one inline private group.
    pub fn try_new(source: PrivateChildGroupSource) -> Result<Self, PrivateChildGroupSource> {
        if source.children.is_empty() || source.children.len() > PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN||source.origins.as_ref().is_some_and(|rows|rows.len()!=source.children.len()+1) { return Err(source); }
        let count = source.children.len();
        Ok(Self { parent_source: ManuallyDrop::new(Some(source.parent)), parent_touched: source.parent_touched, parent_identity: None, qualified_cursor:0, pending_failure:ManuallyDrop::new(None),failure_close:Default::default(), sources: ManuallyDrop::new(Some(source.children.into())), original_metadata: Some(PrivatePublicationMetadata::from_parts(PrivatePublicationMetadataParts { actor: Default::default(), transaction: source.transaction, group_id: Some(source.group_id) })), parent_issuer: PrivatePublicationMetadataIssuer::new(), parent_metadata: None, parent_lane: None, parent_receipt_copied: false, rows: ManuallyDrop::new(std::array::from_fn(|_| None)), count, input_cursor: 0, open_cursor: 0, lane_cursor: 0, entry_cursor: 0, graph_cursor: 0, visibility_owner: None, visibility: None, visibility_retirement: None, graph: None, parent_read: ManuallyDrop::new(None), projection_cursor: 0, projection_row: 0, projection_matched: false, projection_ready: false, future: ManuallyDrop::new(None), displaced: ManuallyDrop::new(std::array::from_fn(|_| None)), committed: false, closing: false, complete: false,origins:ManuallyDrop::new(source.origins),origins_retirement:Default::default() })
    }
    pub fn transaction(&self) -> Option<&protocol::TransactionRef> { self.original_metadata.as_ref().and_then(PrivatePublicationMetadata::parts).and_then(|parts| parts.transaction.as_ref()) }
    pub fn group_id(&self) -> &str { self.original_metadata.as_ref().and_then(PrivatePublicationMetadata::parts).and_then(|parts| parts.group_id.as_deref()).expect("private group retains its original common identity") }
    pub fn prepared_publication(&self, index: usize) -> Option<&dyn store::os_store::one_item_publication::ErasedMemberStoreOneItemPublication> {
        if self.closing || self.committed { return None; }
        if index == 0 { return self.parent_lane.as_ref()?.prepared_publication(); }
        self.rows.get(index.checked_sub(1)?)?.as_ref()?.lane.as_ref()?.prepared_publication()
    }
    /// 🧾️ Borrows the exact original prepared edit before its candidate moves into final staging.
    pub fn prepared_operation_schema_parts(&self, index: usize, operation_index: usize) -> Option<(&str, &str)> {
        self.prepared_publication(index)?.prepared_operation_schema_parts(operation_index)
    }
    pub fn prepared_operation_wire_source(&self, index: usize, inverse: bool, operation_index: usize) -> Option<store::ArtifactPreparedOperationSource<'_>> {
        self.prepared_publication(index)?.prepared_operation_wire_source(inverse, operation_index)
    }

    fn prepared_receipt<'a>(&'a self, index: usize, parent_reference: &'a ArtifactRef, registry: &'a ChildMemberRegistry<M>) -> Option<PrivateChildPreparedReceipt<'a>> {
        if self.closing || self.committed { return None; }
        let group_id = self.group_id();
        if index == 0 {
            if !self.parent_touched || self.parent_receipt_copied { return None; }
            return Some(PrivateChildPreparedReceipt { index, edit_id: self.parent_lane.as_ref()?.prepared_edit_id()?, reference: parent_reference, key: None, group_id });
        }
        let row = self.rows.get(index.checked_sub(1)?)?.as_ref()?;
        if row.receipt_copied { return None; }
        let parts = row.metadata.as_ref()?.parts()?;
        let reference = row.raw.as_ref().and_then(|raw| raw.genesis.as_ref()).map(|genesis| &genesis.reference).or_else(|| row.existing(registry))?;
        Some(PrivateChildPreparedReceipt { index, edit_id: row.lane.as_ref()?.prepared_edit_id()?, reference, key: Some(parts.key.borrowed()), group_id })
    }
    /// 🧿️ Borrows the actual prepared child artifact identity without constructing a parent reference.
    pub fn prepared_child_artifact_id<'a>(&'a self, index: usize, registry: &'a ChildMemberRegistry<M>) -> Option<&'a str> {
        if self.closing || self.committed || index == 0 { return None; }
        self.prepared_publication(index)?;
        let row = self.rows.get(index - 1)?.as_ref()?;
        if row.receipt_copied { return None; }
        let reference = row.raw.as_ref().and_then(|raw| raw.genesis.as_ref()).map(|genesis| &genesis.reference).or_else(||row.existing(registry))?;
        Some(reference.artifact_id.as_str())
    }

    /// 🪪️ Seals the exact original publication and edit addresses for bounded acknowledgment.
    pub fn prepared_receipt_identity(&self, index: usize) -> Option<PrivateChildPreparedReceiptIdentity> {
        let publication = self.prepared_publication(index)?;
        let edit = publication.prepared_edit_id()?;
        if index == 0 && (!self.parent_touched || self.parent_receipt_copied) { return None; }
        if index > 0 && self.rows.get(index - 1)?.as_ref()?.receipt_copied { return None; }
        let group = self.group_id();
        Some(PrivateChildPreparedReceiptIdentity { index, publication: publication as *const dyn store::os_store::one_item_publication::ErasedMemberStoreOneItemPublication as *const () as usize, edit: (edit.as_ptr() as usize, edit.len()), group: (group.as_ptr() as usize, group.len()) })
    }

    /// 🔐️ Acknowledges only the still-retained exact original addresses without comparing copied strings.
    pub fn acknowledge_prepared_receipt_identity(&mut self, identity: PrivateChildPreparedReceiptIdentity, grant: RetainedCloneGrant) -> bool {
        if grant.maximum_items == 0 { return false; }
        let Some(current) = self.prepared_receipt_identity(identity.index) else { return false; };
        if current.publication != identity.publication || current.edit != identity.edit || current.group != identity.group { return false; }
        if identity.index == 0 { self.parent_receipt_copied = true; }
        else { self.rows[identity.index - 1].as_mut().unwrap().receipt_copied = true; }
        true
    }

    /// ✅️ Records one receipt's completed bounded copy while its original edit identity is still retained.
    fn acknowledge_prepared_receipt(&mut self, index: usize, edit_id: &str, grant: RetainedCloneGrant) -> bool {
        if self.closing || self.committed || grant.maximum_items == 0 { return false; }
        if index == 0 {
            if !self.parent_touched || self.parent_receipt_copied || self.parent_lane.as_ref().and_then(PrivateOwnedPublicationLane::prepared_edit_id) != Some(edit_id) { return false; }
            self.parent_receipt_copied = true;
            return true;
        }
        let Some(row) = index.checked_sub(1).and_then(|index| self.rows.get_mut(index)).and_then(Option::as_mut) else { return false; };
        if row.receipt_copied || row.lane.as_ref().and_then(PrivateOwnedPublicationLane::prepared_edit_id) != Some(edit_id) { return false; }
        row.receipt_copied = true;
        true
    }
    pub fn child_count(&self) -> usize { self.count }
    /// 🌱️ Identifies a verified untouched genesis after its original row has been admitted.
    pub fn genesis_only(&self, index: usize) -> bool { index > 0 && self.rows.get(index - 1).and_then(Option::as_ref).is_some_and(|row| row.genesis_identity.is_some()) }
    /// 🧾️ Counts actual child edits after every row has entered publication.
    pub fn child_edit_count(&self) -> usize { self.rows[..self.count].iter().flatten().filter(|row| row.genesis_identity.is_none()).count() }
    fn parent_reference(&self) -> Option<&ArtifactRef> { self.rows.first()?.as_ref()?.metadata.as_ref()?.parts().map(|parts| &parts.registry_owner.parent) }
    pub fn inputs_ready(&self) -> bool { self.input_cursor == self.count && self.parent_metadata.is_some() }
    pub fn openings_ready(&self) -> bool { self.open_cursor == self.count }
    pub fn publications_ready(&self) -> bool { self.lane_cursor == self.count && (!self.parent_touched || self.parent_lane.as_ref().is_some_and(PrivateOwnedPublicationLane::staged)) }
    pub fn entries_ready(&self) -> bool { self.entry_cursor == self.count }
    pub fn projection_ready(&self) -> bool { self.projection_ready }
    pub fn committed(&self) -> bool { self.committed }
    /// 🧮️ Queries only the next full metadata or separately allocated row frame.
    pub fn next_input_capacity_byte_demand(&self, registry: &ChildMemberRegistry<M>, parent_id: &str, dialect: &ArtifactDialect, actor: &semio_framework_value::SharedUtf8) -> Result<usize, ValueError> {
        if self.parent_metadata.is_none() { return Ok(self.parent_issuer.next_capacity_byte_demand(PrivatePublicationMetadataSource { actor, transaction: self.transaction(), group_id: Some(self.group_id()) }).unwrap_or(0)); }
        if self.input_cursor == self.count { return Ok(0); }
        self.rows[self.input_cursor].as_ref().map_or(Ok(Self::row_birth_bytes()), |row| row.input_capacity(registry, parent_id, dialect, actor.as_str(), self.transaction(), self.group_id()))
    }
    /// 🧵️ Advances one funded parent field, row frame, or original child input phase.
    pub fn advance_inputs(&mut self, registry: &ChildMemberRegistry<M>, parent_id: &str, dialect: &ArtifactDialect, actor: &semio_framework_value::SharedUtf8, operation: OperationId, generation: Generation, expires_at_us: u64, now_us: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = group_grant(effect.grant());
        if self.closing || grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.parent_metadata.is_none() {
            if self.parent_issuer.ready() { self.parent_metadata = self.parent_issuer.take_ready(grant)?; return Ok(group_structural()); }
            let transaction = self.original_metadata.as_ref().and_then(PrivatePublicationMetadata::parts).and_then(|parts| parts.transaction.as_ref());
            let group_id = self.original_metadata.as_ref().and_then(PrivatePublicationMetadata::parts).and_then(|parts| parts.group_id.as_deref()).unwrap();
            return self.parent_issuer.advance(PrivatePublicationMetadataSource { actor, transaction, group_id: Some(group_id) }, effect);
        }
        if self.input_cursor == self.count { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.rows[self.input_cursor].is_none() {
            let bytes = Self::row_birth_bytes();
            if grant.maximum_capacity_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let source = self.sources.as_mut().unwrap().pop_front().expect("fixed group retains every original child source");
            self.rows[self.input_cursor] = Some(Box::new(PrivateChildGroupRow::new(source)));
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: bytes, ..Default::default() }));
        }
        let transaction = self.original_metadata.as_ref().and_then(PrivatePublicationMetadata::parts).and_then(|parts| parts.transaction.as_ref());
        let group_id = self.original_metadata.as_ref().and_then(PrivatePublicationMetadata::parts).and_then(|parts| parts.group_id.as_deref()).unwrap();
        let row = self.rows[self.input_cursor].as_mut().unwrap();
        let step = row.advance_input(registry, parent_id, dialect, actor.as_str(), transaction, group_id, operation, generation, expires_at_us, now_us, effect)?;
        if row.input_ready { self.input_cursor += 1; }
        Ok(step)
    }
    pub fn next_open_birth_demand(&self) -> Result<store::RetainedCloneBirthDemand, Fault> {
        let Some(row) = self.rows.get(self.open_cursor).and_then(Option::as_ref) else { return Ok(store::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }); };
        let mut birth = row.open_birth_demand()?;
        if row.request.is_some()||row.opening_source.is_some() { birth.depth = birth.depth.checked_add(2).ok_or_else(|| plugin_sdk_fault("original open birth row/group depth overflow"))?; }
        Ok(birth)
    }
    /// 🚪️ Drives only the exact funded factory selected by the retained original request.
    pub fn advance_openings(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<RetainedCloneStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let grant = grant.restricted_by(cx.retained_grant());
        if self.closing || grant.maximum_items == 0 || !self.inputs_ready() { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.open_cursor == self.count { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let row = self.rows[self.open_cursor].as_mut().unwrap();
        if row.member.is_some() && row.open.is_some() {
            if grant.maximum_depth < 2 { return Err(plugin_sdk_fault("original open close requires its row and group depth").into()) }
            return row.retire_open(cx,RetainedCloneGrant { maximum_depth: grant.maximum_depth - 2, ..group_grant(grant) }).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from);
        }
        let birth = row.open_birth_demand()?;
        let depth = birth.depth.checked_add(2).ok_or_else(|| plugin_sdk_fault("original open birth row/group depth overflow"))?;
        if grant.maximum_depth < depth { return Err(plugin_sdk_fault("original open birth exceeds supplied row/group depth").into()); }
        if grant.maximum_capacity_bytes < birth.capacity_bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
        match row.advance_open(cx, RetainedCloneGrant { maximum_depth: grant.maximum_depth - 2, ..grant })? {
            ChildOpeningStep::Complete => { self.open_cursor += 1; Ok(group_structural()) },
            ChildOpeningStep::Changed => Ok(group_structural()),
            ChildOpeningStep::Pending => Ok(RetainedCloneStep::Progress(Default::default())),
        }
    }
    pub fn next_open_retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let Some(row) = self.rows.get(self.open_cursor).and_then(Option::as_ref).filter(|row| row.member.is_some()) else { return Ok(Default::default()) };
        let Some(open) = row.open.as_ref() else { return Ok(Default::default()) };
        let mut demand = if open.terminal_is_empty() {
            RetirementDemand { release_bytes: open.terminal_drop_byte_demand().ok_or_else(|| input_owner_error("terminal original open frame is undeclared"))?, depth: 1, ..Default::default() }
        } else {
            RetirementDemand { copy_bytes: open.next_copy_byte_demand()?, capacity_bytes: open.next_capacity_byte_demand(body)?, release_bytes: open.next_release_byte_demand()?, depth: open.next_depth_demand()?, ..Default::default() }
        };
        demand.depth = demand.depth.checked_add(2).ok_or_else(|| input_owner_error("original open row/group depth overflow"))?;
        Ok(demand)
    }
    fn visibility_birth_bytes() -> usize { vcs::ArtifactGroupVisibilityOwner::allocation_bytes() }
    pub fn next_publication_capacity_byte_demand(&self, parent: &impl SpaceMember, registry: &ChildMemberRegistry<M>) -> Result<usize, Fault> {
        if self.visibility.is_none() { return Ok(Self::visibility_birth_bytes()); }
        if let Some(lane) = self.parent_lane.as_ref().filter(|lane| !lane.staged()) { return lane.next_capacity_byte_demand(parent).map_err(publication_refused); }
        if self.lane_cursor == self.count { return Ok(0); }
        let row = self.rows[self.lane_cursor].as_ref().unwrap();
        row.lane.as_ref().map_or(Ok(0), |lane| lane.next_capacity_byte_demand(row.member(registry)?).map_err(publication_refused))
    }
    /// 🪜️ Retains parent and child typed lanes under one pending common visibility owner.
    pub fn advance_publications(&mut self, parent: &mut impl SpaceMember, registry: &mut ChildMemberRegistry<M>, operation: OperationId, body: usize, grant: RetainedCloneGrant, receiving: &mut store::MemberNativeDecodeControl<'_>) -> Result<RetainedCloneStep, Fault> {
        let grant = group_grant(grant);
        if self.closing || grant.maximum_items == 0 || !self.openings_ready() { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.parent_identity.is_none(){let copied=2*size_of::<(u64,[u8;32])>();if grant.maximum_copy_bytes<copied{return Ok(RetainedCloneStep::Progress(Default::default()))}self.parent_identity=Some(parent.one_item_publication_identity());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()}))}
        if self.parent_identity!=Some(parent.one_item_publication_identity()){return Err(plugin_sdk_fault("qualified parent changed before private child publication").into())}
        if self.qualified_cursor<self.count{let copied=64+2*size_of::<Option<[(u64,usize,usize,usize);3]>>()+2*size_of::<usize>();if grant.maximum_copy_bytes<copied{return Ok(RetainedCloneStep::Progress(Default::default()))}let row=self.rows[self.qualified_cursor].as_mut().ok_or_else(||plugin_sdk_fault("qualified child row lost its original source"))?;if !row.new_member{let stamp=row.source.as_ref().and_then(OwnedChildEmit::authority).and_then(|authority|authority.stamp()).ok_or_else(||plugin_sdk_fault("existing child edit requires its retained original command authority"))?;if !super::qualified_heads::qualified_heads_current(stamp.parent_revision(),stamp.child_revision(),&self.parent_identity.unwrap().1,&row.member(registry)?.one_item_publication_identity().1){return Err(plugin_sdk_fault("qualified original parent or child revision became stale").into())}let sources=row.original_qualified_sources()?;if row.qualified_sources.is_some_and(|actual|actual!=sources){return Err(plugin_sdk_fault("qualified original parent command or child source changed").into())}row.qualified_sources=Some(sources);}self.qualified_cursor+=1;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()}))}
        if self.visibility.is_none() {
            let bytes = Self::visibility_birth_bytes();
            if grant.maximum_capacity_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let owner = vcs::ArtifactGroupVisibilityOwner::new(); self.visibility = Some(owner.view()); self.visibility_owner = Some(owner);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: bytes, ..Default::default() }));
        }
        if self.parent_touched && self.parent_lane.is_none() {
            let (expected_generation, expected_revision) = parent.one_item_publication_identity();
            let parts = self.parent_metadata.as_mut().and_then(PrivatePublicationMetadata::parts_mut).expect("group retains prebuilt parent metadata");
            self.parent_lane = Some(PrivateOwnedPublicationLane::new(store::MemberStoreOwnedBatchRequest { operation, expected_generation, expected_revision, actor: std::mem::take(&mut parts.actor), group_id: parts.group_id.take(), transaction: parts.transaction.take(), mutations: self.parent_source.take().unwrap() }));
            return Ok(group_structural());
        }
        let item = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: grant.maximum_copy_bytes, maximum_capacity_bytes: grant.maximum_capacity_bytes, maximum_release_bytes: grant.maximum_release_bytes, maximum_depth: grant.maximum_depth };
        let visibility = self.visibility.as_ref().unwrap();
        if let Some(parent_lane) = self.parent_lane.as_mut() {
            if let Some(origins)=self.origins.as_mut(){if let Some(progress)=parent_lane.advance_original_origins(&mut origins[0],grant).map_err(|error|error.into_fault())?{return Ok(RetainedCloneStep::Progress(progress))}}
            if parent_lane.prepared_for_staging() && !self.parent_receipt_copied { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !parent_lane.staged() { let step = parent_lane.advance(parent, visibility, body, item, receiving).map_err(|error|if matches!(error,store::VcsError::HistoryFull{..}){error.into_fault()}else{publication_refused(error.to_string())})?; return Ok(RetainedCloneStep::Progress(step.ownership_progress())); }
        }
        if self.lane_cursor == self.count { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let row = self.rows[self.lane_cursor].as_mut().unwrap();
        if !row.make_lane(registry, operation, grant)? { return Ok(group_structural()); }
        if row.genesis_identity.is_some() { self.lane_cursor += 1; return Ok(group_structural()); }
        if let Some(origins)=self.origins.as_mut(){if let Some(progress)=row.lane.as_mut().unwrap().advance_original_origins(&mut origins[self.lane_cursor+1],grant).map_err(|error|error.into_fault())?{return Ok(RetainedCloneStep::Progress(progress))}}
        let (staged, progress) = row.advance_lane(registry, visibility, body, item, receiving)?;
        if staged { self.lane_cursor += 1; return Ok(group_structural()); }
        Ok(RetainedCloneStep::Progress(progress))
    }

    fn next_projection_capacity_byte_demand(&self) -> usize { if self.parent_touched && self.parent_read.is_none() && !self.projection_ready { store::os_store::snapshot_read::ErasedSnapshotRead::LEASE_ALLOCATION_BYTES } else { 0 } }
    fn next_projection_release_byte_demand(&self) -> usize { if self.parent_read.is_some() && self.projection_row == self.count { store::os_store::snapshot_read::ErasedSnapshotRead::LEASE_ALLOCATION_BYTES } else { 0 } }
    /// 🔎️ Checks one exact local-child and target tuple against the staged parent before returning its private lease.
    pub fn advance_projection(&mut self, parent: &impl SpaceMember, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, Fault> {
        let grant = group_grant(grant);
        if self.closing || grant.maximum_items == 0 || !self.publications_ready() { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.projection_ready { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let visibility = self.visibility.as_ref().unwrap();
        if !self.parent_touched && self.parent_identity != Some(parent.one_item_publication_identity()) { return Err(plugin_sdk_fault("untouched parent authority changed during private child projection")); }
        if self.parent_touched && self.parent_read.is_none() {
            let publication = self.parent_lane.as_mut().unwrap().publication_mut().unwrap();
            let bytes = store::os_store::snapshot_read::ErasedSnapshotRead::LEASE_ALLOCATION_BYTES;
            if grant.maximum_capacity_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let Some((_, _, read, progress)) = parent.snapshot_read_erased_for_publication(publication, visibility, store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: grant.maximum_copy_bytes, maximum_capacity_bytes: grant.maximum_capacity_bytes, maximum_release_bytes: grant.maximum_release_bytes, maximum_depth: grant.maximum_depth }).map_err(|error| plugin_sdk_fault(error.into_message()))? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            *self.parent_read = Some(read);
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if self.projection_row == self.count {
            if !self.parent_touched { self.projection_ready = true; return Ok(group_structural()); }
            let publication = self.parent_lane.as_mut().unwrap().publication_mut().unwrap();
            let bytes = store::os_store::snapshot_read::ErasedSnapshotRead::LEASE_ALLOCATION_BYTES;
            if grant.maximum_release_bytes < bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let read = self.parent_read.take().unwrap();
            match parent.return_prepared_snapshot_read_erased(publication, visibility, read, store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: grant.maximum_copy_bytes, maximum_capacity_bytes: grant.maximum_capacity_bytes, maximum_release_bytes: grant.maximum_release_bytes, maximum_depth: grant.maximum_depth }) {
                Ok(step) => { self.projection_ready = true; return Ok(step); }
                Err((error, original)) => { *self.parent_read = Some(original); return Err(plugin_sdk_fault(error.to_string())); }
            }
        }
        let projection = if self.parent_touched { parent.child_restore_projection_for_read(self.parent_read.as_ref().unwrap()) } else { parent.child_restore_projection() }.map_err(|error| plugin_sdk_fault(error.to_string()))?;
        let row = self.rows[self.projection_row].as_ref().unwrap();
        let identity = row.identity.as_ref().expect("private projection retains its exact prebuilt identity until entry handoff");
        if let Some((slot, fields)) = projection.get(self.projection_cursor) {
            if slot == identity.key.slot && fields.child_id == identity.key.child_id {
                if self.projection_matched || fields.artifact_id != identity.reference.artifact_id || fields.artifact_kind != identity.reference.dialect.artifact_kind || fields.standard != identity.reference.dialect.standard || fields.subset != identity.reference.dialect.subset { return Err(plugin_sdk_fault("staged parent has a duplicate or different exact child target")); }
                self.projection_matched = true;
            }
            self.projection_cursor += 1;
            return Ok(group_structural());
        }
        if !self.projection_matched || !identity.key.owner.is_empty() { return Err(plugin_sdk_fault("staged parent does not declare its original local child identity")); }
        self.projection_row += 1; self.projection_cursor = 0; self.projection_matched = false;
        Ok(group_structural())
    }
    fn next_entry_capacity_byte_demand(&self) -> usize {
        if self.entry_cursor == self.count || self.future.is_none() { return 0; }
        let row = self.rows[self.entry_cursor].as_ref().unwrap();
        if row.entry.is_none() { store::os_store::snapshot_read::ErasedSnapshotRead::LEASE_ALLOCATION_BYTES } else { ChildContentView::prepared_entry_birth_bytes() }
    }
    /// 🪞️ Prebuilds one candidate lease, fixed registry slot, or immutable view insertion before publication.
    pub fn advance_entries(&mut self, registry: &mut ChildMemberRegistry<M>, live: &ChildContentView, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, Fault> {
        let grant = group_grant(grant);
        if self.closing || grant.maximum_items == 0 || !self.projection_ready { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.entries_ready() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.future.is_none() { *self.future = Some(ChildContentView::clone(live)); return Ok(group_structural()); }
        let row = self.rows[self.entry_cursor].as_mut().unwrap();
        let item = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: grant.maximum_copy_bytes, maximum_capacity_bytes: grant.maximum_capacity_bytes, maximum_release_bytes: grant.maximum_release_bytes, maximum_depth: grant.maximum_depth };
        if row.entry.is_none() {
            let key = row.metadata.as_ref().and_then(PrivateChildMemberMetadata::parts).unwrap().key.borrowed();
            let member = row.member.as_ref().or_else(|| registry.member(key).map(|entry| &entry.member)).ok_or_else(|| plugin_sdk_fault("prepared view requires its original member"))?;
            let prepared = if row.genesis_identity.is_some() {
                let owner = &row.metadata.as_ref().and_then(PrivateChildMemberMetadata::parts).unwrap().registry_owner;
                PreparedChildContentEntry::prepare_genesis(&mut row.identity, member, (&owner.parent.artifact_id, &owner.slot, &owner.child_id), self.visibility.as_ref().unwrap(), item)
            } else {
                PreparedChildContentEntry::prepare(&mut row.identity, member, row.lane.as_mut().unwrap().publication_mut().unwrap(), self.visibility.as_ref().unwrap(), item)
            };
            let Some((entry, progress)) = prepared.map_err(|error| plugin_sdk_fault(error.into_message()))? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            row.entry = Some(entry);
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if row.new_member && row.admission.is_none() {
            row.admission = Some(registry.admit_identity(row.key())?);
            return Ok(group_structural());
        }
        if let Some((next, slot, progress)) = self.future.as_ref().unwrap().insert_prepared_entry(row.entry.as_mut().unwrap(), item).map_err(|error| plugin_sdk_fault(error.into_message()))? {
            self.displaced[self.entry_cursor] = self.future.take(); *self.future = Some(next); row.slot = Some(slot); row.entry = None; self.entry_cursor += 1;
            return Ok(RetainedCloneStep::Progress(progress));
        }
        Ok(RetainedCloneStep::Progress(Default::default()))
    }
    fn next_displaced_view_release_byte_demand(&self) -> usize { self.displaced.iter().flatten().next().map_or(0, ChildContentView::prepared_structure_close_byte_demand) }
    /// 🪵️ Retires one intermediate frontier against the two known immutable owners without live recapture.
    pub fn close_displaced_view_step(&mut self, live: &ChildContentView, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, Fault> {
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let Some(at) = self.displaced.iter().position(Option::is_some) else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let (head, others) = self.displaced.split_at_mut(at + 1);
        let view = head[at].as_mut().unwrap();
        let future = self.future.as_ref().unwrap_or(live);
        let retained = view.prepared_structure_retainer([live, future].into_iter().chain(others.iter().flatten())).ok_or_else(|| plugin_sdk_fault("private intermediate view lacks its exact known frontier retainer"))?;
        let step = view.close_prepared_structure_step(retained, store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: grant.maximum_copy_bytes, maximum_capacity_bytes: grant.maximum_capacity_bytes, maximum_release_bytes: grant.maximum_release_bytes, maximum_depth: grant.maximum_depth })?;
        if view.root.is_none() { head[at] = None; }
        Ok(step)
    }
    fn graph_edge<'a>(&'a self, index: usize, registry: &'a ChildMemberRegistry<M>) -> Result<(&'a str, &'a str, &'a str), Fault> {
        let row = self.rows[index].as_ref().unwrap();
        let parts = row.metadata.as_ref().and_then(PrivateChildMemberMetadata::parts).unwrap();
        let target = if let Some(genesis) = row.raw.as_ref().and_then(|raw| raw.genesis.as_ref()) { &genesis.reference } else { &registry.member(parts.key.borrowed()).ok_or_else(|| plugin_sdk_fault("private graph lost its original existing target"))?.reference };
        Ok((&parts.registry_owner.parent.artifact_id, &parts.registry_owner.slot, &target.artifact_id))
    }
    pub fn next_graph_demands(&self, graph: &store::os_store::composition_coordinator::CompositionGraph, registry: &ChildMemberRegistry<M>) -> Result<RetirementDemand, Fault> {
        let Some(preparation) = self.graph.as_ref() else { return Ok(RetirementDemand { copy_bytes: size_of::<store::GroupOwnsPreparation>(), capacity_bytes: 0, release_bytes: 0, depth: 1 }); };
        if self.graph_cursor < self.count { let (parent, slot, child) = self.graph_edge(self.graph_cursor, registry)?; return preparation.next_edge_demands(graph, parent, slot, child).map_err(|_| plugin_sdk_fault("private graph rejected its exact edge authority")); }
        Ok(preparation.next_preparation_demands(graph))
    }
    /// 🌳️ Builds one sorted ownership row or ancestor hop with separate source-word and backing grants.
    pub fn advance_graph(&mut self, graph: &mut store::os_store::composition_coordinator::CompositionGraph, registry: &ChildMemberRegistry<M>, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, Fault> {
        let idle=RetainedCloneProgress::default();
        if self.closing || grant.maximum_items == 0 || !self.entries_ready() || self.displaced.iter().any(Option::is_some) { return Ok(RetainedCloneStep::Progress(idle)); }
        let demand=self.next_graph_demands(graph,registry)?;
        if grant.maximum_copy_bytes<demand.copy_bytes || grant.maximum_capacity_bytes<demand.capacity_bytes || grant.maximum_depth<demand.depth { return Ok(RetainedCloneStep::Progress(idle)); }
        if self.graph.is_none() { self.graph=Some(graph.begin_owns_group(self.visibility.as_ref().unwrap(),self.count).map_err(|_|plugin_sdk_fault("private graph group refused its pending visibility"))?); }
        else {
            let item=store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items:1, maximum_copy_bytes:grant.maximum_copy_bytes, maximum_capacity_bytes:grant.maximum_capacity_bytes, maximum_release_bytes:grant.maximum_release_bytes, maximum_depth:grant.maximum_depth };
            let step=if self.graph_cursor<self.count {
                let row=self.rows[self.graph_cursor].as_ref().unwrap();let parts=row.metadata.as_ref().and_then(PrivateChildMemberMetadata::parts).unwrap();
                let target=if let Some(genesis)=row.raw.as_ref().and_then(|raw|raw.genesis.as_ref()){&genesis.reference}else{&registry.member(parts.key.borrowed()).ok_or_else(||plugin_sdk_fault("private graph retains its original existing target"))?.reference};
                graph.prepare_owns_group_edge(self.graph.as_mut().unwrap(),&parts.registry_owner.parent.artifact_id,&parts.registry_owner.slot,&target.artifact_id,item).map_err(|_|plugin_sdk_fault("private graph refused its declared owner edge"))?
            } else { graph.seal_owns_group(self.graph.as_mut().unwrap(),item).map_err(|_|plugin_sdk_fault("private graph refused its prebuilt ownership root"))? };
            if matches!(step,store::GroupOwnsStep::Blocked){return Ok(RetainedCloneStep::Progress(idle));}
            if matches!(step,store::GroupOwnsStep::EdgePrepared){self.graph_cursor+=1;}
        }
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:demand.capacity_bytes,..idle }))
    }
    pub fn ready(&self, graph: &store::os_store::composition_coordinator::CompositionGraph) -> bool { !self.closing && !self.committed && self.count <= PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN && self.publications_ready() && self.projection_ready && self.entries_ready() && self.displaced.iter().all(Option::is_none) && self.graph.as_ref().is_some_and(|preparation| graph.owns_group_ready(preparation)) }
    /// 🔓️ Transfers at most sixty-five already staged roots and their prebuilt view before any host output.
    pub fn commit(&mut self, parent: &mut impl SpaceMember, registry: &mut ChildMemberRegistry<M>, graph: &mut store::os_store::composition_coordinator::CompositionGraph, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<Option<ChildContentView>, Fault> {
        if !grant.permits_one() || grant.maximum_capacity_bytes < 4096 || !self.ready(graph) { return Ok(None); }
        if !self.parent_touched && self.parent_identity != Some(parent.one_item_publication_identity()) { return Err(plugin_sdk_fault("untouched parent authority changed before private child decision")); }
        for row in self.rows[..self.count].iter().flatten() {
            if let Some(identity) = row.genesis_identity {
                if row.member(registry)?.one_item_publication_identity() != identity { return Err(plugin_sdk_fault("untouched genesis authority changed before private child decision")); }
            }
        }
        let visibility = self.visibility.as_ref().unwrap();
        if !self.visibility_owner.as_mut().unwrap().commit() { return Err(plugin_sdk_fault("private group lost its single common decision authority")); }
        let item = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: grant.maximum_copy_bytes, maximum_capacity_bytes: grant.maximum_capacity_bytes, maximum_release_bytes: grant.maximum_release_bytes, maximum_depth: grant.maximum_depth };
        if let Some(lane) = self.parent_lane.as_mut() { lane.adopt(parent, visibility, item).map_err(plugin_sdk_fault)?; }
        for row in self.rows[..self.count].iter_mut().flatten() {
            let key = row.metadata.as_ref().and_then(PrivateChildMemberMetadata::parts).unwrap().key.borrowed();
            let member = if let Some(member) = row.member.as_mut() { member } else { &mut registry.member_mut(key).expect("prepared existing member remains owned throughout the decision").member };
            if let Some(lane) = row.lane.as_mut() { lane.adopt(member, visibility, item).map_err(plugin_sdk_fault)?; }
            if row.new_member {
                let raw = row.raw.as_mut().unwrap();
                let reference = group_take_reference(&mut raw.genesis.as_mut().unwrap().reference);
                let parts = row.metadata.as_mut().and_then(PrivateChildMemberMetadata::parts_mut).unwrap();
                let owner = store::OwnerRef { parent: group_take_reference(&mut parts.registry_owner.parent), slot: std::mem::take(&mut parts.registry_owner.slot), child_id: std::mem::take(&mut parts.registry_owner.child_id) };
                registry.insert_admitted(row.admission.take().unwrap(), reference, owner, row.member.take().unwrap());
            }
            row.slot.take();
        }
        graph.commit_owns_group(self.graph.as_mut().unwrap()).map_err(|_| plugin_sdk_fault("private common decision lost its prepared graph root"))?;
        self.committed = true;
        Ok(self.future.take())
    }
    /// 📏️ Exposes the entire next close allocation, preserving each original owner on undergrant.
    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.origins.is_some()||!self.origins_retirement.is_empty(){return self.origins_retirement.next_owner_demands::<Vec<Option<std::collections::VecDeque<protocol::MutationOrigin>>>>(self.origins.is_some(),&None,body)}
        use semio_framework_value::RetirementDemand;
        let release = |release_bytes| RetirementDemand { release_bytes, depth: 1, ..Default::default() };
        let nested = |mut demand: RetirementDemand| -> Result<RetirementDemand, ValueError> { demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "private group owner depth overflow"))?; Ok(demand) };
        if self.parent_read.is_some() { return nested(store::os_store::snapshot_read::ErasedSnapshotRead::prepared_return_demands()); }
        if let Some(view) = self.displaced.iter().flatten().next() { return nested(RetirementDemand { release_bytes: view.prepared_structure_close_byte_demand(), depth: view.prepared_structure_close_depth_demand(), ..Default::default() }); }
        if let Some(future) = self.future.as_ref() {
            if let Some(row) = self.rows[..self.count].iter().flatten().find(|row| row.entry.is_some() || row.slot.is_some()) {
                if row.slot.is_some() { return nested(RetirementDemand { release_bytes: ChildContentView::prepared_entry_release_bytes(), depth: 3, ..Default::default() }); }
                let entry = row.entry.as_ref().unwrap();
                return if entry.terminal_is_empty() { nested(RetirementDemand { depth: 1, ..Default::default() }) } else { nested(nested(row.entry.as_ref().unwrap().retirement_demands())?) };
            }
            return nested(RetirementDemand { release_bytes: future.prepared_structure_close_byte_demand(), depth: future.prepared_structure_close_depth_demand(), ..Default::default() });
        }
        if let Some(lane) = self.parent_lane.as_ref() { return nested(lane.retirement_demands(body)?); }
        if let Some(row) = self.rows[..self.count].iter().flatten().next() { return if row.terminal_is_empty() { nested(release(Self::row_birth_bytes())) } else { nested(row.retirement_demands(body)?) }; }
        if let Some(batch) = self.parent_source.as_ref() { return nested(batch.next_demands(body)?); }
        if let Some(sources) = self.sources.as_ref() {
            if let Some(source) = sources.front() { return nested(nested(source.retirement_demands(body)?)?); }
            return nested(release(std::alloc::Layout::array::<OwnedChildEmit>(sources.capacity()).map_err(|_| input_owner_error("private source deque backing layout overflow"))?.size()));
        }
        if let Some(graph) = self.graph.as_ref() { return nested(RetirementDemand { copy_bytes: graph.next_close_copy_byte_demand(), capacity_bytes: graph.next_close_capacity_byte_demand(body), release_bytes: graph.next_close_release_byte_demand(), depth: graph.next_close_depth_demand() }); }
        if let Some(metadata) = self.parent_metadata.as_ref() { return nested(release(metadata.next_close_byte_demand())); }
        if !self.parent_issuer.terminal_is_empty() { return nested(RetirementDemand { release_bytes: self.parent_issuer.next_close_byte_demand(), depth: 2, ..Default::default() }); }
        if let Some(metadata) = self.original_metadata.as_ref() { return nested(release(metadata.next_close_byte_demand())); }
        if let Some(authority) = self.visibility_retirement.as_ref() {
            if !authority.terminal_is_empty() { return nested(authority.demands(body)?); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<FactoryAuthority>>(), depth: 1, ..Default::default() });
        }
        let visibility_header = if self.visibility.is_some() { size_of::<Option<Arc<vcs::ArtifactGroupVisibility>>>() }
            else if self.visibility_owner.is_some() { size_of::<Option<vcs::ArtifactGroupVisibilityOwner>>() } else { 0 };
        if visibility_header != 0 {
            return Ok(RetirementDemand { copy_bytes: visibility_header + size_of::<Option<FactoryAuthority>>(), depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { depth: usize::from(!self.complete), ..Default::default() })
    }
    /// ♻️ Returns private reads before staged abort and preserves each independently granted original owner.
    pub fn close_step(&mut self, parent: &mut impl SpaceMember, registry: &mut ChildMemberRegistry<M>, graph: &mut store::os_store::composition_coordinator::CompositionGraph, live: &ChildContentView,cx:&mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<RetainedCloneStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        if self.origins.is_some()||!self.origins_retirement.is_empty(){let body=grant.maximum_copy_bytes;let d=self.origins_retirement.next_owner_demands::<Vec<Option<std::collections::VecDeque<protocol::MutationOrigin>>>>(self.origins.is_some(),&None,body)?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok(RetainedCloneStep::Progress(Default::default()))}let step=semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx,grant,|effect|{if self.origins_retirement.is_empty(){Ok::<_,ValueError>(self.origins_retirement.begin_granted(&mut self.origins,effect).result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))}else{crate::poll_step(self.origins_retirement.select(body)?.step(effect)).map_err(semio_plugin_ownership::bounded_ownership::plugin_failure_error)}})?;return Ok(RetainedCloneStep::Progress(step.progress()))}
        let grant = group_grant(grant);
        let empty = RetainedCloneProgress::default();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(empty)); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
        if grant.maximum_depth < demand.depth { return Err(plugin_sdk_fault("private group close exceeds admitted owner depth").into()); }
        if grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes { return Ok(RetainedCloneStep::Progress(empty)); }
        self.closing = true;
        if !self.committed { if let Some(owner) = self.visibility_owner.as_mut() { owner.abort(); } }
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        let item = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: child.maximum_items, maximum_copy_bytes: child.maximum_copy_bytes, maximum_capacity_bytes: child.maximum_capacity_bytes, maximum_release_bytes: child.maximum_release_bytes, maximum_depth: child.maximum_depth };
        if self.pending_failure.is_some()||!self.failure_close.is_empty(){let progress=match cx.with_original_effect(grant,|cx,effect|cx.with_native_retirement(|original|{original.charge(demand.capacity_bytes)?;if let Some(step)=self.failure_close.begin_granted(&mut self.pending_failure,effect).result?{return Ok(step)}crate::poll_step(self.failure_close.step_granted(grant.maximum_copy_bytes,effect)).map_err(semio_plugin_ownership::bounded_ownership::plugin_failure_error)}))?{Some((result,performed))=>{cx.consume_work(performed);result?},None=>RetainedCloneStep::Progress(Default::default())};return Ok(RetainedCloneStep::Progress(progress.progress()))}
        if let Some(read) = self.parent_read.take() {
            match parent.return_prepared_snapshot_read_erased(self.parent_lane.as_mut().unwrap().publication_mut().unwrap(), self.visibility.as_ref().unwrap(), read, item) {
                Ok(step) => return Ok(step),
                Err((error, original)) => { *self.parent_read = Some(original); return Err(plugin_sdk_fault(error.to_string()).into()); }
            }
        }
        if self.displaced.iter().any(Option::is_some) { return self.close_displaced_view_step(live, child).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into); }
        if self.future.is_some() {
            if let Some(row) = self.rows[..self.count].iter_mut().flatten().find(|row| row.entry.is_some() || row.slot.is_some()) {
                if let Some(slot) = row.slot.as_mut() {
                    if let Some((entry, step)) = self.future.as_mut().unwrap().take_prepared_entry(slot, item)? { row.entry = Some(entry); row.slot = None; return Ok(RetainedCloneStep::Progress(step.progress())); }
                    return Ok(RetainedCloneStep::Progress(empty));
                }
                let key = row.metadata.as_ref().and_then(PrivateChildMemberMetadata::parts).unwrap().key.borrowed();
                let member = row.member.as_ref().or_else(|| registry.member(key).map(|entry| &entry.member)).ok_or_else(|| plugin_sdk_fault("private entry cancellation lost exact original member"))?;
                let entry = row.entry.as_mut().unwrap();
                if entry.terminal_is_empty() { row.entry = None; return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() })); }
                let entry_item = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_depth: item.maximum_depth - 1, ..item };
                let step = if row.genesis_identity.is_some() { entry.close_genesis_step(member, self.visibility.as_ref().unwrap(), entry_item)? } else { entry.close_step(member, row.lane.as_mut().unwrap().publication_mut().unwrap(), self.visibility.as_ref().unwrap(), entry_item)? };
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            let future = self.future.as_mut().unwrap();
            let step = future.close_prepared_structure_step(live, item)?;
            if future.root.is_none() { self.future.take(); }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(lane) = self.parent_lane.as_mut() {
            let lane_grant=if lane.requires_native_source_close(){RetainedCloneGrant{maximum_depth:child.maximum_depth,..grant}}else{child};
            let step = lane.close_step(parent,cx,lane_grant).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            semio_framework_value::retained_clone::admit_retained_clone_close(lane_grant, step, lane.terminal_is_empty(), "private parent lane").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            if lane.terminal_is_empty() { self.parent_lane = None; }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(index) = self.rows[..self.count].iter().position(Option::is_some) {
            let row = self.rows[index].as_mut().unwrap();
            if !row.terminal_is_empty() { let row_grant=if row.requires_native_source_close(){RetainedCloneGrant{maximum_depth:child.maximum_depth,..grant}}else{child};return row.close(registry,cx,row_grant); }
            self.rows[index].take();
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: Self::row_birth_bytes(), ..empty }));
        }
        if let Some(batch) = self.parent_source.as_mut() {
            let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx, child, |effect| batch.close_granted(effect)).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            semio_framework_value::retained_clone::admit_retained_clone_close(child, step, batch.terminal_is_empty(), "private group parent batch").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            if batch.terminal_is_empty() { self.parent_source.take(); }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(sources) = self.sources.as_mut() {
            if let Some(source) = sources.front_mut() {
                let source_grant = RetainedCloneGrant { maximum_depth: child.maximum_depth - 1, ..child };
                let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx, source_grant, |effect| source.close_step(effect)).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
                semio_framework_value::retained_clone::admit_retained_clone_close(source_grant, step, source.terminal_is_empty(), "private group deque source").map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
                if source.terminal_is_empty() { sources.pop_front(); }
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            let bytes = std::alloc::Layout::array::<OwnedChildEmit>(sources.capacity()).map_err(|_| plugin_sdk_fault("private source deque layout overflow"))?.size();
            self.sources.take();
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..empty }));
        }
        if let Some(preparation) = self.graph.as_mut() { let step = graph.close_owns_group(preparation, child); if preparation.terminal_is_empty() { self.graph = None; } return Ok(RetainedCloneStep::Progress(step.progress())); }
        if let Some(metadata) = self.parent_metadata.as_mut() { let step = metadata.close_granted(child).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?; if metadata.terminal_is_empty() { self.parent_metadata = None; } return Ok(RetainedCloneStep::Progress(step.progress())); }
        if !self.parent_issuer.terminal_is_empty() { return self.parent_issuer.close_granted(child).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from); }
        if let Some(metadata) = self.original_metadata.as_mut() { let step = metadata.close_granted(child).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?; if metadata.terminal_is_empty() { self.original_metadata = None; } return Ok(RetainedCloneStep::Progress(step.progress())); }
        if let Some(authority) = self.visibility_retirement.as_mut() {
            if !authority.terminal_is_empty() {
                let body = child.maximum_copy_bytes;
                let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(cx, child, |effect| crate::poll_step(authority.step(body, effect)))?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            self.visibility_retirement = None;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..empty }));
        }
        if let Some(authority) = self.visibility.take().map(|view| FactoryAuthority::new(view))
            .or_else(|| self.visibility_owner.take().map(vcs::ArtifactGroupVisibilityOwner::into_retirement)) {
            self.visibility_retirement = Some(authority);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..empty }));
        }
        self.complete = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, ..empty }))
    }
    pub fn requires_native_source_close(&self)->bool{self.parent_lane.as_ref().is_some_and(|lane|lane.requires_native_source_close())||self.rows.iter().flatten().any(|row|row.requires_native_source_close())}
    pub fn terminal_is_empty(&self) -> bool { self.complete && self.origins.is_none()&&self.origins_retirement.is_empty() && self.parent_source.is_none() && self.sources.is_none() && self.original_metadata.is_none() && self.parent_metadata.is_none() && self.parent_lane.is_none() && self.parent_issuer.terminal_is_empty() && self.rows.iter().all(Option::is_none) && self.graph.is_none() && self.parent_read.is_none() && self.future.is_none() && self.displaced.iter().all(Option::is_none) && self.visibility.is_none() && self.visibility_owner.is_none() && self.visibility_retirement.is_none() }
}

fn group_grant(grant: RetainedCloneGrant) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: grant.maximum_items.min(1), ..grant } }
fn group_take_reference(value: &mut ArtifactRef) -> ArtifactRef { ArtifactRef { artifact_id: std::mem::take(&mut value.artifact_id), dialect: ArtifactDialect { artifact_kind: std::mem::take(&mut value.dialect.artifact_kind), standard: std::mem::take(&mut value.dialect.standard), subset: std::mem::take(&mut value.dialect.subset) } } }

impl<M: SpaceMember + MemberFactory> Drop for PrivateChildPublicationGroup<M> { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "private child group retains original sources and staged authorities until bounded terminal close"); } }
