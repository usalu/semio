//! 🧪️ Drives real original-media pages into the Block3D source owner.

use semio_plugin::original_media::OriginalMediaLoan;
use pack::snapshot::ArtifactPack;
use semio_framework::kernel::{CommandPageCursor, FixedCommandPage, COMMAND_PAGE_MAXIMUM_BYTES};
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::original_media::{Control, Phase, RawPicker, ResultCode, Transport, ORIGINAL_MEDIA_COMMAND_KIND};
use semio_s_plugin_block_hubs::brep::{BrepPickerPreview, SemioBrepSnapshot, encode_source_carrier, Frame, Unit};

#[test]
fn picked_brep_preserves_exact_source_and_rejects_stale_or_cancelled_delivery() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let pack = include_bytes!("../../../../../../../../../🧪️tests/🧫️fixtures/🧊️brep-solid/🎒️.pack.semio");
    let expected = SemioBrepSnapshot::decode_pack(pack).unwrap();
    let id = law["sourceId"].as_str().unwrap();
    let carrier = encode_source_carrier(id, Unit::Millimetre, Frame::ZUp, pack).unwrap();
    let maximum_turns = law["maximumTurns"].as_u64().unwrap();
    let operation = law["operation"].as_u64().unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20, maximum_depth: 128,
    };

    let budget = &law["totalBudget"];
    let bytes = budget["bytesPerAxis"].as_u64().unwrap() as usize;
    let total = RetainedCloneGrant {
        maximum_items: budget["items"].as_u64().unwrap() as usize,
        maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes,
        ..grant
    };
    for case in law["cases"].as_array().unwrap() {
        let mut caller = OriginalJobFixtureCaller::admit(
            OperationId(operation), Generation(1), total, semio_framework_job::default_now_us, u64::MAX, 1 << 24,
        );
        caller.retain_dispatch().unwrap();
        let mut decoder = OriginalJobDecodeOwner::empty();
        for _ in 0..maximum_turns {
            if caller.turn(grant, |cx| Ok(decoder.admit_step(cx)?)).unwrap() { break; }
        }
        assert!(decoder.source_loan_admitted());

        let revision = [2; 32];
        let stale_revision = [3; 32];
        let loan = OriginalMediaLoan { operation_id: operation, generation: 1, instance_id: 4, document_id: "block3d", base_revision: &revision };
        let stale = OriginalMediaLoan { base_revision: &stale_revision, ..loan };
        let kind = ORIGINAL_MEDIA_COMMAND_KIND;
        let transport = Transport { owner: 4, seq: 1, kind, extent: carrier.len() as u32 };
        let mut picker = RawPicker::<[u64; 8], 8192>::empty();
        assert!(caller.turn(grant, |cx| picker.issue(loan, [0; 8], kind, 5133, cx)).unwrap());
        let begin = Control::Begin { name: "source.sbrep", media_type: "application/octet-stream" };
        assert_eq!(caller.turn(grant, |cx| Ok(picker.control(loan, loan, transport, begin, cx)?.result)).unwrap(), ResultCode::Accepted);

        for (index, bytes) in carrier.chunks(COMMAND_PAGE_MAXIMUM_BYTES).enumerate() {
            let cursor = CommandPageCursor {
                owner: transport.owner, generation: loan.generation, command_index: 0, command_count: 1,
                instance: loan.instance_id, seq: transport.seq, kind, page_index: index as u32,
                page_count: carrier.len().div_ceil(COMMAND_PAGE_MAXIMUM_BYTES) as u32, item_count: 1, metadata: transport.extent,
            };
            let mut page = Some((cursor, FixedCommandPage::try_copy_from(bytes).unwrap()));
            assert_eq!(caller.turn(grant, |cx| Ok(picker.page(loan, &mut page, cx)?.unwrap().result)).unwrap(), ResultCode::Pending);
            assert!(page.is_none());
            let mut acknowledged = false;
            for _ in 0..maximum_turns {
                let receipt = caller.turn(grant, |cx| Ok(picker.poll(loan, false, cx)?.map(|ack| (ack.phase, ack.result)))).unwrap();
                if receipt == Some((Phase::Page(index as u32), ResultCode::Accepted)) {
                    acknowledged = true;
                    break;
                }
            }
            assert!(acknowledged);
        }
        assert_eq!(caller.turn(grant, |cx| Ok(picker.control(loan, loan, transport, Control::Complete { preview: case["preview"].as_bool().unwrap() }, cx)?.result)).unwrap(), ResultCode::Pending);

        let mut receiver = BrepPickerPreview::default();
        for _ in 0..case["turn"].as_u64().unwrap_or(maximum_turns) {
            if caller.turn_with_decoder(grant, &mut decoder, |cx|
                receiver.step_source(picker.format_input().unwrap(), loan, cx)
            ).unwrap() { break; }
        }

        if case["afterReady"] == true { assert!(receiver.source().is_some()); }
        match case["end"].as_str().unwrap() {
            "ready" => {
                if receiver.source().is_none() {
                    let mut turns = maximum_turns;
                    while receiver.source().is_none() && turns < maximum_turns * 256 {
                        caller.turn_with_decoder(grant, &mut decoder, |cx| receiver.step_source(picker.format_input().unwrap(), loan, cx)).unwrap();
                        turns += 1;
                    }
                    panic!("no BRep source within {maximum_turns} turns; after {turns} turns a source is present: {}", receiver.source().is_some());
                }
                let (prepared, decoded) = receiver.source().unwrap();
                assert_eq!(prepared.claim().source_id(), id);
                assert_eq!(prepared.pack(), pack);
                assert_eq!(decoded, &expected);
                for _ in 0..maximum_turns {
                    if caller.turn_with_decoder(grant, &mut decoder, |cx|
                        receiver.step(picker.format_input().unwrap(), loan, cx)
                    ).unwrap() { break; }
                }
                let glb = receiver.glb_mut().as_ref().expect("drawable BRep preview");
                assert_eq!(&glb[..4], b"glTF");
                let json_size = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
                let manifest: serde_json::Value = serde_json::from_slice(&glb[20..20 + json_size]).unwrap();
                let primitive = &manifest["meshes"][0]["primitives"][0];
                let index_accessor = primitive["indices"].as_u64().unwrap() as usize;
                assert_eq!(manifest["accessors"][index_accessor]["count"].as_u64().unwrap(), case["previewTriangles"].as_u64().unwrap() * 3);
                let attachment = manifest["extensions"]["SEMIO_brep"]["bufferView"].as_u64().unwrap() as usize;
                let view = &manifest["bufferViews"][attachment];
                let start = 28 + json_size + view["byteOffset"].as_u64().unwrap_or_default() as usize;
                let length = view["byteLength"].as_u64().unwrap() as usize;
                assert_eq!(&glb[start..start + length], carrier);
                let expected_glb = glb.clone();
                let mut input = None;
                for _ in 0..maximum_turns {
                    if caller.turn(grant, |cx| picker.take_format_input(loan, &mut input, cx)).unwrap() { break; }
                }
                let input = input.as_mut().expect("preview recipient owns the original loan");
                assert!(input.preview_requested());
                if case["decline"] == true {
                    for _ in 0..maximum_turns {
                        caller.turn_with_decoder(grant, &mut decoder, |cx| receiver.publish_preview(input, loan, cx)).unwrap();
                        if picker.preview_ready() { break; }
                    }
                    assert!(picker.preview_ready());
                    let decline = Control::Complete { preview: false };
                    let wrong = Transport { seq: transport.seq + 1, ..transport };
                    assert_eq!(caller.turn(grant, |cx| Ok(picker.control(loan, loan, wrong, decline, cx)?.result)).unwrap(), ResultCode::Refused);
                    caller.turn(grant, |cx| Ok(picker.control(loan, stale, transport, decline, cx)?.result)).unwrap();
                    assert!(input.preview_requested());
                    let mut denied = grant; denied.maximum_items = 1;
                    for _ in 0..2 {
                        assert_eq!(caller.bare_turn(denied, |cx| Ok(picker.control(loan, loan, transport, decline, cx)?.result)).unwrap(), ResultCode::Retry);
                        assert_eq!(caller.receipt(), Default::default());
                        assert!(input.preview_requested());
                    }
                    assert_eq!(caller.turn(grant, |cx| Ok(picker.control(loan, loan, transport, decline, cx)?.result)).unwrap(), ResultCode::Pending);
                    assert!(!input.preview_requested());
                    assert!(!caller.turn(grant, |cx| input.preview_page_pending(loan, cx)).unwrap());
                    assert_eq!(caller.turn(grant, |cx| Ok(picker.control(loan, loan, transport, Control::Complete { preview: true }, cx)?.result)).unwrap(), ResultCode::Pending);
                    assert!(!input.preview_requested());
                    assert!(caller.turn_with_decoder(grant, &mut decoder, |cx| receiver.publish_preview(input, loan, cx)).unwrap());
                    assert!(caller.turn(grant, |cx| picker.take_preview(loan, cx)).unwrap().is_none());
                } else {
                let mut preview = Vec::new();
                let mut finished = false;
                for _ in 0..maximum_turns {
                    let ready = caller.turn_with_decoder(grant, &mut decoder, |cx| receiver.publish_preview(input, loan, cx)).unwrap();
                    if let Some((owner, page)) = caller.turn(grant, |cx| picker.take_preview(loan, cx)).unwrap() {
                        assert_eq!(owner, transport);
                        assert!(picker.receipt_waiting());
                        assert_eq!(page.extent as usize, expected_glb.len());
                        assert_eq!(page.offset as usize, preview.len());
                        preview.extend_from_slice(&page.bytes);
                    }
                    if ready { finished = true; break; }
                }
                assert!(finished);
                assert_eq!(preview, expected_glb);
                }
                for _ in 0..maximum_turns {
                    if input.close_demand(grant.maximum_copy_bytes).unwrap().is_none() { break; }
                    caller.turn_with_decoder(grant, &mut decoder, |cx| cx.with_original_retirement(|cx| input.close(cx).map(|_| ()))).unwrap();
                }
                assert!(input.close_demand(grant.maximum_copy_bytes).unwrap().is_none());
            }
            "cancel" => {
                caller.cancel().cancel_now();
                assert!(!caller.turn_with_decoder(grant, &mut decoder, |cx|
                    receiver.step_source(picker.format_input().unwrap(), loan, cx)
                ).unwrap());
                assert!(receiver.source().is_none());
            }
            "foreignRevision" => {
                assert!(caller.turn_with_decoder(grant, &mut decoder, |cx|
                    receiver.step_source(picker.format_input().unwrap(), stale, cx)
                ).is_err());
                assert!(receiver.source().is_none());
            }
            other => panic!("unknown fixture outcome {other}"),
        }

        receiver.begin_close();
        assert!(receiver.source().is_none());
        for _ in 0..maximum_turns {
            if receiver.terminal_is_empty() { break; }
            receiver.close_demand(grant.maximum_copy_bytes).unwrap();
            caller.turn_with_decoder(grant, &mut decoder, |cx| cx.with_original_retirement(|cx| receiver.close_step(cx).map(|_| ()))).unwrap();
        }
        assert!(receiver.terminal_is_empty());

        for _ in 0..maximum_turns {
            if picker.terminal_is_empty() { break; }
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| picker.close(cx))).unwrap();
        }
        assert!(picker.terminal_is_empty());
        for _ in 0..maximum_turns {
            if decoder.terminal_is_empty() { break; }
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| decoder.close_on_source(cx).map(|_| ()))).unwrap();
        }
        assert!(decoder.terminal_is_empty());
        caller.retire(grant);
    }
}
