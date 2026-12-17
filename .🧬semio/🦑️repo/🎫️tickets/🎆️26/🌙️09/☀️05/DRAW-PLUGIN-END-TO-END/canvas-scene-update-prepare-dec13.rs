use semio_framework_value::{RetainedAllocationEffect, ValueError};
use semio_ui_declaration::ui::UiComponentSceneNode;
use semio_ui_theme::geometry::Rect;
use std::mem::size_of;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CanvasScenePrepareStep { Pending, Ready, Stale }

pub enum CanvasScenePrepareBegin {
    Pending,
    Preparing(CanvasSceneUpdatePrepare),
    Refused(CanvasSceneAdmission),
}

/// 🏗️ Retains the eventual mount and camera update while each owned string is admitted.
pub struct CanvasSceneUpdatePrepare {
    update: Option<CanvasSceneUpdate>,
    controller_source: Option<(usize,usize)>,
    field: u8,
    closing: bool,
}

const PREPARE_FIELDS: u8 = 10;

fn pointer_without_text(owner:&ScenePointerTarget) -> ScenePointerTarget {
    ScenePointerTarget {
        document_id:owner.document_id, host_id:String::new(), window_id:String::new(), surface_id:String::new(),
        kind:owner.kind, node:owner.node, window_generation:owner.window_generation,
        component_generation:owner.component_generation,
        key:match &owner.key {
            NodeKey::Explicit(_) => NodeKey::Explicit(String::new()),
            NodeKey::Positional(a,b) => NodeKey::Positional(*a,*b),
        },
    }
}

fn prepare_field<'a>(update:&'a mut CanvasSceneUpdate, controller:&'a str, field:u8)
    -> Option<(&'a str, &'a mut String)> {
    if field==9 { return Some((controller,update.controller.as_mut()?)); }
    let mount=update.new_mount.as_mut()?;
    if field==0 { return Some((&update.owner.host_id,&mut mount.key)); }
    let index=usize::from((field-1)%4);
    let owner=if field<=4 {mount.mount.as_mut()?} else {mount.camera.as_mut()?};
    Some((pointer_texts(&update.owner).nth(index)?.as_str(),pointer_texts_mut(owner).nth(index)?))
}

fn admitted_copy(effect:&mut RetainedAllocationEffect<'_>,bytes:usize,allocation:usize) -> Result<bool,ValueError> {
    let grant=effect.grant();
    if grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_copy_bytes<bytes
        || grant.maximum_capacity_bytes<allocation || allocation!=0 && effect.actual().is_some() {
        return Ok(false);
    }
    effect.performed(1 + allocation as u64)
}

