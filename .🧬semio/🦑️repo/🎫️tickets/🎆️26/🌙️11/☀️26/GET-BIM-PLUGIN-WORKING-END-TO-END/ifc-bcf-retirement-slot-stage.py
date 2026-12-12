from pathlib import Path
import difflib,hashlib
source=Path("🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🔄️field-update/🦀️.rs")
before=source.read_text()
addition='''
/// ♻️ Keeps a typed original in custody until its funded retirement is complete.
pub(crate) fn close_owned_slot<T: semio_framework_value::retirement::RetireOwned>(
    source: &mut Option<T>,
    retiring: &mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<T>>,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<bool, InferenceWorkFailure> {
    use semio_framework_value::RetainedCloneProgress;
    if let Some(owner) = retiring.as_mut() {
        if !owner.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.selected_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
            return Ok(false);
        }
        let bytes = std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<T>>>();
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        retiring.take();
        return Ok(false);
    }
    if source.is_none() { return Ok(true); }
    let bytes = std::mem::size_of::<Option<T>>();
    let grant = cx.retained_grant();
    if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    let original = source.take().expect("checked original");
    match semio_framework_value::retirement::controlled::ControlledRetirement::new(original) {
        Ok(owner) => *retiring = Some(owner),
        Err((error, original)) => { *source = Some(original); return Err(error.into()); }
    }
    Ok(false)
}
'''
after=before+addition
patch=''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile='a/'+str(source),tofile='b/'+str(source)))
out=Path(__file__).parent/'🗑️generated'/'ifc-bcf-retirement-slot-draft.patch'
out.write_text(patch)
print('pre',hashlib.sha256(before.encode()).hexdigest(),'post',hashlib.sha256(after.encode()).hexdigest(),'patch',hashlib.sha256(patch.encode()).hexdigest())
