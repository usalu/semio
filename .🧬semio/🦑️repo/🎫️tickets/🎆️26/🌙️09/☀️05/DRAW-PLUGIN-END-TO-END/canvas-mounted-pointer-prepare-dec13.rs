//! 🪪 Admits the mounted Canvas pointer identity before private camera preparation.
use super::{CanvasMountedSourceClaim, CanvasSourceAcquireStep as Step, pay, receipt};
use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{RetainedAllocationEffect, ValueError};
use semio_renderer_wgpu_contracts::{ScenePointerTarget, SCENE_SURFACE_ID_BYTE_CAPACITY};
use semio_ui_declaration::ui::{SurfaceKind, UiComponentSceneNode};
use semio_ui_retained_tree::tree::NodeKey;
use semio_ui_wgpu_hosting::scene_slots::{SceneSlot, SlotContent};
use std::alloc::{Layout, alloc};
use std::mem::{ManuallyDrop, size_of};

/// 🪪 Retains the exact private mount identity and hit control until their funded transfer.
pub struct CanvasMountedPointerPrepare {
    claim: CanvasMountedSourceClaim,
    target: ManuallyDrop<Option<ScenePointerTarget>>,
    hit_control: ManuallyDrop<String>,
    field: u8,
}

fn validated_scene<'a>(
    claim: CanvasMountedSourceClaim,
    slot: &'a SceneSlot<'_>,
    window_generation: u64,
    candidate_document_generation: u64,
) -> Option<&'a UiComponentSceneNode> {
    if slot.node != claim.node || slot.document_id != Some(claim.document)
        || slot.component_generation != claim.component_generation
        || slot.content_revision != claim.content_revision || window_generation != claim.window_generation
        || candidate_document_generation != claim.document_generation
    {
        return None;
    }
    let SlotContent::Scene(scene) = &slot.content else { return None };
    (scene.component_kind == SurfaceKind::Canvas2d).then_some(*scene)
}

