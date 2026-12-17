
use std::mem::{size_of, take};
use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{DslValue,RetainedAllocationEffect,ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;

/// 🖼️ Moves a wire asset and its source into the private raster directory.
pub fn take_canvas_raster_source(
    owner:&mut ControlledRetirement<DslValue>,
    effect:&mut RetainedAllocationEffect<'_>,
) -> Result<Option<((String,String),RetainedCloneProgress)>,ValueError> {
    let Some(DslValue::Array(items))=owner.original_slot_mut().and_then(Option::as_mut) else {
        return Err(ValueError::invariant("Canvas raster source needs an original pair owner"));
    };
    let [DslValue::String(asset),DslValue::String(source)]=items.as_mut_slice() else {
        return Err(ValueError::invariant("Canvas raster source pair requires exactly two strings"));
    };
    if asset.is_empty() || source.is_empty() {
        return Err(ValueError::invariant("Canvas raster source pair was empty or already transferred"));
    }
    let bytes=size_of::<(String,String)>();
    let grant=effect.grant();
    if grant.maximum_items==0 || grant.maximum_copy_bytes<bytes || grant.maximum_depth==0 || !effect.performed(1)? {
        return Ok(None);
    }
    Ok(Some(((take(asset),take(source)),RetainedCloneProgress { copied_items:1,copied_bytes:bytes,..Default::default() })))
}
