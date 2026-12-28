//! 📚️ Named swatch groups and global colours: pure operations and the paints they change; twin of `🟦️.ts`.

use std::collections::HashMap;

pub const SWATCH_GROUP_CAPACITY: usize = 64;
pub const SWATCH_CAPACITY: usize = 1024;
pub const SWATCH_ID_LIMIT: usize = 64;
pub const SWATCH_NAME_BYTES: usize = 256;
pub const PAINT_LINK_CAPACITY: usize = 65_536;

/// 🎨️ A named colour; its id is unique over all groups. Only a global one can be linked by a paint.
#[derive(Clone, Debug, PartialEq)]
pub struct Swatch {
    pub id: String,
    pub name: String,
    pub color: [f64; 4],
    pub global: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SwatchGroup {
    pub id: String,
    pub name: String,
    pub swatches: Vec<Swatch>,
}

/// ⚙️ One edit of the groups. `MoveSwatch.index` counts in the target group without the moved swatch; `AddColours` names each new swatch by its hex and skips colours the group already has.
#[derive(Clone, Debug, PartialEq)]
pub enum SwatchOperation {
    AddGroup { id: String, name: String },
    RenameGroup { id: String, name: String },
    RemoveGroup { id: String },
    AddSwatch { group: String, swatch: Swatch },
    RenameSwatch { id: String, name: String },
    RecolourSwatch { id: String, color: [f64; 4] },
    SetSwatchGlobal { id: String, global: bool },
    RemoveSwatch { id: String },
    MoveSwatch { id: String, group: String, index: usize },
    AddColours { group: String, colours: Vec<(String, [f64; 4])> },
}

/// ⛔️ Why an edit is refused; the groups stay as they were.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwatchRefusal {
    UnknownGroup,
    UnknownSwatch,
    DuplicateId,
    Id,
    Name,
    Colour,
    GroupsFull,
    SwatchesFull,
    Position,
    TooManyLinks,
}

/// 🖌️ Where a layer paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintSlot {
    Fill,
    Stroke,
    Stop(usize),
}

/// 🔗️ A layer paint: the colour it shows and the global swatch it follows.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkedPaint {
    pub layer: String,
    pub slot: PaintSlot,
    pub color: [f64; 4],
    pub swatch: Option<String>,
}

fn identifier(id: &str) -> Result<String, SwatchRefusal> {
    let fits = !id.is_empty() && id.chars().count() <= SWATCH_ID_LIMIT && !id.chars().any(|character| character.is_whitespace() || character.is_control());
    fits.then(|| id.to_string()).ok_or(SwatchRefusal::Id)
}

fn label(name: &str) -> Result<String, SwatchRefusal> {
    let name = name.trim();
    let fits = !name.is_empty() && name.len() <= SWATCH_NAME_BYTES && !name.chars().any(char::is_control);
    fits.then(|| name.to_string()).ok_or(SwatchRefusal::Name)
}

fn colour(color: [f64; 4]) -> Result<[f64; 4], SwatchRefusal> {
    color.iter().all(|channel| (0.0..=1.0).contains(channel)).then_some(color).ok_or(SwatchRefusal::Colour)
}

fn bytes(color: [f64; 4]) -> [u8; 4] {
    color.map(|channel| (channel * 255.0).round() as u8)
}

fn hex_name(color: [f64; 4]) -> String {
    let [r, g, b, a] = bytes(color);
    if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") }
}

fn group_index(groups: &[SwatchGroup], id: &str) -> Result<usize, SwatchRefusal> {
    groups.iter().position(|group| group.id == id).ok_or(SwatchRefusal::UnknownGroup)
}

fn swatch_index(groups: &[SwatchGroup], id: &str) -> Result<(usize, usize), SwatchRefusal> {
    groups.iter().enumerate().find_map(|(at, group)| group.swatches.iter().position(|swatch| swatch.id == id).map(|index| (at, index))).ok_or(SwatchRefusal::UnknownSwatch)
}

fn swatch_count(groups: &[SwatchGroup]) -> usize {
    groups.iter().map(|group| group.swatches.len()).sum()
}

fn admit(groups: &[SwatchGroup], id: &str) -> Result<String, SwatchRefusal> {
    let id = identifier(id)?;
    if swatch_index(groups, &id).is_ok() {
        return Err(SwatchRefusal::DuplicateId);
    }
    if swatch_count(groups) >= SWATCH_CAPACITY {
        return Err(SwatchRefusal::SwatchesFull);
    }
    Ok(id)
}

