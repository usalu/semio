from pathlib import Path
from difflib import unified_diff
root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
ticket=Path(__file__).parent
patch=[]
def edit(path, old, new):
 before=path.read_text()
 if before.count(old)!=1: raise ValueError(f"anchor {path}")
 after=before.replace(old,new,1)
 patch.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile=f"a/{path}",tofile=f"b/{path}"))
edit(root/"⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📤️picker.rs","    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 || grant.maximum_depth < 2 || !quote.fits(grant) { return Ok(false); }","    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < semio_plugin_decl_media::original_media::RawMediaIntent::ISSUE_WORK.saturating_add(3) || grant.maximum_depth < 2 || !quote.fits(grant) { return Ok(false); }")
edit(root/"📜️declaration/🎞️media/📥️original-media/🧾️picker.rs","        if !Self::pay_route(cx, phase == Phase::Cancel)? { return Ok(reject(ResultCode::Retry)); }","        if let Control::Begin { name, media_type } = control {\n            let Some(extra) = super::metadata::OriginalMediaMetadata::copy_work(name, media_type) else { return Ok(reject(ResultCode::Refused)); };\n            if cx.fuel_remaining() < OriginalMediaPickerIntent::<T>::ISSUE_WORK.saturating_add(extra).saturating_add(1) { return Ok(reject(ResultCode::Retry)); }\n        }\n        if !Self::pay_route(cx, phase == Phase::Cancel)? { return Ok(reject(ResultCode::Retry)); }")
(ticket/"image-picker-work-guards-candidate.patch").write_text("".join(patch))
