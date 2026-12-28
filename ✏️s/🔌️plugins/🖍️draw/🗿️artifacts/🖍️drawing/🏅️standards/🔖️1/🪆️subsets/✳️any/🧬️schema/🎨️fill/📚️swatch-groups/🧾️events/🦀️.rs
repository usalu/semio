//! 🧾️ The persisted swatch events: what each does to the groups and the events that undo it; twin of `🟦️.ts`.
use super::{apply_swatch_operation, Swatch, SwatchGroup, SwatchOperation, SwatchRefusal};

/// 📍️ A swatch and where it goes.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedSwatch {
    pub group: String,
    pub index: usize,
    pub swatch: Swatch,
}

/// 🧾️ One event of the swatch library. Indices count positions and are clamped; `MoveSwatch.index` counts without the moved swatch.
#[derive(Clone, Debug, PartialEq)]
pub enum SwatchEvent {
    CreateGroup { group: SwatchGroup, index: usize },
    DeleteGroup { id: String },
    RenameGroup { id: String, name: String },
    CreateSwatches { swatches: Vec<PlacedSwatch> },
    DeleteSwatches { ids: Vec<String> },
    MoveSwatch { id: String, group: String, index: usize },
    RenameSwatch { id: String, name: String },
    RecolourSwatch { id: String, color: [f64; 4] },
    SetSwatchGlobal { id: String, global: bool },
}

fn place(groups: &[SwatchGroup], id: &str) -> Option<(usize, usize)> {
    groups.iter().enumerate().find_map(|(at, group)| group.swatches.iter().position(|swatch| swatch.id == id).map(|index| (at, index)))
}

fn added(mut groups: Vec<SwatchGroup>, group: &str, swatches: &[Swatch], index: usize) -> Result<Vec<SwatchGroup>, SwatchRefusal> {
    for swatch in swatches {
        groups = apply_swatch_operation(&groups, &SwatchOperation::AddSwatch { group: group.to_string(), swatch: swatch.clone() })?;
    }
    if let Some(target) = groups.iter_mut().find(|entry| entry.id == group) {
        let old = target.swatches.len() - swatches.len();
        let at = index.min(old);
        target.swatches[at..].rotate_left(old - at);
    }
    Ok(groups)
}

/// ⚙️ The groups after `event`; `None` when it changes nothing, as a repeated delete does.
pub fn apply_swatch_event(groups: &[SwatchGroup], event: &SwatchEvent) -> Result<Option<Vec<SwatchGroup>>, SwatchRefusal> {
    let operation = |operation: SwatchOperation| apply_swatch_operation(groups, &operation);
    let next = match event {
        SwatchEvent::CreateGroup { group, index } => {
            let mut next = operation(SwatchOperation::AddGroup { id: group.id.clone(), name: group.name.clone() })?;
            let at = (*index).min(next.len() - 1);
            next[at..].rotate_right(1);
            added(next, &group.id, &group.swatches, 0)?
        }
        SwatchEvent::DeleteGroup { id } => {
            if !groups.iter().any(|group| group.id == *id) {
                return Ok(None);
            }
            operation(SwatchOperation::RemoveGroup { id: id.clone() })?
        }
        SwatchEvent::RenameGroup { id, name } => operation(SwatchOperation::RenameGroup { id: id.clone(), name: name.clone() })?,
        SwatchEvent::CreateSwatches { swatches } => {
            let mut next = groups.to_vec();
            for placed in swatches {
                if !next.iter().any(|entry| entry.id == placed.group) {
                    return Err(SwatchRefusal::UnknownGroup);
                }
                next = added(next, &placed.group, std::slice::from_ref(&placed.swatch), placed.index)?;
            }
            next
        }
        SwatchEvent::DeleteSwatches { ids } => {
            let mut next = groups.to_vec();
            for id in ids {
                if let Some((at, index)) = place(&next, id) {
                    next[at].swatches.remove(index);
                }
            }
            next
        }
        SwatchEvent::MoveSwatch { id, group, index } => {
            let room = groups.iter().find(|entry| entry.id == *group).ok_or(SwatchRefusal::UnknownGroup)?.swatches.iter().filter(|swatch| swatch.id != *id).count();
            operation(SwatchOperation::MoveSwatch { id: id.clone(), group: group.clone(), index: (*index).min(room) })?
        }
        SwatchEvent::RenameSwatch { id, name } => operation(SwatchOperation::RenameSwatch { id: id.clone(), name: name.clone() })?,
        SwatchEvent::RecolourSwatch { id, color } => operation(SwatchOperation::RecolourSwatch { id: id.clone(), color: *color })?,
        SwatchEvent::SetSwatchGlobal { id, global } => operation(SwatchOperation::SetSwatchGlobal { id: id.clone(), global: *global })?,
    };
    Ok((next != groups).then_some(next))
}

/// ↩️ The events that restore `base` after `event`, read from `base` only; empty when the event changes nothing there. Never more than one, so the order in which a store replays an inverse cannot matter.
pub fn inverse_swatch_event(base: &[SwatchGroup], event: &SwatchEvent) -> Vec<SwatchEvent> {
    if !matches!(apply_swatch_event(base, event), Ok(Some(_))) {
        return Vec::new();
    }
    let group = |id: &str| base.iter().position(|group| group.id == id);
    let swatch = |id: &str| place(base, id).map(|(at, index)| (&base[at], index, &base[at].swatches[index]));
    match event {
        SwatchEvent::CreateGroup { group, .. } => vec![SwatchEvent::DeleteGroup { id: group.id.clone() }],
        SwatchEvent::DeleteGroup { id } => group(id).map(|index| SwatchEvent::CreateGroup { group: base[index].clone(), index }).into_iter().collect(),
        SwatchEvent::RenameGroup { id, .. } => group(id).map(|index| SwatchEvent::RenameGroup { id: id.clone(), name: base[index].name.clone() }).into_iter().collect(),
        SwatchEvent::CreateSwatches { swatches } => vec![SwatchEvent::DeleteSwatches { ids: swatches.iter().map(|placed| placed.swatch.id.clone()).collect() }],
        SwatchEvent::DeleteSwatches { ids } => vec![SwatchEvent::CreateSwatches {
            swatches: base
                .iter()
                .flat_map(|group| group.swatches.iter().enumerate().filter(|(_, swatch)| ids.contains(&swatch.id)).map(|(index, swatch)| PlacedSwatch { group: group.id.clone(), index, swatch: swatch.clone() }))
                .collect(),
        }],
        SwatchEvent::MoveSwatch { id, .. } => swatch(id).map(|(group, index, _)| SwatchEvent::MoveSwatch { id: id.clone(), group: group.id.clone(), index }).into_iter().collect(),
        SwatchEvent::RenameSwatch { id, .. } => swatch(id).map(|(_, _, old)| SwatchEvent::RenameSwatch { id: id.clone(), name: old.name.clone() }).into_iter().collect(),
        SwatchEvent::RecolourSwatch { id, .. } => swatch(id).map(|(_, _, old)| SwatchEvent::RecolourSwatch { id: id.clone(), color: old.color }).into_iter().collect(),
        SwatchEvent::SetSwatchGlobal { id, .. } => swatch(id).map(|(_, _, old)| SwatchEvent::SetSwatchGlobal { id: id.clone(), global: old.global }).into_iter().collect(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
