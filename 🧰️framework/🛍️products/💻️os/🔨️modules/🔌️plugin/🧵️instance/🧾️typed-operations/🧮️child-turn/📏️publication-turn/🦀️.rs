//! 📏️ Funding, progress and receipt acknowledgement of one child publication turn.

use super::{OriginalTurnFailure, StepContext, RetainedCloneGrant, RetainedCloneProgress};
use semio_plugin_retained_command_operation::typed_operation::{ArtifactApp, ArtifactInstanceOperationOwnerHandle, ChildPublicationFence, MountedChildPublishedReceipt, MountedTypedCommandFullOperation};

/// 📬️ Acknowledges published child receipts under the held operation's original turn.
pub trait ChildReceiptAcknowledgement {
    fn acknowledge_live_child(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, generation: u64, revision: [u8;32], cx: &mut StepContext<'_>) -> Result<bool,OriginalTurnFailure>;
    fn acknowledge_published_artifact(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, generation: u64, revision: [u8;32], current_generation: u64, current_revision: [u8;32], current_incarnation: u64, cx: &mut StepContext<'_>) -> Result<bool,OriginalTurnFailure>;
}
impl<A: ArtifactApp> ChildReceiptAcknowledgement for MountedTypedCommandFullOperation<A> {
    /// 📬️ Delivers an accepted live-parent receipt before its result page; acknowledgement survives retries.
    fn acknowledge_live_child(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, generation: u64, revision: [u8; 32], cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !A::mounted_child_receipt_enabled() { return Ok(true); }
        let Some(ChildPublicationFence::Live(parent)) = self.parent_run_authority else { return Ok(true); };
        if self.page_publication.child_receipt_acknowledged { return Ok(true); }
        let receipt = MountedChildPublishedReceipt { instance_id: self.meta.instance_id, operation: self.operation.operation.0, parent, generation, revision, incarnation: self.document_incarnation.map(|value| value.value()) };
        cx.with_original_retirement(|cx| {
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_copy_bytes < std::mem::size_of::<bool>() || grant.maximum_depth == 0 || cx.fuel_remaining() == 0 { return Ok(false); }
            let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - std::mem::size_of::<bool>(), ..grant };
            let fuel = cx.fuel_remaining() - 1;
            let deadline = cx.original_absolute_deadline_us();
            let accepted = cx.with_original_work_loan(fuel, deadline, |cx| cx.with_retained_loan(child, |cx| A::mounted_child_receipt(owner, &receipt, cx)))?;
            if !accepted { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() })?;
            cx.consume_fuel(1);
            self.page_publication.child_receipt_acknowledged = true;
            Ok(true)
        })
    }
    /// 📬️ Delivers both child and legacy artifact receipts before advancing the result page.
    fn acknowledge_published_artifact(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, generation: u64, revision: [u8; 32], current_generation: u64, current_revision: [u8; 32], current_incarnation: u64, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.acknowledge_live_child(owner, generation, revision, cx)? { return Ok(false); }
        if !A::mounted_artifact_commit_enabled() { return Ok(true); }
        let incarnation = self.document_incarnation.map(|value| value.value());
        let cancelled = incarnation.is_none() || cx.is_cancelled() || self.user_cancel_requested || self.cancellation_lease.as_ref().is_some_and(|lease| lease.publication_is_cancelled());
        let stale = cancelled || generation != current_generation || revision != current_revision || incarnation.unwrap_or(current_incarnation) != current_incarnation;
        A::mounted_artifact_commit(owner, self.meta.instance_id, self.operation.operation.0, generation, &revision, incarnation, stale, cx)
    }
}

/// ⏭️ Counts progress when the unit works or a settled receipt advances the checkpoint.
pub fn publication_unit_advanced(
    receipt_pending: bool,
    progress: RetainedCloneProgress,
    checkpoint_advanced: bool,
) -> bool {
    progress != RetainedCloneProgress::default() || (!receipt_pending && checkpoint_advanced)
}

/// ⏸️ A pump whose last unit stood still only because its turn deadline or fuel had passed was paused, not stalled: only a still-running turn counts a standing unit toward the stall streak. See [`publication_unit_advanced`].
pub fn publication_pump_counts_as_attempt(attempted: bool, moved: bool, yielded: bool) -> bool {
    attempted && (moved || !yielded)
}

