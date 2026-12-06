//! 🧪️ A refused publication keeps its output and receipts only until the next funded turn retires them.
use super::{collect_original_publication_receipts, retain_refused_publication, retire_refused_publication, REFUSED_PUBLICATION};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
use semio_plugin_runtime_ops::ops_ingress::{OriginalPublicationFamily, OriginalPublicationReceiving, PluginExchangeOutput};

fn progress([copied_items, copied_bytes, retained_capacity_bytes, released_bytes]: [usize; 4]) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items, copied_bytes, retained_capacity_bytes, released_bytes }
}

/// 🧹️ A refused (cancelled or restarted) publication keeps its output and receipts only until the next turn's funded context retires them, so the following turn's entry succeeds.
#[test]
fn original_refused_publication_is_retired_by_the_next_funded_turn_and_the_slot_empties() {
    let operation = OperationId(31);
    let generation = Generation(5);
    let stock = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(operation, generation, stock, || Some(1000), 10000, 10000);
    caller.bare_turn(stock, |cx| {
        let mut output = PluginExchangeOutput::default();
        output.frames.push(vec![7u8; 16]);
        let remaining = cx.retained_grant();
        let bad = RetainedCloneGrant { maximum_depth: remaining.maximum_depth + 1, ..remaining };
        output.preparation_receipt = Some((operation.0, bad, progress([1, 0, 0, 0])));
        let refusal = collect_original_publication_receipts(&mut output, cx).err().expect("forged depth refuses");
        let _ = retain_refused_publication(1, output, refusal, cx);
        assert!(REFUSED_PUBLICATION.with(|slot| slot.borrow().is_some()));
        let mut retired = false;
        for _ in 0..64 {
            if retire_refused_publication(cx).expect("the refused publication retires under a funded context") { retired = true; break; }
        }
        assert!(retired && REFUSED_PUBLICATION.with(|slot| slot.borrow().is_none()));
        let before = cx.retained_progress();
        let window = cx.retained_grant();
        let posted = progress([1, 3504, 2000, 0]);
        cx.consume_retained(posted).unwrap();
        let mut next = PluginExchangeOutput::default();
        next.preparation_receipt = Some((operation.0, window, posted));
        next.original_receiving = Some(OriginalPublicationReceiving { family: Some(OriginalPublicationFamily::Preparation), before, posted, grant: window, recipient: cx.original_recipient_identity() });
        let spent = cx.retained_progress();
        assert!(collect_original_publication_receipts(&mut next, cx).is_ok());
        assert_eq!(cx.retained_progress(), spent);
        Ok(())
    }).unwrap();
    caller.retire(stock);
}