impl CanvasSceneUpdatePrepare {
    /// 📸 Captures the accepted base and prepares private owners for missing mount state.
    pub fn begin_original(owner:&mut Option<ScenePointerTarget>,scene:&UiComponentSceneNode,inner:Rect,
        effect:&mut RetainedAllocationEffect<'_>)
        -> Result<(CanvasScenePrepareBegin,RetainedCloneProgress),ValueError> {
        use CanvasScenePrepareBegin::{Pending,Preparing,Refused};
        let Some(target)=owner.as_ref() else { return Ok((Refused(CanvasSceneAdmission::Invalid),Default::default())); };
        let Some(canvas)=scene.canvas_2d.as_ref() else { return Ok((Refused(CanvasSceneAdmission::Invalid),Default::default())); };
        if pointer_texts(target).any(|text|text.len()>SCENE_SURFACE_ID_BYTE_CAPACITY) {
            return Ok((Refused(CanvasSceneAdmission::Capacity),Default::default()));
        }
        if target.host_id!=scene.host_id || target.surface_id!=scene.surface_id || target.kind!=scene.component_kind {
            return Ok((Refused(CanvasSceneAdmission::Stale),Default::default()));
        }
        let authored=Viewport { x:canvas.camera_x as f32,y:canvas.camera_y as f32,zoom:canvas.zoom as f32 };
        let base=match observe_canvas_scene(target,authored) {
            None => return Ok((Pending,Default::default())),
            Some(Err(fault)) => return Ok((Refused(fault),Default::default())),
            Some(Ok(base)) => base,
        };
        let framing=canvas.framing.as_ref().filter(|request|Some(request.revision)!=base.revision)
            .and_then(|request|request.fit(f64::from(inner.w),f64::from(inner.h)).map(|camera| {
                (request.revision,Viewport { x:camera.x as f32,y:camera.y as f32,zoom:camera.zoom as f32 })
            })).filter(|(_,viewport)|valid_viewport(*viewport));
        let changed=framing.is_some();
        if changed && (scene.controller_id.is_empty() || scene.controller_id.len()>SCENE_SURFACE_ID_BYTE_CAPACITY) {
            return Ok((Refused(CanvasSceneAdmission::Capacity),Default::default()));
        }

        let bytes=size_of::<Self>();
        if !admitted_copy(effect,bytes,0)? { return Ok((Pending,Default::default())); }
        let new_mount=(base.mount_missing||base.camera_missing).then(||CanvasNewMountOwners {
            key:String::new(), mount:base.mount_missing.then(||pointer_without_text(target)),
            camera:base.camera_missing.then(||pointer_without_text(target)),
        });
        let (revision,viewport)=framing.map_or((base.revision,base.viewport),|(revision,viewport)|(Some(revision),viewport));
        let controller_source=changed.then(||(scene.controller_id.as_ptr() as usize,scene.controller_id.len()));
        let field=if new_mount.is_none() && !changed { PREPARE_FIELDS } else { 0 };
        let update=CanvasSceneUpdate {
            owner:owner.take().expect("admitted Canvas scene owner"), base, viewport, revision,
            controller:changed.then(String::new), new_mount, retired_controller:None,
        };
        Ok((Preparing(Self { update:Some(update), controller_source, field, closing:false }),
            RetainedCloneProgress { copied_items:1,copied_bytes:bytes,..Default::default() }))
    }

    /// 🧵 Copies one admitted mount or controller string while preserving any partial owner.
    pub fn step_original(&mut self,scene:&UiComponentSceneNode,effect:&mut RetainedAllocationEffect<'_>)
        -> Result<(CanvasScenePrepareStep,RetainedCloneProgress),ValueError> {
        use CanvasScenePrepareStep::{Pending,Ready,Stale};
        let Some(update)=self.update.as_mut() else { return Ok((Stale,Default::default())); };
        if self.closing || update.owner.host_id!=scene.host_id || update.owner.surface_id!=scene.surface_id
            || self.controller_source.is_some_and(|expected|expected!=(scene.controller_id.as_ptr() as usize,scene.controller_id.len()))
        {
            return Ok((Stale,Default::default()));
        }
        if self.field==PREPARE_FIELDS { return Ok((Ready,Default::default())); }

        for field in self.field..PREPARE_FIELDS {
            let Some((source,destination))=prepare_field(update,&scene.controller_id,field) else { continue; };
            let allocation=source.len();
            let bytes=allocation+size_of::<String>()+size_of::<u8>();
            if !admitted_copy(effect,bytes,allocation)? { return Ok((Pending,Default::default())); }
            let mut text=String::new();
            if allocation!=0 {
                *effect.actual()=Some(0);
                text.try_reserve_exact(allocation).map_err(|_|ValueError::invariant("Canvas scene identity allocation was refused"))?;
                text.push_str(source);
                *effect.actual()=Some(text.capacity());
            }
            let capacity=text.capacity();
            *destination=text;
            self.field=field+1;
            return Ok((Pending,RetainedCloneProgress { copied_items:1,copied_bytes:bytes,retained_capacity_bytes:capacity,..Default::default() }));
        }
        if !admitted_copy(effect,size_of::<u8>(),0)? { return Ok((Pending,Default::default())); }
        self.field=PREPARE_FIELDS;
        Ok((Ready,RetainedCloneProgress { copied_items:1,copied_bytes:size_of::<u8>(),..Default::default() }))
    }

    /// 📤 Transfers a complete update to the exact private painter owner.
    pub fn take_ready_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)
        -> Result<Option<(CanvasSceneUpdate,RetainedCloneProgress)>,ValueError> {
        let bytes=size_of::<CanvasSceneUpdate>();
        if self.closing || self.field!=PREPARE_FIELDS || self.update.is_none() || !admitted_copy(effect,bytes,0)? {
            return Ok(None);
        }
        Ok(self.update.take().map(|update|(update,RetainedCloneProgress { copied_items:1,copied_bytes:bytes,..Default::default() })))
    }

    /// ♻️ Closes a partially prepared update through the existing one-string retirement frontier.
    pub fn close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)
        -> Result<(bool,RetainedCloneProgress),ValueError> {
        let Some(update)=self.update.as_mut() else { return Ok((true,Default::default())); };
        if !self.closing {
            let bytes=size_of::<bool>();
            if !admitted_copy(effect,bytes,0)? { return Ok((false,Default::default())); }
            self.closing=true;
            return Ok((false,RetainedCloneProgress { copied_items:1,copied_bytes:bytes,..Default::default() }));
        }
        if let Some(demand)=update.next_close_demand() {
            if effect.grant().maximum_release_bytes<demand.maximum_release_bytes
                || !admitted_copy(effect,demand.maximum_copy_bytes,0)? {
                return Ok((false,Default::default()));
            }
            let progress=update.close_step(demand).ok_or_else(||ValueError::invariant("Canvas mount retirement changed its quoted text"))?;
            return Ok((false,progress));
        }
        let bytes=size_of::<CanvasSceneUpdate>();
        if !admitted_copy(effect,bytes,0)? { return Ok((false,Default::default())); }
        self.update=None;
        Ok((true,RetainedCloneProgress { copied_items:1,copied_bytes:bytes,..Default::default() }))
    }
}
