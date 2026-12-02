//! ⚙️ Unit tests of runtime-ops; the work package moves the tests of its sources here.

#[test]
fn a_lease_claim_posting_without_a_family_receipt_owes_no_receiving_and_with_one_binds_that_family() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    use crate::ops_ingress::{OriginalPublicationFamily, PluginExchangeOutput};
    let claim = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<Option<(u64, (u64, u64))>>(), ..Default::default() };
    let (before, grant) = (RetainedCloneProgress { copied_bytes: 23, ..Default::default() }, RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 4 });
    let after = before.checked_add(claim).unwrap();
    let mut direct = PluginExchangeOutput::default();
    direct.bind_window_posting(before, after, Default::default(), grant, 7, false).unwrap();
    assert!(direct.original_receiving.is_none() && !direct.ownership_receipt_pending());
    let mut served = PluginExchangeOutput::default();
    served.tool_run_receipt = Some((grant, claim));
    served.bind_window_posting(before, after, Default::default(), grant, 7, false).unwrap();
    let receiving = served.original_receiving.unwrap();
    assert_eq!((receiving.family, receiving.before, receiving.posted, receiving.recipient), (Some(OriginalPublicationFamily::Tool), before, claim, 7));
    let mut idle = PluginExchangeOutput::default();
    idle.tool_run_receipt = Some((grant, claim));
    idle.bind_window_posting(after, after, Default::default(), grant, 7, false).unwrap();
    assert!(idle.original_receiving.is_none());
    assert!(idle.bind_window_posting(after, before, Default::default(), grant, 7, false).is_err());
}

#[test]
fn a_worker_receipt_excludes_the_independently_redeemed_return() {
    use crate::ops_ingress::PluginExchangeOutput;
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    let before = RetainedCloneProgress { copied_items: 2, copied_bytes: 212, ..Default::default() };
    let producer = RetainedCloneProgress { copied_items: 4, copied_bytes: 55, ..Default::default() };
    let reserved = RetainedCloneProgress { copied_items: 1, copied_bytes: 106, ..Default::default() };
    let paid = before.checked_add(reserved).unwrap();
    let after = paid.checked_add(producer).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32768, ..Default::default() };
    let mut output = PluginExchangeOutput::default();
    output.preparation_receipt = Some((1, grant, producer));
    output.bind_window_posting(before, after, reserved, grant, 7, false).unwrap();
    let receiving = output.original_receiving.unwrap();
    assert_eq!(receiving.posted, producer);
    assert_eq!(receiving.before.checked_add(receiving.posted).unwrap(), after);
}

#[test]
fn a_history_receipt_smaller_than_the_window_posting_binds_nothing() {
    use crate::ops_ingress::PluginExchangeOutput;
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    let before = RetainedCloneProgress { copied_items: 3, copied_bytes: 40, ..Default::default() };
    let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: 17, ..Default::default() };
    let posted = RetainedCloneProgress { copied_items: 2, copied_bytes: 86, ..Default::default() };
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32768, ..Default::default() };
    let mut output = PluginExchangeOutput::default();
    output.history_command_receipt = Some((grant, receipt));
    output.bind_window_posting(before, before.checked_add(posted).unwrap(), Default::default(), grant, 7, false).unwrap();
    assert!(output.original_receiving.is_none() && output.ownership_receipt_pending());
}

#[test]
fn pending_admission_does_not_bind_the_earlier_direct_posting() {
    use crate::ops_ingress::PluginExchangeOutput;
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    let rows: Vec<([usize; 4], [usize; 4])> = serde_json::from_str(include_str!("pending-admission.json")).unwrap();
    let progress = |[copied_items, copied_bytes, retained_capacity_bytes, released_bytes]: [usize; 4]| RetainedCloneProgress { copied_items, copied_bytes, retained_capacity_bytes, released_bytes };
    for (posted, admission) in rows {
        let before = RetainedCloneProgress::default();
        let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_depth: 4, ..Default::default() };
        let mut output = PluginExchangeOutput::default();
        output.preparation_receipt = Some((1, grant, progress(admission)));
        output.bind_window_posting(before, progress(posted), Default::default(), grant, 7, true).unwrap();
        assert!(output.original_receiving.is_none());
        assert_eq!(output.preparation_receipt, Some((1, grant, progress(admission))));
    }
}
