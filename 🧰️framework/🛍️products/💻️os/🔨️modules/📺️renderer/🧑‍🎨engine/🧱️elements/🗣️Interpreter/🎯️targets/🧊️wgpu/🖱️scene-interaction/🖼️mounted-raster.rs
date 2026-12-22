//! 🖼️ Original mounted canvas raster preparation.

#[path = "🧾️mounted-parser.rs"]
mod parser;
#[path = "🪟️mounted-surface.rs"]
mod surface;

pub(super) use surface::{ensure_surface, retire, retire_stale_keys, with_ready_keys};

use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{paged::Utf8Text, retirement::controlled::ControlledRetirement, OriginalRetirementFailure, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, SharedUtf8, ValueError};
use semio_renderer_wgpu_scene_state::{self as state, EscapedRasterSource, MountedRasterRowState, PendingRasterDecodeStatus, PendingRasterSurface, RasterDecodeMime, SharedRasterUri};
use semio_ui_wgpu_hosting::scene_slots::{ScenePaintCursor, ScenePaintStep};
use std::{mem::size_of, ops::Range};

fn progress(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn mounted_raster_offer_supported(host_bytes: usize, layer_bytes: usize, uri_bytes: usize) -> bool {
    host_bytes > 0 && layer_bytes > 0 && host_bytes.saturating_add(layer_bytes) <= state::RASTER_UPLOAD_KEY_BYTE_CAPACITY
        && (1..=state::RASTER_DATA_URI_BYTE_CAPACITY).contains(&uri_bytes)
}

fn classify<T: Utf8Text + ?Sized>(text: &T) -> Option<RasterDecodeMime> {
    let mut prefix = [0u8; 23];
    let mut length = 0;
    let mut chunk = 0;
    while length < prefix.len() {
        let Some(next) = text.text_chunk(chunk) else { break; };
        if next.is_empty() { break; }
        let count = next.len().min(prefix.len() - length);
        prefix[length..length + count].copy_from_slice(&next.as_bytes()[..count]);
        length += count;
        chunk += 1;
    }
    if prefix[..length].starts_with(b"data:image/png;base64,") { Some(RasterDecodeMime::Png) }
    else if prefix[..length].starts_with(b"data:image/jpeg;base64,") { Some(RasterDecodeMime::Jpeg) }
    else { None }
}

fn advance_item(cursor: &mut ScenePaintCursor, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if !cx.charge_retained_item(size_of::<usize>(), 0, 0)? { return Ok(false); }
    cursor.advance_item().map_err(|_| invalid("mounted raster row ordinal exhausted"))?;
    Ok(true)
}

fn admit_escape(surface: &mut PendingRasterSurface, source: &SharedUtf8, generation: u64, range: Range<usize>, decoded: usize, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    let overhead = size_of::<Option<ControlledRetirement<semio_framework_pack_json::JsonError>>>();
    let demand = RetirementDemand { copy_bytes: size_of::<Option<EscapedRasterSource>>().max(overhead), depth: 1, ..Default::default() };
    let _ = surface::act(cx, demand, 3, |effect| {
        if !effect.funds(demand, 3)? || !effect.performed(1)? { return Ok(((), Default::default())); }
        match EscapedRasterSource::admit(source, generation, range, decoded, parser::limits(), effect) {
            Ok(Some((owner, receipt))) => { surface.escaped_source = Some(owner); Ok(((), receipt)) },
            Ok(None) => Ok(((), Default::default())),
            Err(error) => { surface.roster_failure = Some(ControlledRetirement::retain(error)); Ok(((), progress(overhead))) },
        }
    })?;
    if surface.roster_failure.is_some() { return Err(invalid("escaped raster source refused").into()); }
    Ok(())
}

fn row_turn(surface: &mut PendingRasterSurface, source: &SharedUtf8, generation: u64, index: usize, range: &Range<usize>, host: &str, mime: RasterDecodeMime, cursor: &mut ScenePaintCursor, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let Some((result, performed)) = cx.with_original_source_effect(grant, |cx, effect| {
        let result = state::with_staged_mounted_raster_row(cx, source, generation, index, range, host, effect, |row, effect| {
            if !row.offer_outstanding() && row.status.is_none() {
                let result = row.begin_offer(mime, effect).map(|p| RetainedCloneStep::Progress(p.unwrap_or_default())).map_err(OriginalRetirementFailure::from);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            if row.offer_outstanding() && !row.offer_settled() { return row.poll_offer(surface, effect); }
            if row.offer_outstanding() {
                let result = row.finish_offer(effect).map(|p| RetainedCloneStep::Progress(p.unwrap_or_default())).map_err(OriginalRetirementFailure::from);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            let terminal = row.status.is_some_and(|status| status != PendingRasterDecodeStatus::Pending);
            if terminal {
                if cursor.item() == usize::MAX { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid("mounted raster row ordinal exhausted").into()), work: effect.performed_work() }); }
                let demand = RetirementDemand { copy_bytes: size_of::<usize>(), depth: 1, ..Default::default() };
                let result = match effect.funds(demand, 1).and_then(|funded| if funded { effect.performed(1) } else { Ok(false) }) {
                    Ok(true) => cursor.advance_item().map(|_| RetainedCloneStep::Progress(progress(demand.copy_bytes))).map_err(|_| OriginalRetirementFailure::from(invalid("mounted raster row ordinal exhausted"))),
                    Ok(false) => Ok(RetainedCloneStep::Progress(Default::default())),
                    Err(error) => Err(error.into()),
                };
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            let result = row.take_status(effect).map(|value| RetainedCloneStep::Progress(value.map_or_else(Default::default, |(_, receipt)| receipt))).map_err(OriginalRetirementFailure::from);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        match result {
            Ok(Some(poll)) => poll,
            Ok(None) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: effect.performed_work() }),
            Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: effect.performed_work() }),
        }
    })? else { return Ok(()); };
    let result = match result { RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())), RetainedWorkPoll::Complete(turn) => turn.result };
    semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
    Ok(())
}