/// 🪙️ A step that receives store work needs one phase item beyond the cost of its receiving scope.
pub fn publication_turn_funds_step(phase_items: usize, receiving_scope_items: Option<usize>) -> bool {
    receiving_scope_items.is_none_or(|scope_items| phase_items > scope_items)
}

/// 🤝️ The turn's answer to a step that settles through ONE indivisible construction quoting `quote_items`: it runs while the turn owns the whole quote, hands the turn back when less is left, and refuses when no fresh policy grant could fund it.
pub fn publication_turn_funds_quote(policy_items: usize, remaining_items: usize, quote_items: usize) -> Result<bool, (usize, usize)> {
    if quote_items > policy_items { return Err((quote_items, policy_items)) }
    Ok(remaining_items >= quote_items)
}

#[cfg(test)]
mod tests {
    use super::{publication_pump_counts_as_attempt, publication_turn_funds_quote, publication_turn_funds_step, publication_unit_advanced, RetainedCloneProgress};

    /// 🧪️ The starving step of the browser trace: a press phase quotes 21 items and spends 15, the interactive policy grants 64. Every turn funds three phases, hands the fourth back, and the next turn funds it whole, so the settlement completes instead of retrying unfunded forever.
    #[test]
    fn an_indivisible_quote_is_handed_back_and_funded_whole_by_the_next_turn() {
        let (policy, quote, cost) = (64usize, 21usize, 15usize);
        let (mut phases, mut turns) = (0usize, 0usize);
        while phases < 30 {
            turns += 1;
            let mut remaining = policy;
            while publication_turn_funds_quote(policy, remaining, quote).expect("the policy covers the quote") {
                remaining -= cost;
                phases += 1;
            }
            assert!(remaining < quote && remaining == 19, "the fourth phase is handed back with {remaining} items left");
            assert!(turns < 100, "a handed-back turn must make the next turn's progress");
        }
        assert_eq!((phases, turns), (30, 10));
        assert_eq!(publication_turn_funds_quote(21, 21, 21), Ok(true));
        assert_eq!(publication_turn_funds_quote(20, 20, 21), Err((21, 20)), "a policy below the quote can never fund it and is refused, not retried");
    }

    /// 🧪️ A fresh interactive turn always funds one receiving step: the policy grants more phase items than the scope headroom, so a publication cannot livelock before its first unit and only a unit that leaves the turn short hands it back.
    #[test]
    fn a_fresh_interactive_turn_funds_a_receiving_step_and_a_short_tail_is_handed_back() {
        let policy = semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation.maximum_items;
        let scope = semio_framework_job::original_receiving_scope_headroom().0;
        assert!(publication_turn_funds_step(policy, Some(scope)), "a fresh turn of {policy} items funds a receiving step beyond {scope} headroom items");
        assert!(publication_turn_funds_step(policy, None));
        assert!(!publication_turn_funds_step(scope, Some(scope)), "a short tail is handed back to the next fresh turn");
        assert!(publication_pump_counts_as_attempt(true, true, true), "a turn that moved before its tail counts as progress");
    }

    #[test]
    fn a_turn_without_items_beyond_the_scope_headroom_ends_unfunded_and_uncounted() {
        for scope in [0usize, 1, 10] {
            assert!(!publication_turn_funds_step(0, Some(scope)));
            assert!(!publication_turn_funds_step(scope, Some(scope)));
            assert!(publication_turn_funds_step(scope + 1, Some(scope)));
        }
        assert!(!publication_pump_counts_as_attempt(true, false, true));
        assert!(publication_pump_counts_as_attempt(true, true, true));
    }

