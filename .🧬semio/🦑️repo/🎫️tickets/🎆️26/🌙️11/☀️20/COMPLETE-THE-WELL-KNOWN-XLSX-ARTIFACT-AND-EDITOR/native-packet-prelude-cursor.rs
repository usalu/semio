//! 🧭 Staged native packet prelude under the retained original action owner.
use semio_framework_value::{retained_clone::retained_clone_grant_admits, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand};
use semio_s_artifact_stdio_xlsx_base_native_packet::{action_packet::{ActionPacket, ActionPacketFailure, NativePasteGeometry}, PacketCoordinatorStep};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase { #[default] Origin, Admission, Coordinator, Geometry, ArrayBlocked, Ready }

/// 🚦 Keeps phase funding and the captured geometry beside the original packet owner.
#[derive(Default)]
pub(super) struct NativePrelude { phase: Phase, armed: bool, geometry: Option<NativePasteGeometry> }

/// 📍 Describes whether the prelude is still running, parked on an array, or ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PreludeStep { Pending, ArrayBlocked, Ready }

impl NativePrelude {
    /// 📐 Lends captured geometry while this cursor and its original packet remain resident.
    pub(super) fn geometry(&self) -> Option<&NativePasteGeometry> { self.geometry.as_ref() }

    /// 🚶 Advances one original packet operation after separately funding its phase transition.
    pub(super) fn advance(&mut self, packet: &mut ActionPacket, depth: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(PreludeStep, RetainedCloneProgress), ActionPacketFailure> {
        let before = effect.performed_boundary();
        let result = (|| {
            match self.phase {
                Phase::Ready => return Ok((PreludeStep::Ready, Default::default())),
                Phase::ArrayBlocked => return Ok((PreludeStep::ArrayBlocked, Default::default())),
                _ => {}
            }
            if !self.armed {
                let demand = RetirementDemand { copy_bytes: size_of::<Phase>() + size_of::<bool>(), depth: 1, ..Default::default() };
                if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units().map_err(ActionPacketFailure::Value)? < 1 || !effect.performed(1).map_err(ActionPacketFailure::Value)? {
                    return Ok((PreludeStep::Pending, Default::default()));
                }
                self.armed = true;
                return Ok((PreludeStep::Pending, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
            }
            let (next, progress) = match self.phase {
                Phase::Origin => { let (origin, p) = packet.advance_origin(effect).result?; (origin.map(|_| Phase::Admission), p) }
                Phase::Admission => { let (admitted, p) = packet.admit_coordinator(depth, effect).result?; (admitted.filter(|v| *v).map(|_| Phase::Coordinator), p) }
                Phase::Coordinator => { let (step, p) = packet.advance_coordinator(effect).result?; (match step { Some(PacketCoordinatorStep::Complete) => Some(Phase::Geometry), Some(PacketCoordinatorStep::ArrayReady) => Some(Phase::ArrayBlocked), _ => None }, p) }
                Phase::Geometry => { let (geometry, p) = packet.capture_geometry(effect).result?; if let Some(geometry) = geometry { self.geometry = Some(geometry); (Some(Phase::Ready), p) } else { (None, p) } }
                Phase::ArrayBlocked | Phase::Ready => unreachable!(),
            };
            if let Some(next) = next { self.phase = next; self.armed = false; }
            Ok((match self.phase { Phase::Ready => PreludeStep::Ready, Phase::ArrayBlocked => PreludeStep::ArrayBlocked, _ => PreludeStep::Pending }, progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("native prelude Work") }
    }
}
