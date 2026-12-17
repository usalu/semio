
/// ♻️ Returns one bounded release for the pointer or control awaiting publication.
pub fn close_canvas_pointer_parts_original(
    target: &mut Option<ScenePointerTarget>,
    hit_control: &mut Option<String>,
    effect: &mut RetainedAllocationEffect<'_>,
) -> Result<(bool, RetainedCloneProgress), ValueError> {
    if target.is_none() && hit_control.is_none() {
        return Ok((true, Default::default()));
    }
    let identity = target.as_mut().and_then(|owner| {
        let key = match &mut owner.key { NodeKey::Explicit(key) => Some(key), _ => None };
        [key, Some(&mut owner.surface_id), Some(&mut owner.window_id), Some(&mut owner.host_id)]
            .into_iter().flatten().find(|text| text.capacity() != 0)
    });
    let release = hit_control.as_ref().map(String::capacity)
        .or_else(|| identity.as_ref().map(|text| text.capacity())).unwrap_or(0);
    let copy = size_of::<Option<ScenePointerTarget>>() + size_of::<Option<String>>();
    if effect.grant().maximum_release_bytes < release || !pay(effect, copy, 1)? {
        return Ok((false, Default::default()));
    }
    if hit_control.is_some() {
        drop(hit_control.take());
    } else if let Some(text) = identity {
        drop(std::mem::take(text));
    } else {
        target.take();
    }
    Ok((target.is_none() && hit_control.is_none(), RetainedCloneProgress { released_bytes: release, ..receipt(copy) }))
}