    /// 🧪️ A still-pending command page re-offered every turn before the continuation must not starve it: the turn holds one receiving step back from ingress, ingress keeps at least one item, and both the page and the continuation progress within the fixture's turn bound. See `🔣️.json`.
    #[test]
    fn a_pending_command_page_and_an_admitted_continuation_both_progress_under_the_interactive_grant() {
        let scope = semio_framework_job::original_receiving_scope_headroom().0;
        let reserve = semio_framework_job::original_receiving_step_items();
        assert!(publication_turn_funds_step(reserve, Some(scope)) && !publication_turn_funds_step(reserve - 1, Some(scope)), "the reserve is exactly one funded receiving step");
        assert_eq!(semio_framework_job::retained_items_held_back(64, reserve), reserve);
        assert_eq!(semio_framework_job::retained_items_held_back(1, reserve), 0, "ingress is never starved");
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📥️staging/📬️publication/🏃️mounted-run-and-pump/🔣️.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let grant = case["grant_items"].as_u64().unwrap() as usize;
            let demand = match &case["page_items_per_turn"] {
                serde_json::Value::String(kind) if kind == "all_but_scope_headroom" => grant - scope,
                serde_json::Value::String(kind) if kind == "everything" => grant,
                number => number.as_u64().unwrap() as usize,
            };
            let (page_turns, mut steps_left, step_items) = (case["page_turns"].as_u64().unwrap() as usize, case["steps"].as_u64().unwrap() as usize, case["step_items"].as_u64().unwrap() as usize);
            let held = if case["reserve"].as_bool().unwrap() { semio_framework_job::retained_items_held_back(grant, reserve) } else { 0 };
            let (mut page_left, mut every_turn, mut completed_at) = (page_turns * demand, true, None);
            for turn in 1..=case["within_turns"].as_u64().unwrap() as usize {
                let (page_pending, steps_before) = (page_left > 0, steps_left);
                let page_share = grant - held;
                let page_spent = page_left.min(demand).min(page_share);
                assert!(!page_pending || page_spent > 0, "{name}: ingress is starved in turn {turn}");
                page_left -= page_spent;
                let mut phase = grant - page_spent;
                while steps_left > 0 && publication_turn_funds_step(phase, Some(scope)) { phase -= step_items; steps_left -= 1; }
                if steps_before > 0 && steps_left == steps_before { every_turn = false }
                if steps_left == 0 && page_left == 0 && completed_at.is_none() { completed_at = Some(turn) }
            }
            assert_eq!(every_turn, case["every_pending_turn_progresses"].as_bool().unwrap(), "{name}");
            assert_eq!(steps_left == 0, case.get("continuation_completes").and_then(|v| v.as_bool()).unwrap_or(true), "{name}");
            if case.get("continuation_completes").is_none() { assert!(completed_at.is_some() && page_left == 0, "{name}: page and continuation must both complete within the bound") }
        }
    }

    #[test]
    fn page_and_retirement_steps_can_use_items_below_receiving_scope_headroom() {
        assert!(publication_turn_funds_step(1, None));
        assert!(!publication_turn_funds_step(1, Some(10)));
    }

    #[test]
    fn a_standing_unit_past_its_turn_deadline_is_paused_not_counted() {
        assert!(!publication_pump_counts_as_attempt(true, false, true));
        assert!(publication_pump_counts_as_attempt(true, false, false));
        assert!(publication_pump_counts_as_attempt(true, true, true));
        assert!(!publication_pump_counts_as_attempt(false, false, false));
        assert!(!publication_pump_counts_as_attempt(false, true, true));
    }

    #[test]
    fn publication_batches_paid_units_at_the_same_checkpoint() {
        for progress in [
            RetainedCloneProgress { copied_items: 1, ..Default::default() },
            RetainedCloneProgress { copied_bytes: 1, ..Default::default() },
            RetainedCloneProgress { retained_capacity_bytes: 1, ..Default::default() },
            RetainedCloneProgress { released_bytes: 1, ..Default::default() },
        ] {
            assert!(publication_unit_advanced(false, progress, false), "{progress:?}");
            assert!(publication_unit_advanced(true, progress, false), "{progress:?}");
        }
    }

    #[test]
    fn publication_yields_to_an_empty_receipt_or_unchanged_frontier() {
        let empty = RetainedCloneProgress::default();
        assert!(publication_unit_advanced(false, empty, true));
        assert!(!publication_unit_advanced(false, empty, false));
        assert!(!publication_unit_advanced(true, empty, true));
        assert!(!publication_unit_advanced(true, empty, false));
    }
}
