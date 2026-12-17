
/// 🧱 Holds paid backing for one grouped Canvas payload before its painter is ready.
pub struct CanvasMountedPainterSlot(Option<Box<std::mem::MaybeUninit<CanvasGroupedMountedScene>>>);

fn reserve_canvas_box<T>(effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,initialized:bool)
    -> Result<Option<(Box<std::mem::MaybeUninit<T>>,RetainedCloneProgress)>,semio_framework_value::ValueError> {
    use std::{alloc::{Layout,alloc},mem::{MaybeUninit,size_of},ptr::NonNull};
    let layout=Layout::new::<MaybeUninit<T>>();
    let copy=size_of::<Box<MaybeUninit<T>>>()+usize::from(initialized)*layout.size();
    let grant=effect.grant();
    if grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_copy_bytes<copy
        || grant.maximum_capacity_bytes<layout.size() || effect.actual().is_some() || !effect.performed(1)? {
        return Ok(None);
    }
    *effect.actual()=Some(0);
    let Some(pointer)=NonNull::new(unsafe { alloc(layout) }.cast::<MaybeUninit<T>>()) else {
        return Err(semio_framework_value::ValueError::invariant("Canvas mount backing allocation was refused"));
    };
    let slot=unsafe { Box::from_raw(pointer.as_ptr()) };
    *effect.actual()=Some(layout.size());
    Ok(Some((slot,RetainedCloneProgress { copied_items:1,copied_bytes:copy,retained_capacity_bytes:layout.size(),..Default::default() })))
}

/// 🧺 Reserves an empty frame container under the original allocation effect.
pub fn reserve_canvas_mounted_container(effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)
    -> Result<Option<(Box<CanvasMountedFrameEffects>,RetainedCloneProgress)>,semio_framework_value::ValueError>
{
    Ok(reserve_canvas_box::<CanvasMountedFrameEffects>(effect,true)?.map(|(mut slot,progress)| {
        slot.write(CanvasMountedFrameEffects::new());
        (unsafe { slot.assume_init() },progress)
    }))
}

impl CanvasMountedPainterSlot {
    /// 📥 Admits the exact payload allocation before obtaining the private painter.
    pub fn reserve_original(effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)
        -> Result<Option<(Self,RetainedCloneProgress)>,semio_framework_value::ValueError>
    {
        Ok(reserve_canvas_box(effect,false)?.map(|(slot,progress)|(Self(Some(slot)),progress)))
    }

    /// 📦 Writes already admitted painter and camera owners into the private payload.
    pub fn fill_original(
        &mut self,
        painter:&mut Option<CanvasGroupPainter>,
        update:&mut Option<CanvasSceneUpdate>,
        hit_control:&mut Option<String>,
        bounds:Rect,
        effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<Option<(Box<dyn CanvasMountedPayload>,RetainedCloneProgress)>,semio_framework_value::ValueError> {
        use std::mem::size_of;
        let (Some(paint),Some(scene),Some(control))=(painter.as_ref(),update.as_ref(),hit_control.as_ref()) else { return Ok(None); };
        if !paint.matches_frame(bounds,scene.viewport) || control.as_str()!=scene.owner.host_id {
            return Err(semio_framework_value::ValueError::invariant("Canvas payload inputs belong to another scene"));
        }
        let bytes=size_of::<CanvasGroupedMountedScene>()+size_of::<Box<dyn CanvasMountedPayload>>();
        let grant=effect.grant();
        if self.0.is_none() || grant.maximum_items==0 || grant.maximum_depth==0
            || grant.maximum_copy_bytes<bytes || !effect.performed(1)? {
            return Ok(None);
        }
        let mut slot=self.0.take().expect("paid Canvas painter slot");
        slot.write(CanvasGroupedMountedScene::new(
            painter.take().expect("paid Canvas painter"),
            update.take().expect("paid Canvas scene update"),
            bounds,
            hit_control.take().expect("paid Canvas hit target"),
        ));
        let payload:Box<dyn CanvasMountedPayload>=unsafe { slot.assume_init() };
        Ok(Some((payload,RetainedCloneProgress { copied_items:1,copied_bytes:bytes,..Default::default() })))
    }

    /// ♻️ Returns a reserved slot if its private painter never crossed the install boundary.
    pub fn close_original(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)
        -> Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError>
    {
        if self.0.is_none() { return Ok((true,Default::default())); }
        let bytes=std::mem::size_of::<CanvasGroupedMountedScene>();
        let grant=effect.grant();
        if grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_release_bytes<bytes || !effect.performed(1)? {
            return Ok((false,Default::default()));
        }
        drop(self.0.take());
        Ok((true,RetainedCloneProgress { copied_items:1,released_bytes:bytes,..Default::default() }))
    }
}

impl Drop for CanvasMountedPainterSlot {
    fn drop(&mut self) {
        assert!(self.0.is_none() || std::thread::panicking(), "Canvas mount slot must retire its backing");
    }
}
