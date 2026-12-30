// Ticket-only contract: exact framework imports and terminal plumbing are not yet implemented.
// The opaque donor is not an ACK, selection witness or activation capability.
struct OriginalRenderPair<D> { tree: Option<ComponentTree>, donor: Option<D> }
struct PairedProducer<D> { tree: ComponentTreeProducer, donor: Option<D> }

impl MountedReconcileGrant {
    fn commit_source_pair<D: RetireOwned>(
        &mut self, pair: &mut OriginalRenderPair<D>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure>;
}

// All validations and the complete pair-shell quote precede both moves. A refusal or
// yielded turn leaves pair and grant untouched. Transfer after quoting cannot fail.
// The producer retains the same donor until the same-generation job takes both the
// completed tree and donor, or a terminal closes both with their original owners.
// Rejected output, empty reconcile, cancellation, failure, unmount and supersession
// must each own and pay incremental donor retirement; Drop is not the close path.
