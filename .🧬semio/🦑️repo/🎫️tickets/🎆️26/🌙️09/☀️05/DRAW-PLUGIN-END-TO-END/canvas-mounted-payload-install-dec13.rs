/// 🧷 Reports one private mounted payload handoff.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CanvasMountedInstallStep {
    Pending,
    Installed,
    Stale,
    Refused,
}

/// 🪪 Moves already funded owners into an open frame after checking its exact paint slot.
pub fn install_mounted_canvas_payload(
    output: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput,
    spare: &mut Option<Box<CanvasMountedFrameEffects>>,
    incoming: &mut Option<Box<dyn CanvasMountedPayload>>,
    slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>,
    window_id: &str,
    window_generation: u64,
    effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
) -> Result<(CanvasMountedInstallStep, RetainedCloneProgress), semio_framework_value::ValueError> {
    use CanvasMountedInstallStep::{Installed, Pending, Refused, Stale};
    use std::mem::size_of;

    let Some(payload) = incoming.as_deref() else { return Ok((Refused, Default::default())); };
    if !payload.matches_slot(slot) || !payload.acceptance_update().is_some_and(|update| {
        update.owner.window_id == window_id && update.owner.window_generation == window_generation
    }) {
        return Ok((Stale, Default::default()));
    }

    let first = output.can_install();
    let target = if first {
        let Some(target) = spare.as_deref_mut() else { return Ok((Pending, Default::default())); };
        if target.len != 0 { return Ok((Refused, Default::default())); }
        target
    } else {
        let Some(target) = output.get_mut::<CanvasMountedFrameEffects>() else {
            return Ok((Refused, Default::default()));
        };
        target
    };
    if !target.can_push() || target.matches(slot) {
        return Ok((Refused, Default::default()));
    }

    let items = 1 + usize::from(first);
    let bytes = size_of::<Option<Box<dyn CanvasMountedPayload>>>() + size_of::<usize>()
        + usize::from(first) * size_of::<Option<Box<dyn SceneFrameEffects>>>();
    let quote = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: bytes, maximum_depth: 1, ..Default::default() };
    if !covers(effect.grant(), quote) || !effect.performed((target.len + items) as u64)? {
        return Ok((Pending, Default::default()));
    }

    target.slots[target.len] = incoming.take();
    target.len += 1;
    if first {
        let installed = output.install_from(spare);
        debug_assert!(installed);
    }
    Ok((Installed, RetainedCloneProgress { copied_items: items, copied_bytes: bytes, ..Default::default() }))
}