/// ⚙️ The groups after `operation`, or the reason it is refused.
pub fn apply_swatch_operation(groups: &[SwatchGroup], operation: &SwatchOperation) -> Result<Vec<SwatchGroup>, SwatchRefusal> {
    let mut next = groups.to_vec();
    match operation {
        SwatchOperation::AddGroup { id, name } => {
            let (id, name) = (identifier(id)?, label(name)?);
            if group_index(&next, &id).is_ok() {
                return Err(SwatchRefusal::DuplicateId);
            }
            if next.len() >= SWATCH_GROUP_CAPACITY {
                return Err(SwatchRefusal::GroupsFull);
            }
            next.push(SwatchGroup { id, name, swatches: Vec::new() });
        }
        SwatchOperation::RenameGroup { id, name } => {
            let at = group_index(&next, id)?;
            next[at].name = label(name)?;
        }
        SwatchOperation::RemoveGroup { id } => {
            let at = group_index(&next, id)?;
            next.remove(at);
        }
        SwatchOperation::AddSwatch { group, swatch } => {
            let at = group_index(&next, group)?;
            let added = Swatch { id: admit(&next, &swatch.id)?, name: label(&swatch.name)?, color: colour(swatch.color)?, global: swatch.global };
            next[at].swatches.push(added);
        }
        SwatchOperation::RenameSwatch { id, name } => {
            let (at, index) = swatch_index(&next, id)?;
            next[at].swatches[index].name = label(name)?;
        }
        SwatchOperation::RecolourSwatch { id, color } => {
            let (at, index) = swatch_index(&next, id)?;
            next[at].swatches[index].color = colour(*color)?;
        }
        SwatchOperation::SetSwatchGlobal { id, global } => {
            let (at, index) = swatch_index(&next, id)?;
            next[at].swatches[index].global = *global;
        }
        SwatchOperation::RemoveSwatch { id } => {
            let (at, index) = swatch_index(&next, id)?;
            next[at].swatches.remove(index);
        }
        SwatchOperation::MoveSwatch { id, group, index } => {
            let (from, position) = swatch_index(&next, id)?;
            let to = group_index(&next, group)?;
            let moved = next[from].swatches.remove(position);
            if *index > next[to].swatches.len() {
                return Err(SwatchRefusal::Position);
            }
            next[to].swatches.insert(*index, moved);
        }
        SwatchOperation::AddColours { group, colours } => {
            let at = group_index(&next, group)?;
            if colours.len() > SWATCH_CAPACITY {
                return Err(SwatchRefusal::SwatchesFull);
            }
            for (id, color) in colours {
                let color = colour(*color)?;
                if next[at].swatches.iter().any(|swatch| bytes(swatch.color) == bytes(color)) {
                    continue;
                }
                let added = Swatch { id: admit(&next, id)?, name: hex_name(color), color, global: false };
                next[at].swatches.push(added);
            }
        }
    }
    Ok(next)
}

/// 🔎️ The swatch a paint reference names.
pub fn resolve_swatch<'a>(groups: &'a [SwatchGroup], id: &str) -> Option<&'a Swatch> {
    groups.iter().flat_map(|group| &group.swatches).find(|swatch| swatch.id == id)
}

/// 🤝️ A paint made to agree with the swatches: a linked one takes the current colour of its global swatch; without such a swatch the link goes and the carried colour stays. Every event that carries paint or changes a swatch ends here, so no order of concurrent events fails or leaves a stale link.
pub fn settle_paint(groups: &[SwatchGroup], paint: &LinkedPaint) -> LinkedPaint {
    let Some(id) = &paint.swatch else { return paint.clone() };
    match resolve_swatch(groups, id).filter(|swatch| swatch.global) {
        Some(swatch) => LinkedPaint { color: swatch.color, ..paint.clone() },
        None => LinkedPaint { swatch: None, ..paint.clone() },
    }
}

/// 🔁️ The paints that change when all are settled against `groups`, in order.
pub fn settle_paints(groups: &[SwatchGroup], paints: &[LinkedPaint]) -> Result<Vec<LinkedPaint>, SwatchRefusal> {
    if paints.len() > PAINT_LINK_CAPACITY {
        return Err(SwatchRefusal::TooManyLinks);
    }
    let colours: HashMap<&str, [f64; 4]> = groups.iter().flat_map(|group| &group.swatches).filter(|swatch| swatch.global).map(|swatch| (swatch.id.as_str(), swatch.color)).collect();
    Ok(paints
        .iter()
        .filter_map(|paint| match colours.get(paint.swatch.as_deref()?) {
            Some(color) if *color == paint.color => None,
            Some(color) => Some(LinkedPaint { color: *color, ..paint.clone() }),
            None => Some(LinkedPaint { swatch: None, ..paint.clone() }),
        })
        .collect())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
