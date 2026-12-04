//! 📋️ Verifies the paid child-row implementation in a separate Cargo test target.
include!("../../🧬️artifact-codec-table-and-replay/📋️child-row.rs");

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_schema_composition::{ArtifactCompositionFields, ChildRefFields, ChildRefVisitor, ChildSlotSelection, ChildSlotSpec};
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
    use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};

    struct Parent;
    impl ArtifactCompositionFields for Parent {
        fn child_slots() -> &'static [ChildSlotSpec] { &[ChildSlotSpec { name: "members", selection: ChildSlotSelection::ArtifactKind("s.test.member"), many: true }] }
        fn visit_child_refs<'a, V: ChildRefVisitor<'a>>(&'a self, visitor: &mut V) -> Result<(), V::Error> {
            visitor.step()?;
            visitor.child("members", ChildRefFields { child_id: "child", artifact_id: "artifact", artifact_kind: "s.test.member", standard: "v1", subset: "all" })
        }
    }
    fn bank() -> EffectBank { EffectBank::new(Wallet::from_profile(&serde_json::json!({"items":100,"copyBytes":100000,"capacityBytes":100000,"releaseBytes":100000,"depth":100,"fuel":1000000000}))) }
    fn run<R>(bank: &mut EffectBank, grant: RetainedCloneGrant, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
        let mut output = None;
        let (poll, _) = bank.run::<(), ()>(grant, 100000, |effect| {
            output = Some(operation(effect));
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
        });
        assert!(matches!(poll, RetainedWorkPoll::Complete(_)));
        let _ = bank.take_admitted();
        output.unwrap()
    }
    #[test]
    fn child_projection_effect_denial_and_paid_retry_preserve_typed_source() {
        let parent = Parent;
        let mut bank = bank();
        let demand = child_projection_paid_demand();
        let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes - 1, maximum_depth: demand.depth, ..Default::default() };
        let paid = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        let mut denied_progress = RetainedCloneProgress::default();
        let refused = run(&mut bank, denied, |effect| child_projection_from_snapshot_paid(&parent, effect, &mut denied_progress));
        assert_eq!(denied_progress, RetainedCloneProgress::default());
        bank.post(denied_progress, denied, (0, 0));
        assert_eq!(refused.work, 0);
        assert!(refused.result.unwrap().is_none());
        let mut limited = None;
        let mut partial_progress = RetainedCloneProgress::default();
        let partial_fuel = (demand.copy_bytes + std::mem::size_of::<ChildRestoreProjection<'_>>() + 100) as u64;
        let (poll, _) = bank.run::<(), ()>(paid, partial_fuel, |effect| {
            limited = Some(child_projection_from_snapshot_paid(&parent, effect, &mut partial_progress));
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
        });
        assert!(matches!(poll, RetainedWorkPoll::Complete(_)));
        let _ = bank.take_admitted();
        bank.post(partial_progress, paid, (0, 0));
        let limited = limited.unwrap();
        assert!(limited.work > demand.copy_bytes as u128);
        assert!(limited.result.unwrap().is_none());
        assert!(partial_progress.copied_bytes > 0);
        let mut accepted_progress = RetainedCloneProgress::default();
        let accepted = run(&mut bank, paid, |effect| child_projection_from_snapshot_paid(&parent, effect, &mut accepted_progress));
        assert!(accepted_progress.copied_bytes > partial_progress.copied_bytes);
        assert!(accepted_progress.copied_bytes <= demand.copy_bytes);
        bank.post(accepted_progress, paid, (0, 0));
        assert!(accepted.work > demand.copy_bytes as u128);
        let projection = accepted.result.unwrap().expect("funded typed projection");
        let (slot, fields) = projection.get(0).expect("first source row");
        assert_eq!([slot, fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset], ["members", "child", "artifact", "s.test.member", "v1", "all"]);
    }

    #[test]
    fn child_row_query_neutral_cases_preserve_output_on_refusal() {
        let parent = Parent;
        let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&parent).unwrap();
        let law: serde_json::Value = serde_json::from_str(include_str!("📋️row-query.json")).unwrap();
        let mut bank = bank();
        for case in law["cases"].as_array().unwrap() {
            let funded = case["funded"].as_bool().unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: if funded { 100_000 } else { 0 }, maximum_depth: 1, ..Default::default() };
            let mut output = InlineChildRowSlot::empty();
            let placement = &output.row as *const InlineChildRow;
            let turn = run(&mut bank, grant, |effect| child_row_from_projection_paid(&projection, case["index"].as_u64().unwrap() as usize, child_projection_paid_demand().copy_bytes, &mut output, effect, &mut RetainedCloneProgress::default()));
            let actual = match turn.result { Ok(ChildRowQueryStep::Pending) => "pending", Ok(ChildRowQueryStep::End) => "end", Ok(ChildRowQueryStep::Ready) => "ready", Err(_) => "refused" };
            assert_eq!(actual, case["result"].as_str().unwrap(), "{}", case["id"]);
            if actual == "ready" {
                assert_eq!(output.row().is_some(), law["lifecycle"]["stagedReadable"].as_bool().unwrap());
                output.publish_staged().unwrap();
                assert_eq!(output.row().is_some(), law["lifecycle"]["publishedReadable"].as_bool().unwrap());
                assert_eq!(std::ptr::eq(output.row().unwrap(), placement), law["lifecycle"]["samePlacement"].as_bool().unwrap());
                assert_eq!(output.row().unwrap().fields(), ["members", "child", "artifact", "s.test.member", "v1", "all"]);
                let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_depth: 1, ..Default::default() };
                let clear = run(&mut bank, denied, |effect| output.clear(effect));
                assert_eq!(clear.work, 0);
                assert_eq!(!output.terminal_is_empty(), law["lifecycle"]["deniedClearRetains"].as_bool().unwrap());
                let clear = run(&mut bank, grant, |effect| output.clear(effect));
                assert_eq!(clear.result.unwrap().copied_items, 1);
                assert_eq!(output.terminal_is_empty(), law["lifecycle"]["paidClearEmpty"].as_bool().unwrap());
            }
            assert!(output.terminal_is_empty());
        }
    }

    #[test]
    fn inline_row_denial_retry_refusal_and_paid_handoff() {
        let parent = Parent;
        let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&parent).unwrap();
        let mut recipient = InlineChildRowRecipient::new(projection.cursor());
        let mut bank = bank();
        let demand = recipient.next_demand().unwrap();
        let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes - 1, maximum_depth: demand.depth, ..Default::default() };
        let accepted = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        let turn = run(&mut bank, denied, |effect| recipient.receive(effect));
        assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap().progress(), Default::default()); assert!(recipient.row().is_none());
        let turn = run(&mut bank, accepted, |effect| recipient.receive(effect));
        assert_eq!(turn.work, demand.copy_bytes as u128); assert_eq!(turn.result.unwrap().progress().copied_bytes, demand.copy_bytes);
        assert_eq!(recipient.row().unwrap().fields(), ["members", "child", "artifact", "s.test.member", "v1", "all"]);
        let refused = run(&mut bank, accepted, |effect| recipient.receive(effect));
        assert!(refused.result.is_err()); assert_eq!(refused.work, 0);
        let mut output = None;
        let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<InlineChildRow>() - 1, maximum_depth: 1, ..Default::default() };
        let turn = run(&mut bank, denied, |effect| recipient.take(&mut output, effect));
        assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), Default::default()); assert!(output.is_none());
        let turn = run(&mut bank, accepted, |effect| recipient.take(&mut output, effect));
        assert_eq!(turn.work, std::mem::size_of::<InlineChildRow>() as u128); assert_eq!(turn.result.unwrap().copied_items, 1);
        assert_eq!(output.as_ref().unwrap().fields(), ["members", "child", "artifact", "s.test.member", "v1", "all"]);
        let oracle = serde_json::json!(["members", "child", "artifact", "s.test.member", "v1", "all"]);
        assert_eq!(serde_json::to_value(output.as_ref().unwrap().fields()).unwrap(), oracle);
        let row = output.as_mut().unwrap();
        assert!(row.matches_projection(&projection, 0));
        assert!(!row.matches_projection(&projection, 1));
        for field in 0..FIELD_COUNT {
            let start = if field == 0 { 0 } else { usize::from(row.ends[field - 1]) };
            row.bytes[start] ^= 1;
            assert!(!row.matches_projection(&projection, 0), "field {field} must match exactly");
            row.bytes[start] ^= 1;
        }
        assert!(row.matches_projection(&projection, 0));
        assert!(recipient.terminal_is_empty()); assert!(recipient.next_demand().is_none());
    }
    #[test]
    fn inline_row_clear_preserves_ownership_until_funded() {
        let parent = Parent;
        let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&parent).unwrap();
        let mut recipient = InlineChildRowRecipient::new(projection.cursor());
        let mut bank = bank();
        let demand = recipient.next_demand().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        run(&mut bank, grant, |effect| recipient.receive(effect)).result.unwrap();
        let denied = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: demand.copy_bytes, maximum_depth: 1, ..Default::default() };
        let turn = run(&mut bank, denied, |effect| recipient.clear(effect));
        assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), Default::default()); assert!(recipient.row().is_some());
        let turn = run(&mut bank, grant, |effect| recipient.clear(effect));
        assert_eq!(turn.work, std::mem::size_of::<InlineChildRow>() as u128); assert_eq!(turn.result.unwrap().copied_items, 1);
        assert!(recipient.terminal_is_empty());
    }

}