fn copy_identity(source: &str, metadata_bytes: usize, effect: &mut RetainedAllocationEffect<'_>)
    -> Result<Option<(String, RetainedCloneProgress)>, ValueError>
{
    let allocation = source.len();
    let copy = metadata_bytes + allocation;
    if effect.grant().maximum_capacity_bytes < allocation || allocation != 0 && effect.actual().is_some()
        || !pay(effect, copy, 1 + allocation as u64)?
    {
        return Ok(None);
    }
    let text = if allocation == 0 {
        String::new()
    } else {
        let layout = Layout::array::<u8>(allocation).map_err(|_| ValueError::invariant("Canvas pointer identity layout"))?;
        let pointer = unsafe { alloc(layout) };
        *effect.actual() = Some(if pointer.is_null() { 0 } else { allocation });
        if pointer.is_null() {
            return Err(ValueError::invariant("Canvas pointer identity allocation refused").with_retained_progress(receipt(copy)));
        }
        unsafe { pointer.copy_from_nonoverlapping(source.as_ptr(), allocation) };
        let bytes = unsafe { Vec::from_raw_parts(pointer, allocation, allocation) };
        unsafe { String::from_utf8_unchecked(bytes) }
    };
    Ok(Some((text, RetainedCloneProgress { retained_capacity_bytes: allocation, ..receipt(copy) })))
}

impl CanvasMountedPointerPrepare {
    /// 📥 Admits the pointer header while retaining an exact source claim for every later copy.
    pub fn begin_original(
        claim: CanvasMountedSourceClaim,
        slot: &SceneSlot<'_>,
        window_id: &str,
        window_generation: u64,
        candidate_document_generation: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let scene = validated_scene(claim, slot, window_generation, candidate_document_generation)
            .ok_or_else(|| ValueError::invariant("mounted Canvas pointer source changed"))?;
        let key = match slot.key {
            NodeKey::Explicit(key) => {
                if key.len() > SCENE_SURFACE_ID_BYTE_CAPACITY {
                    return Err(ValueError::invariant("mounted Canvas pointer key exceeds its limit"));
                }
                NodeKey::Explicit(String::new())
            }
            NodeKey::Positional(parent, index) => NodeKey::Positional(*parent, *index),
        };
        if [scene.host_id.as_str(), window_id, scene.surface_id.as_str()].iter()
            .any(|id| id.is_empty() || id.len() > SCENE_SURFACE_ID_BYTE_CAPACITY)
        {
            return Err(ValueError::invariant("mounted Canvas pointer identity exceeds its limit"));
        }
        let Some((window_id, progress)) = copy_identity(window_id, size_of::<Self>(), effect)? else {
            return Ok(None);
        };
        let target = ScenePointerTarget {
            document_id: claim.document, host_id: String::new(), window_id, surface_id: String::new(),
            kind: scene.component_kind, node: claim.node, key,
            window_generation: claim.window_generation, component_generation: claim.component_generation,
        };
        Ok(Some((Self {
            claim, target: ManuallyDrop::new(Some(target)), hit_control: ManuallyDrop::new(String::new()), field: 0,
        }, progress)))
    }

    /// 🧵 Funds one complete identity copy from the original candidate scene.
    pub fn step_original(
        &mut self,
        slot: &SceneSlot<'_>,
        window_id: &str,
        window_generation: u64,
        candidate_document_generation: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Step, RetainedCloneProgress), ValueError> {
        let Some(scene) = validated_scene(self.claim, slot, window_generation, candidate_document_generation) else {
            return Ok((Step::Stale, Default::default()));
        };
        let Some(target) = self.target.as_mut() else { return Ok((Step::Closed, Default::default())); };
        if target.window_id != window_id {
            return Ok((Step::Stale, Default::default()));
        }
        let (source, destination) = match self.field {
            0 => (scene.host_id.as_str(), &mut target.host_id),
            1 => (scene.surface_id.as_str(), &mut target.surface_id),
            2 => match (slot.key, &mut target.key) {
                (NodeKey::Explicit(source), NodeKey::Explicit(owned)) => (source.as_str(), owned),
                (NodeKey::Positional(parent, index), NodeKey::Positional(old_parent, old_index))
                    if parent == old_parent && index == old_index => ("", &mut *self.hit_control),
                _ => return Ok((Step::Stale, Default::default())),
            },
            3 => (scene.host_id.as_str(), &mut *self.hit_control),
            _ => return Ok((Step::Ready, Default::default())),
        };
        if source.len() > SCENE_SURFACE_ID_BYTE_CAPACITY || !destination.is_empty() {
            return Ok((Step::Stale, Default::default()));
        }
        let Some((text, progress)) = copy_identity(source, size_of::<String>() + size_of::<u8>(), effect)? else {
            return Ok((Step::Pending, Default::default()));
        };
        *destination = text;
        self.field += 1;
        Ok((Step::Pending, progress))
    }

    /// 📤 Transfers the complete privately owned pointer identity and its matching hit control.
    pub fn take_ready_original(
        &mut self,
        slot: &SceneSlot<'_>,
        window_id: &str,
        window_generation: u64,
        candidate_document_generation: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<((ScenePointerTarget, String), RetainedCloneProgress)>, ValueError> {
        let Some(target) = self.target.as_ref().filter(|_| self.field == 4) else { return Ok(None); };
        let scene = validated_scene(self.claim, slot, window_generation, candidate_document_generation)
            .ok_or_else(|| ValueError::invariant("mounted Canvas pointer source changed before takeover"))?;
        if target.window_id != window_id || target.key != *slot.key || target.host_id != scene.host_id || target.surface_id != scene.surface_id {
            return Err(ValueError::invariant("mounted Canvas pointer identity changed before takeover"));
        }
        let copy = size_of::<Option<ScenePointerTarget>>() + size_of::<(ScenePointerTarget, String)>();
        if !pay(effect, copy, 1)? {
            return Ok(None);
        }
        let target = self.target.take().expect("checked mounted Canvas pointer");
        Ok(Some(((target, std::mem::take(&mut *self.hit_control)), receipt(copy))))
    }

    /// ♻️ Returns one bounded allocation receipt before clearing this private pointer.
    pub fn close_original(&mut self, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(bool, RetainedCloneProgress), ValueError>
    {
        let Some(target) = self.target.as_mut() else { return Ok((true, Default::default())); };
        let key = match &mut target.key { NodeKey::Explicit(key) => Some(key), _ => None };
        let text = [Some(&mut *self.hit_control), key, Some(&mut target.surface_id), Some(&mut target.window_id), Some(&mut target.host_id)]
            .into_iter().flatten().find(|text| text.capacity() != 0);
        let release = text.as_ref().map_or(0, |text| text.capacity());
        let copy = size_of::<Option<ScenePointerTarget>>() + size_of::<String>();
        if effect.grant().maximum_release_bytes < release || !pay(effect, copy, 1)? {
            return Ok((false, Default::default()));
        }
        if let Some(text) = text {
            drop(std::mem::take(text));
            return Ok((false, RetainedCloneProgress { released_bytes: release, ..receipt(copy) }));
        }
        self.target.take();
        Ok((true, receipt(copy)))
    }
}

impl Drop for CanvasMountedPointerPrepare {
    fn drop(&mut self) {
        assert!(self.target.is_none() || std::thread::panicking(), "mounted Canvas pointer requires original retirement");
    }
}
