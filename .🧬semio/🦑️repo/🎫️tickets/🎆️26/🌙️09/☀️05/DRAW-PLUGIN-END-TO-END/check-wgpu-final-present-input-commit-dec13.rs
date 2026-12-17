extern crate self as ui_gpu;
extern crate self as semio_framework_job;

use std::sync::Mutex;
use std::cell::Cell;

const PREPARED_GPU_OPPORTUNITY_CEILING_US: u64 = 2000;

struct PendingPresentedPacket { sequence: u64, packet: PreparedRenderPacket }
#[derive(Debug)]
pub struct PreparedRenderPacket { scene_revision: u64, preview_generation: u64 }
#[derive(Debug)]
struct PreparedPresenterWitness { sequence: u64, scene_revision: u64, preview_generation: u64 }
pub struct PreparedRenderReplacement { previous: Option<PreparedRenderPacket> }
struct PreparedRenderGate {
    pending: Option<PendingPresentedPacket>,
    last_valid: Option<PreparedRenderPacket>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RasterTextureWitness { scene_revision: u64, preview_generation: u64, operation: u64 }
struct RuntimeRasterOperationAuthorityInner { current: Mutex<Option<RasterTextureWitness>> }
struct RuntimeRasterOperationAuthority(RuntimeRasterOperationAuthorityInner);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreparedGpuPresentPhase { Commands, Present, Complete }
#[derive(Clone, Copy, Debug)]
enum DrawMeasureCursor { Layer }
struct PreparedGpuPresentCursor {
    phase: PreparedGpuPresentPhase,
    overrun_run: u32,
    present_diagnostic: Option<PreparedGpuPresentDiagnostic>,
}
impl PreparedGpuPresentCursor {
    fn progress(&self) -> PreparedGpuPresentPhase { self.phase }
}

struct Window { presented_source: Option<u64> }
struct Ui { windows: std::collections::BTreeMap<&'static str, Window>, candidate: u64, accepted: Option<u64> }
impl Ui {
    fn presented_input_candidate_matches(&self, witness: u64) -> bool { self.candidate == witness }
}

#[test]
fn presentation_refusal_does_not_consume_either_authority() {
    let candidate = PreparedRenderPacket { scene_revision: 10, preview_generation: 20 };
    let prior = PreparedRenderPacket { scene_revision: 8, preview_generation: 17 };
    let witness = PreparedPresenterWitness { sequence: 3, scene_revision: 10, preview_generation: 20 };
    let stale = PreparedPresenterWitness { sequence: 2, scene_revision: 10, preview_generation: 20 };
    let mut gate = PreparedRenderGate {
        pending: Some(PendingPresentedPacket { sequence: 3, packet: candidate }), last_valid: Some(prior),
    };
    let raster_witness = RasterTextureWitness { scene_revision: 10, preview_generation: 20, operation: 9 };
    let raster = RuntimeRasterOperationAuthority(RuntimeRasterOperationAuthorityInner {
        current: Mutex::new(Some(raster_witness)),
    });
    let incorrect = RasterTextureWitness { operation: 8, ..raster_witness };
    assert!(raster.try_reserve_release(incorrect).is_err());
    assert!(gate.reserve_acknowledgement(&stale).is_none());
    {
        let gated = gate.reserve_acknowledgement(&witness).unwrap();
        let held = raster.try_reserve_release(raster_witness).unwrap().unwrap();
        assert_eq!(gated.packet().preview_generation, 20);
        assert!(raster.try_reserve_release(raster_witness).unwrap().is_none());
        drop(held);
    }
    assert!(gate.pending_presented(&witness).is_some());
    assert_eq!(*raster.0.current.lock().unwrap(), Some(raster_witness));
    let gated = gate.reserve_acknowledgement(&witness).unwrap();
    let held = raster.try_reserve_release(raster_witness).unwrap().unwrap();
    let replacement = gated.commit();
    held.commit();
    assert_eq!(replacement.previous.unwrap().scene_revision, 8);
    assert_eq!(gate.last_valid.as_ref().unwrap().scene_revision, 10);
    assert!(gate.reserve_acknowledgement(&witness).is_none());
    assert!(raster.try_reserve_release(raster_witness).is_err());
}

#[test]
fn input_authority_places_the_platform_callback_before_publish() {
    for &(name, busy, current, surface_ok, expected_called, expected_presented) in CASES {
        let mut ui = Ui { windows: std::collections::BTreeMap::from([("root", Window {
            presented_source: busy.then_some(1),
        })]), candidate: if current { 7 } else { 6 }, accepted: None };
        let called = Cell::new(false);
        let result = ui.acknowledge_presented_input_after(7, || {
            called.set(true);
            if surface_ok { Ok(()) } else { Err("swapchain refused") }
        });
        assert_eq!(called.get(), expected_called, "{name}");
        assert_eq!(result == Ok(true), expected_presented, "{name}");
        assert_eq!(ui.accepted, expected_presented.then_some(7), "{name}");
        if expected_called && !surface_ok { assert_eq!(result, Err("swapchain refused"), "{name}"); }
    }
}

#[test]
fn irreversible_surface_completion_survives_clock_and_watchdog_failures() {
    let complete = |cursor: &mut PreparedGpuPresentCursor| {
        cursor.phase = PreparedGpuPresentPhase::Complete;
        Ok(true)
    };
    let mut cursor = PreparedGpuPresentCursor {
        phase: PreparedGpuPresentPhase::Present, overrun_run: SUSTAINED_OVERRUN_QUARANTINE_STEPS - 1, present_diagnostic: None,
    };
    let mut time = [Some(10), Some(3010)].into_iter();
    assert_eq!(measure_prepared_gpu_opportunity(&mut cursor, None, || time.next().flatten(), complete), Ok(true));
    assert_eq!(cursor.present_diagnostic, Some(PreparedGpuPresentDiagnostic::SustainedOverrun { run: SUSTAINED_OVERRUN_QUARANTINE_STEPS, elapsed_us: 3000 }));
    let mut time = [Some(10), None].into_iter();
    cursor.phase = PreparedGpuPresentPhase::Present;
    assert_eq!(measure_prepared_gpu_opportunity(&mut cursor, None, || time.next().flatten(), complete), Ok(true));
    assert_eq!(cursor.present_diagnostic, Some(PreparedGpuPresentDiagnostic::ClockLost));
    let mut time = [Some(10), Some(3010)].into_iter();
    cursor.phase = PreparedGpuPresentPhase::Commands;
    assert!(measure_prepared_gpu_opportunity(&mut cursor, None, || time.next().flatten(), |_| Ok(false)).is_err());
    let called = Cell::new(false);
    cursor.phase = PreparedGpuPresentPhase::Present;
    assert!(measure_prepared_gpu_opportunity(&mut cursor, None, || None, |_| {
        called.set(true);
        Ok(true)
    }).is_err());
    assert!(!called.get());
}
