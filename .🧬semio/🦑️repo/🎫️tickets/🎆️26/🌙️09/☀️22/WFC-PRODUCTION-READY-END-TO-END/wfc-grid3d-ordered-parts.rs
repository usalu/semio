/// 📥 An ordered result fragment updates staging or completes the whole replacement.
pub enum FillCompletion {
    Staged(String),
    Ready(String),
}

/// 🧩 Advances the pending result only for the next contiguous part of the same stream.
pub fn admit_completed_part(pending: &str, incoming: &str, cell_count: usize) -> Option<FillCompletion> {
    let part = Grid3dFillPayload::decode(incoming.as_bytes()).filter(|part| part.done)?;
    let end = part.first.checked_add(part.count)? as usize;
    let width = code_width(part.tiles.len());
    if end > cell_count || part.cells.len() != (part.count as usize).checked_mul(width as usize)?.div_ceil(6) {
        return None;
    }
    let tail = unpack_codes(&part.cells, width, part.count as usize)?;
    if part.parts == 0 {
        return (part.part == 0 && part.first == 0).then(|| FillCompletion::Ready(incoming.into()));
    }
    if part.parts < 2 || part.part >= part.parts || part.count == 0 || part.parts as usize > cell_count {
        return None;
    }
    let same_stream = |held: &Grid3dFillPayload| {
        held.parts == part.parts && held.run == part.run && held.revision == part.revision
            && held.source_revision == part.source_revision && held.tiles == part.tiles
            && held.contradiction == part.contradiction && held.conflict == part.conflict
            && held.decided == part.decided
    };
    let held = Grid3dFillPayload::decode(pending.as_bytes()).filter(same_stream);
    if part.part == 0 {
        return (part.first == 0 && end < cell_count && held.is_none())
            .then(|| FillCompletion::Staged(incoming.into()));
    }
    let mut held = held.filter(|held| held.part.checked_add(1) == Some(part.part) && held.first.checked_add(held.count) == Some(part.first))?;
    let last = part.part + 1 == part.parts;
    if last != (end == cell_count) {
        return None;
    }
    let head = unpack_codes(&held.cells, width, held.count as usize)?;
    held.count = held.count.checked_add(part.count)?;
    held.cells = pack_codes(head.into_iter().chain(tail), width);
    (held.part, held.parts) = if last { (0, 0) } else { (part.part, part.parts) };
    let joined = String::from_utf8(held.encode()).ok()?;
    Some(if last { FillCompletion::Ready(joined) } else { FillCompletion::Staged(joined) })
}
