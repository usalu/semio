//! 🏃️ Unit tests of app-runtime; the work package moves the tests of its sources here.

use super::{AppFrameAfterChrome, FrameEnginePackets, FRAME_ENGINE_PACKET_PAGE_SLOTS};
use semio_framework_canvas::{Color, Scene};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
use semio_renderer_wgpu_engine_registry::{
    engine_surface_registry::{EngineSurfaceId, EngineSurfaceIdentity, EngineSurfaceToken},
    prepared_engine_canvas::EngineCanvasPacket,
};
use std::mem::ManuallyDrop;

#[test]
fn abandoned_frame_returns_engine_packet_backing_on_original_caller() {
    let stock = RetainedCloneGrant {
        maximum_items: 256,
        maximum_copy_bytes: 1 << 20,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20,
        maximum_depth: 64,
    };
    for row in include_str!("🔣️.csv").lines().skip(1) {
        let fields: Vec<usize> = row.split(',').map(|value| value.parse().unwrap()).collect();
        let mut packets = FrameEnginePackets::default();
        for slot in packets.slots.iter_mut().take(fields[0]) {
            *slot = Some(Box::new([const { None }; FRAME_ENGINE_PACKET_PAGE_SLOTS]));
        }
        let page_bytes = packets.backing_retirement_demands().release_bytes;
        for generation in 0..fields[1] {
            let packet = EngineCanvasPacket {
                surface: EngineSurfaceIdentity {
                    token: EngineSurfaceToken { slot: 0, generation: generation as u64 },
                    id: EngineSurfaceId::try_from_str("retirement-fixture").unwrap(),
                },
                document_generation: 1,
                scene_revision: 1,
                metrics_generation: 1,
                scene: ManuallyDrop::new(Scene::default()),
                scene_retirement: ManuallyDrop::new(Default::default()),
                clear: Color::new([0.0, 0.0, 0.0, 1.0]),
                width: 1,
                height: 1,
            };
            assert!(packets.try_push(packet).is_ok());
        }
        let mut frame = AppFrameAfterChrome {
            retained: stock,
            resource_input: None,
            input_candidate: None,
            upload_rejected: None,
            draw_rejected: None,
            engine_packets: Some(packets),
            fullscreen: None,
            cursor_wake: None,
            #[cfg(not(target_arch = "wasm32"))]
            job_progress: None,
            retirement: None,
        };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), stock, || Some(0), 1000, 1000);
        caller.turn(stock, |cx| {
            let before = cx.retained_progress();
            let no_items = RetainedCloneGrant { maximum_items: 0, ..stock };
            cx.with_retained_loan(no_items, |cx| frame.close_step(cx))?;
            assert_eq!(cx.retained_progress(), before);
            assert!(!frame.terminal_is_empty());
            for _ in 0..fields[3] {
                frame.close_step(cx)?;
            }
            assert!(frame.terminal_is_empty());
            let after = cx.retained_progress();
            assert_eq!(after.released_bytes - before.released_bytes, fields[2] * page_bytes);
            assert_eq!(after.copied_items - before.copied_items, fields[3]);
            Ok(())
        }).unwrap();
        caller.retire(stock);
    }
}

#[test]
fn presented_frame_retires_live_engine_packet_on_original_caller() {
    let stock = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for row in include_str!("🔣️presentation.csv").lines().skip(1) {
        let fields: Vec<usize> = row.split(',').map(|value| value.parse().unwrap()).collect();
        let mut packets = FrameEnginePackets::default();
        for slot in packets.slots.iter_mut().take(fields[0]) { *slot = Some(Box::new([const { None }; FRAME_ENGINE_PACKET_PAGE_SLOTS])); }
        let page_bytes = packets.backing_retirement_demands().release_bytes;
        for generation in 0..fields[1] {
            let packet = EngineCanvasPacket { surface: EngineSurfaceIdentity { token: EngineSurfaceToken { slot: 0, generation: generation as u64 + 1 }, id: EngineSurfaceId::try_from_str("retirement-fixture").unwrap() }, document_generation: 1, scene_revision: 1, metrics_generation: 1, scene: ManuallyDrop::new(Scene::default()), scene_retirement: ManuallyDrop::new(Default::default()), clear: Color::new([0.0, 0.0, 0.0, 1.0]), width: 1, height: 1 };
            assert!(packets.try_push(packet).is_ok());
        }
        let mut frame = super::AppFramePresentation { retained: stock, packet: None, input_candidate: None, engine_packets: packets, generation: semio_framework_trace::Generation(1), cursor: super::SemioCursor::Default, theme_dark: false, fullscreen: None, cursor_wake: None, #[cfg(not(target_arch = "wasm32"))] job_progress: None };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(2), Generation(1), stock, || Some(0), 1000, 1000);
        caller.turn(stock, |cx| {
            let before = cx.retained_progress();
            for _ in 0..128 { if frame.terminal_is_empty() { break; } frame.close_step_on_original(cx)?; }
            assert!(frame.terminal_is_empty());
            assert_eq!(cx.retained_progress().released_bytes - before.released_bytes, fields[2] * page_bytes);
            Ok(())
        }).unwrap();
        caller.retire(stock);
    }
}
