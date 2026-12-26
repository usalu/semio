//! 🧪️ A natural file cancelled while its pages are in flight always reaches its terminal receipt.
use super::*;
use super::super::natural_source_gate::NATURAL_SOURCE_COMMAND_KIND;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn grant(copy: usize) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: copy, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }

#[test]
fn cancel_during_staging_reaches_the_terminal_receipt() {
    let law: serde_json::Value = serde_json::from_str(include_str!("natural-source.json")).unwrap();
    let extent = law["extent"].as_u64().unwrap() as u32;
    let page = law["pageBytes"].as_u64().unwrap() as u32;
    let full = grant(1 << 20);
    for row in law["cases"].as_array().unwrap() {
        let live = NaturalSourceOperation { operation: 1, generation: 5, instance: 3 };
        let declaration = NaturalSourceDeclaration { format_kind: "s.bim.ifc", extension: ".ifc", media_type: "application/x-step", binary: true };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(733), Generation(1), full, semio_framework_job::default_now_us, u64::MAX, 1 << 24);
        caller.retain_dispatch().unwrap();
        let mut slot: Option<NaturalFileSourceGuest> = None;
        let selected = NaturalSourceOffer { declaration, extent };
        assert_eq!(caller.turn(full, |cx| NaturalFileSourceGuest::prepare(live, true, declaration, extent, 9, selected, &mut slot, cx)).unwrap(), NaturalSourceStatus::Accepted);
        let guest = slot.as_mut().unwrap();
        let control = NaturalSourceBegin { loan: guest.loan(), owner: u64::from(live.instance), seq: 9, kind: NATURAL_SOURCE_COMMAND_KIND, extent };
        assert_eq!(caller.turn(full, |cx| guest.begin(control, live, true, cx)).unwrap(), NaturalSourceStatus::Accepted);
        let cursor = CommandPageCursor { owner: u64::from(live.instance), generation: live.generation, command_index: 0, command_count: 1, instance: live.instance, seq: 9, kind: NATURAL_SOURCE_COMMAND_KIND, page_index: 0, page_count: extent.div_ceil(page), item_count: 1, metadata: extent };
        let mut incoming = Some((cursor, vec![7; extent.min(page) as usize]));
        assert_eq!(caller.turn(full, |cx| guest.stage_page(&mut incoming, live, true, cx)).unwrap(), NaturalSourceStatus::Pending);
        let mut acknowledged = false;
        for _ in 0..row["pollTurns"].as_u64().unwrap() {
            let budget = grant(row["copyBytes"].as_u64().unwrap() as usize);
            acknowledged |= caller.turn(budget, |cx| guest.poll_page(live, true, cx)).unwrap().is_some();
        }
        assert_eq!(acknowledged, row["acknowledged"].as_bool().unwrap(), "{}", row["id"]);
        let mut cancelled = false;
        for _ in 0..10_000 {
            if caller.turn(full, |cx| guest.cancel(control, live, true, cx)).unwrap() == NaturalSourceStatus::Accepted {
                cancelled = true;
                break;
            }
        }
        assert!(cancelled, "{}", row["id"]);
        assert!(guest.pending.is_none(), "{}", row["id"]);
        assert!(guest.settled(), "{}", row["id"]);
        assert_eq!(caller.turn(full, |cx| guest.terminal_receipt(cx)).unwrap(), None, "{}", row["id"]);
        if slot.as_ref().is_some_and(NaturalFileSourceGuest::settled) { slot = None; }
        assert_eq!(caller.turn(full, |cx| NaturalFileSourceGuest::prepare(live, true, declaration, extent, 10, selected, &mut slot, cx)).unwrap(), NaturalSourceStatus::Accepted, "{}", row["id"]);
        let next = slot.as_mut().unwrap();
        let next_control = NaturalSourceBegin { loan: next.loan(), owner: u64::from(live.instance), seq: 10, kind: NATURAL_SOURCE_COMMAND_KIND, extent };
        assert_eq!(caller.turn(full, |cx| next.cancel(next_control, live, true, cx)).unwrap(), NaturalSourceStatus::Accepted);
        caller.retire(full);
    }
}

#[test]
fn the_instance_zero_of_a_hosted_actor_prepares_a_source() {
    let declaration = NaturalSourceDeclaration { format_kind: "importIssues", extension: ".bcf", media_type: "application/octet-stream", binary: true };
    let live = NaturalSourceOperation { operation: 1, generation: 5, instance: 0 };
    let selected = NaturalSourceOffer { declaration, extent: 4 };
    assert!(super::super::natural_source_gate::PreparedNaturalSource::issue(live, true, declaration, 4, selected).is_some());
}
