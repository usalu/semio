use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, default_now_us};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};

const GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 4096,
    maximum_copy_bytes: 4096,
    maximum_capacity_bytes: 1024 * 1024,
    maximum_release_bytes: 1024 * 1024,
    maximum_depth: 64,
};
const STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: usize::MAX / 4,
    maximum_copy_bytes: usize::MAX / 4,
    maximum_capacity_bytes: usize::MAX / 4,
    maximum_release_bytes: usize::MAX / 4,
    maximum_depth: 128,
};

fn caller() -> OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(168), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX)
}

fn append(packet: &mut PacketBytes<4096>, bytes: &[u8], caller: &mut OriginalJobFixtureCaller) {
    let mut offset = 0;
    for _ in 0..256 {
        let start = offset;
        let done = caller.turn(GRANT, |cx| packet.append(bytes, &mut offset, cx)).unwrap();
        if offset != start {
            assert_eq!(caller.receipt().copied_bytes, APPEND_CURSOR_BYTES + offset - start);
        }
        if done { return; }
    }
    panic!("funded Clipboard packet append did not finish")
}

fn finish(packet: &mut PacketBytes<4096>, body: usize, caller: &mut OriginalJobFixtureCaller) -> Result<String, OriginalTurnFailure> {
    for _ in 0..4096 {
        let demand = packet.finish_demand(body)?;
        let grant = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, ..GRANT };
        if let Some(text) = caller.turn(grant, |cx| packet.finish(cx))? { return Ok(text); }
    }
    panic!("funded Clipboard text handoff did not finish")
}

fn retire(packet: PacketBytes<4096>, caller: &mut OriginalJobFixtureCaller) {
    let mut owner = ControlledRetirement::new(packet).unwrap_or_else(|_| panic!("original Clipboard packet retirement"));
    for _ in 0..4096 {
        if owner.terminal_is_empty() { return; }
        caller.retirement_turn(GRANT, |cx| {
            let demand = owner.selected_demand(4096)?;
            close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))?;
            Ok(())
        }).unwrap();
    }
    panic!("funded Clipboard packet retirement did not finish")
}

#[test]
fn fragments_claim_one_offset_and_join_at_utf8_boundaries() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("layout-packet-bytes.fixture.json")).unwrap();
    let text = fixture["text"].as_str().unwrap();
    let size = fixture["fragmentBytes"].as_u64().unwrap() as usize;
    let body = fixture["transferBytes"].as_u64().unwrap() as usize;
    let mut packet = PacketBytes::default();
    let mut caller = caller();
    for fragment in text.as_bytes().chunks(size) {
        append(&mut packet, fragment, &mut caller);
    }
    assert_eq!(finish(&mut packet, body, &mut caller).unwrap(), text);
    retire(packet, &mut caller);
    caller.retire(STOCK);
}

#[test]
fn malformed_packet_cannot_publish_a_string_and_releases_partial_bytes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("layout-packet-bytes.fixture.json")).unwrap();
    let cases: Vec<Vec<u8>> = serde_json::from_value(fixture["invalid"].clone()).unwrap();
    for bytes in cases {
        let mut packet = PacketBytes::default();
        let mut caller = caller();
        for fragment in bytes.chunks(1) {
            append(&mut packet, fragment, &mut caller);
        }
        assert!(finish(&mut packet, 4, &mut caller).is_err());
        assert!(!packet.finished);
        retire(packet, &mut caller);
        caller.retire(STOCK);
    }
}
