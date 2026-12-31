
/// 📌️ Resolves one previously selected underlay by its stable identifier.
pub fn placed_by_id<'a>(snapshot: &'a ModelSnapshot, id: &'a str) -> Option<Placed<'a>> {
    let underlay = snapshot.underlays.get(id)?;
    let content = &snapshot.underlay_files.get(underlay.file.as_str())?.content;
    let offset = match content {
        UnderlayContent::Drawing { offset, .. } => [offset.x, offset.y],
        UnderlayContent::Picture { .. } => [0.0, 0.0],
    };
    let placement = Placement { position: [underlay.position.x, underlay.position.y], rotation: underlay.rotation, scale: underlay.scale, offset };
    Some(Placed { id, underlay, content, placement })
}