/// ▶️ Prepares each indexed authored source under bounded, resumable custody.
pub(super) fn prepare(surface: &mut PendingRasterSurface, host: &str, source: &SharedUtf8, generation: u64, cursor: &mut ScenePaintCursor, cx: &mut StepContext<'_>) -> Result<ScenePaintStep, OriginalTurnFailure> {
    if (surface.mounted_roster.is_born() && !surface.mounted_roster.matches(source, generation)) || (!surface.mounted_roster.is_born() && !surface.mounted_roster.accepts_birth(source, generation, parser::limits())) {
        if !retire(surface, host, cx)? { return Ok(ScenePaintStep::Pending); }
    }
    if !parser::advance(surface, source, generation, cx)? { return Ok(ScenePaintStep::Pending); }
    if let Some(step) = retire_stale_keys(surface, generation, Some(source), cx)? { return Ok(step); }
    let index = cursor.item().checked_sub(1).ok_or_else(|| invalid("mounted raster cursor is not bound"))?;
    if state::mounted_raster_row_state(cx)? == MountedRasterRowState::Occupied { return Ok(ScenePaintStep::Pending); }
    if !cx.charge_work_units(host.len().saturating_add(1) as u64) { return Ok(ScenePaintStep::Pending); }
    if state::mounted_raster_row_host_matches(cx, host)? == Some(false) { return Ok(ScenePaintStep::Pending); }
    if state::mounted_raster_row_index(cx)?.is_some_and(|old| old != index) {
        if !matches!(state::cancel_owned_mounted_raster_row(surface, cx)?, InteractiveJobCloseStep::Complete { .. }) { return Ok(ScenePaintStep::Pending); }
    }
    let length = surface.mounted_roster.len(source, generation).ok_or_else(|| invalid("mounted raster roster changed"))?;
    if index >= length {
        if !surface.close_escaped_source(cx)? { return Ok(ScenePaintStep::Pending); }
        return Ok(ScenePaintStep::Complete);
    }
    if !cx.charge_work_units(2048) { return Ok(ScenePaintStep::Pending); }
    let (demand, work) = surface.mounted_roster.row_demand(source, generation, index)?;
    let Some((name, name_len, range, decoded)) = surface::act(cx, demand, work, |effect| {
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok((None, Default::default())); }
        let (layer, uri) = surface.mounted_roster.row(source, generation, index).ok_or_else(|| invalid("mounted raster row disappeared"))?;
        let (range, decoded) = match uri { SharedRasterUri::Range { range, .. } => (range, None), SharedRasterUri::Escaped { start, end, decoded_bytes } => (start..end, Some(decoded_bytes)) };
        let name = mounted_raster_offer_supported(host.len(), layer.len(), decoded.unwrap_or(range.len())).then(|| {
            let mut bytes = [0u8; state::RASTER_UPLOAD_KEY_BYTE_CAPACITY];
            bytes[..layer.len()].copy_from_slice(layer.as_bytes());
            bytes
        });
        Ok((Some((name, layer.len(), range, decoded)), Default::default()))
    })?.flatten() else { return Ok(ScenePaintStep::Pending); };
    let Some(name) = name else {
        let _ = advance_item(cursor, cx)?;
        return Ok(ScenePaintStep::Pending);
    };
    let layer = std::str::from_utf8(&name[..name_len]).map_err(|_| invalid("mounted raster layer encoding changed"))?;
    if let Some(owner) = surface.escaped_source.as_ref() {
        let same = owner.source_identity().is_some_and(|(held, original_generation, original_range)| held.same_allocation(source) && original_generation == generation && original_range == range);
        if !same && !surface.close_escaped_source(cx)? { return Ok(ScenePaintStep::Pending); }
        if !same { return Ok(ScenePaintStep::Pending); }
    }
    let mime = if let Some(decoded) = decoded {
        if surface.escaped_source.is_none() { admit_escape(surface, source, generation, range.clone(), decoded, cx)?; return Ok(ScenePaintStep::Pending); }
        if surface.escaped_source.as_ref().unwrap().selected_mime().is_none() {
            if !parser::advance_escaped(surface, cx)? { return Ok(ScenePaintStep::Pending); }
            let selected = classify(surface.escaped_source.as_ref().unwrap().decoded().unwrap());
            let Some(selected) = selected else { let _ = advance_item(cursor, cx)?; return Ok(ScenePaintStep::Pending); };
            let demand = RetirementDemand { copy_bytes: size_of::<Option<RasterDecodeMime>>(), depth: 1, ..Default::default() };
            let _ = surface::act(cx, demand, 1, |effect| surface.escaped_source.as_mut().unwrap().select_mime(selected, effect).map(|p| ((), p.unwrap_or_default())))?;
            return Ok(ScenePaintStep::Pending);
        }
        let selected = surface.escaped_source.as_ref().unwrap().selected_mime().unwrap();
        if !surface.escaped_source.as_ref().unwrap().boxed_ready() && !surface.escaped_source.as_ref().unwrap().boxed_attached() {
            let (demand, work) = EscapedRasterSource::box_demand();
            let _ = surface::act(cx, demand, work, |effect| surface.escaped_source.as_mut().unwrap().box_decoded(effect).map(|p| ((), p.unwrap_or_default())))?;
            return Ok(ScenePaintStep::Pending);
        }
        selected
    } else {
        let Some(selected) = classify(source.as_str().get(range.clone()).ok_or_else(|| invalid("mounted raster range changed"))?) else { let _ = advance_item(cursor, cx)?; return Ok(ScenePaintStep::Pending); };
        selected
    };
    match state::mounted_raster_row_state(cx)? {
        MountedRasterRowState::Vacant | MountedRasterRowState::Building => {
            let (demand, work) = state::mounted_raster_row_stage_demand(host, layer);
            let _ = surface::act(cx, demand, work, |effect| state::stage_mounted_raster_row(host, layer, source, generation, index, range, effect))?;
        },
        MountedRasterRowState::Ready => row_turn(surface, source, generation, index, &range, host, mime, cursor, cx)?,
        MountedRasterRowState::Closing => { let _ = state::close_owned_mounted_raster_row(cx)?; },
        MountedRasterRowState::Occupied => {},
    }
    Ok(ScenePaintStep::Pending)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mounted_raster_admission_checks_the_key_and_data_extent() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️tests/mounted-offer.json")).unwrap();
        for row in rows {
            let host = row["host"].as_str().unwrap();
            let layer = row["layer"].as_str().unwrap();
            let uri_bytes = row["uriBytes"].as_u64().unwrap() as usize;
            assert_eq!(mounted_raster_offer_supported(host.len(), layer.len(), uri_bytes), row["supported"].as_bool().unwrap(), "{row}");
        }
    }

    struct Segmented<'a>(&'a [&'a str]);
    impl Utf8Text for Segmented<'_> {
        fn text_bytes(&self) -> usize { self.0.iter().map(|chunk| chunk.len()).sum() }
        fn text_chunk_count(&self) -> usize { self.0.len() }
        fn text_chunk(&self, index: usize) -> Option<&str> { self.0.get(index).copied() }
    }

    #[test]
    fn authored_uri_fixtures_match_json_oracle_for_segmented_prefixes() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️mounted-source.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let rows: Vec<Vec<String>> = serde_json::from_str(case["wire"].as_str().unwrap()).unwrap();
            let uri = rows[0][1].as_str();
            assert_eq!(uri, case["uri"].as_str().unwrap());
            let expected = match case["kind"].as_str().unwrap() { "png" => Some(RasterDecodeMime::Png), "jpeg" => Some(RasterDecodeMime::Jpeg), _ => None };
            assert_eq!(classify(uri), expected);
            let chunks: Vec<&str> = uri.char_indices().map(|(index, ch)| &uri[index..index + ch.len_utf8()]).collect();
            assert_eq!(classify(&Segmented(&chunks)), expected);
        }
    }
}
