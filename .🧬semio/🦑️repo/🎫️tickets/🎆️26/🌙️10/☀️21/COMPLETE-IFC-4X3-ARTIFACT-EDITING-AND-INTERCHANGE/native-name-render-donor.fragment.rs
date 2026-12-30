// Ticket-only contract sketch. These private types are proposed and do not yet exist.
// An implementation must not expose constructors to event/request callers.
struct RenderDonor {
    owner: NativeCloseKey,
    document_revision: [u8; 32],
    selection_epoch: SelectionEpoch,
    target: BoundedSemanticTarget,
    preimage: BoundedPreimage,
    node: UnresolvedRenderedNode,
    window: OwnedWindowIdentity,
    locale: Locale,
    retirement: OriginalRetirementAuthority,
}
struct PendingPublication { donor: RenderDonor, reconcile_generation: u64 }
struct AcceptedPublication { donor: RenderDonor, reconcile_generation: u64, revision: UiRevision, node: ResolvedOwnedNode }
struct ActivatedPublication { donor: RenderDonor, revision: UiRevision, node: ResolvedOwnedNode }

// MountedReconcileGrant, replacing the tree-only admission for this donor-bearing tree:
fn commit_source_with_donor(
    &mut self, tree: &mut Option<ComponentTree>, donor: &mut Option<RenderDonor>, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure>;

// PatchTracker: called only by the owner-held acknowledgement path and within its mutable slot borrow.
// A real current SurfaceReconcilePublishedAck is required; resolve the node from the same slot reconciler internally;
// stale/foreign ACKs retire their own pending donor and cannot promote another generation.
fn accept_owned_publication(
    slot: &mut SurfaceSlot, ack: &SurfaceReconcilePublishedAck,
    cx: &mut StepContext<'_>,
) -> Result<PublishedAckVerdict, OriginalTurnFailure>;

// Private trusted mounted-action receiver: on successful funded transfer, both the original
// accepted slot and target are changed atomically; failed/pending admission moves neither.
fn take_selected_activation(
    &mut self, action: &OwnedMountedAction, live: &OwnedSelectionRead,
    target: &mut Option<ActivatedPublication>, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure>;
