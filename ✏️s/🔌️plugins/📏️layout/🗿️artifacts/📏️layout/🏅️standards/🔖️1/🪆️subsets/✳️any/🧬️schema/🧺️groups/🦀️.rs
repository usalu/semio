//! 🧺️ The one rule set of frame groups: what a change refuses, which groups it leaves and how they read. Every query is allocation-free and the built list allocates exactly the bytes [`GroupChange::bytes`] quotes, so the cold apply and the retained preparation share it.

use crate::{Frame, FrameGroup};

/// ✂️ One authored change to the groups of a page.
#[derive(Clone, Copy, Debug)]
pub enum GroupChange<'a> {
    Group { id: &'a str, name: &'a str, parent_id: Option<&'a str>, targets: &'a [String] },
    Ungroup { id: &'a str },
    Rename { id: &'a str, name: &'a str },
    Join { id: &'a str, targets: &'a [String] },
    Without { frame_id: &'a str },
    Set { groups: &'a [FrameGroup] },
}

/// 🚫️ The diagnostic code and message of a refused change.
pub type GroupRefusal = (&'static str, &'static str);

/// 🔎️ The group of that id.
pub fn group<'a>(groups: &'a [FrameGroup], id: &str) -> Option<&'a FrameGroup> {
    groups.iter().find(|held| held.id == id)
}

/// 📍️ The group listing the frame itself.
pub fn direct_group<'a>(groups: &'a [FrameGroup], frame_id: &str) -> Option<&'a FrameGroup> {
    groups.iter().find(|held| held.frame_ids.iter().any(|id| id == frame_id))
}

/// 🪆️ Whether the group `id` is `ancestor` or is nested in it.
pub fn is_within(groups: &[FrameGroup], id: &str, ancestor: &str) -> bool {
    let mut cursor = Some(id);
    for _ in 0..=groups.len() {
        let Some(current) = cursor else { return false };
        if current == ancestor {
            return true;
        }
        cursor = group(groups, current).and_then(|held| held.parent_id.as_deref());
    }
    false
}

/// 👥️ Whether the frame belongs to the group or to a group nested in it.
pub fn holds_frame(groups: &[FrameGroup], id: &str, frame_id: &str) -> bool {
    direct_group(groups, frame_id).is_some_and(|held| is_within(groups, &held.id, id))
}

/// 🎯️ The outermost group of the frame inside `container`: what a click on the frame selects.
pub fn outer_group<'a>(groups: &'a [FrameGroup], frame_id: &str, container: Option<&str>) -> Option<&'a str> {
    let mut unit = None;
    let mut cursor = direct_group(groups, frame_id);
    for _ in 0..=groups.len() {
        let Some(held) = cursor else { return if container.is_none() { unit } else { None } };
        if container == Some(held.id.as_str()) {
            return unit;
        }
        unit = Some(held.id.as_str());
        cursor = held.parent_id.as_deref().and_then(|parent| group(groups, parent));
    }
    None
}

/// 🔠️ The next page frame id after `after` that satisfies `keeps`, in ascending order.
fn next_frame<'a>(frames: &'a [Frame], after: Option<&str>, keeps: impl Fn(&str) -> bool) -> Option<&'a str> {
    frames.iter().map(Frame::id).filter(|id| after.is_none_or(|after| *id > after) && keeps(id)).min()
}

#[derive(Clone, Copy)]
struct Row<'a> {
    id: &'a str,
    name: &'a str,
    parent_id: Option<&'a str>,
}

impl<'a> GroupChange<'a> {
    /// 🛂️ Why the change cannot apply to these groups and frames.
    pub fn refusal(&self, groups: &[FrameGroup], frames: &[Frame]) -> Option<GroupRefusal> {
        match *self {
            Self::Group { id, parent_id, targets, .. } => {
                if id.trim().is_empty() || targets.is_empty() || targets.iter().enumerate().any(|(at, target)| targets[..at].contains(target)) {
                    return Some(("mutation.invariant", "A group needs an id and distinct frames."));
                }
                if group(groups, id).is_some() {
                    return Some(("mutation.target-mismatch", "A group with this id already exists."));
                }
                if parent_id.is_some_and(|parent| group(groups, parent).is_none()) {
                    return Some(("mutation.target-missing", "The enclosing group does not exist."));
                }
                if targets.iter().any(|target| !frames.iter().any(|frame| frame.id() == target)) {
                    return Some(("mutation.target-missing", "A frame to group does not exist on the page."));
                }
                for target in targets {
                    let direct = direct_group(groups, target).map(|held| held.id.as_str());
                    if direct == parent_id {
                        continue;
                    }
                    let Some(unit) = outer_group(groups, target, parent_id) else {
                        return Some(("mutation.target-mismatch", "Only frames of one enclosing group can be grouped."));
                    };
                    if frames.iter().any(|frame| holds_frame(groups, unit, frame.id()) && !targets.iter().any(|held| held == frame.id())) {
                        return Some(("mutation.target-mismatch", "A group is grouped as a whole."));
                    }
                }
                None
            }
            Self::Ungroup { id } | Self::Rename { id, .. } => group(groups, id).is_none().then_some(("mutation.target-missing", "The group does not exist.")),
            Self::Without { .. } => None,
            Self::Join { id, targets } => {
                if targets.is_empty() || targets.iter().enumerate().any(|(at, target)| targets[..at].contains(target)) {
                    return Some(("mutation.invariant", "A group takes distinct frames."));
                }
                if group(groups, id).is_none() {
                    return Some(("mutation.target-missing", "The group does not exist."));
                }
                if targets.iter().any(|target| !frames.iter().any(|frame| frame.id() == target)) {
                    return Some(("mutation.target-missing", "A frame to add does not exist on the page."));
                }
                targets.iter().any(|target| direct_group(groups, target).is_some()).then_some(("mutation.target-mismatch", "A frame that is already grouped cannot join a group."))
            }
            Self::Set { groups: next } => crate::validation::validate_page_groups(next, frames).err().map(|message| ("mutation.invariant", message)),
        }
    }

    /// 💤️ Whether an admitted change leaves the groups as they are.
    pub fn unchanged(&self, groups: &[FrameGroup]) -> bool {
        match *self {
            Self::Group { .. } | Self::Ungroup { .. } | Self::Join { .. } => false,
            Self::Rename { id, name } => group(groups, id).is_some_and(|held| held.name == name),
            Self::Without { frame_id } => direct_group(groups, frame_id).is_none(),
            Self::Set { groups: next } => next == groups,
        }
    }

    fn row(&self, groups: &'a [FrameGroup], frames: &[Frame], at: usize) -> Option<Row<'a>> {
        let held = |held: &'a FrameGroup| Row { id: &held.id, name: &held.name, parent_id: held.parent_id.as_deref() };
        match *self {
            Self::Group { id, name, parent_id, targets } => {
                let before = groups.partition_point(|held| held.id.as_str() < id);
                if at == before {
                    return Some(Row { id, name, parent_id });
                }
                let source = groups.get(at - usize::from(at > before))?;
                let wrapped = source.parent_id.as_deref() == parent_id && targets.iter().any(|target| holds_frame(groups, &source.id, target));
                Some(Row { parent_id: if wrapped { Some(id) } else { source.parent_id.as_deref() }, ..held(source) })
            }
            Self::Ungroup { id } => {
                let removed = group(groups, id)?;
                let source = groups.iter().filter(|held| held.id != id).nth(at)?;
                Some(Row { parent_id: if source.parent_id.as_deref() == Some(id) { removed.parent_id.as_deref() } else { source.parent_id.as_deref() }, ..held(source) })
            }
            Self::Rename { id, name } => groups.get(at).map(|source| Row { name: if source.id == id { name } else { &source.name }, ..held(source) }),
            Self::Without { frame_id } => groups.iter().filter(|held| frames.iter().any(|frame| frame.id() != frame_id && holds_frame(groups, &held.id, frame.id()))).nth(at).map(held),
            Self::Join { .. } => groups.get(at).map(held),
            Self::Set { groups: next } => next.get(at).map(|held| Row { id: &held.id, name: &held.name, parent_id: held.parent_id.as_deref() }),
        }
    }

    fn lists(&self, groups: &[FrameGroup], row: &str, frame_id: &str) -> bool {
        let direct = direct_group(groups, frame_id).map(|held| held.id.as_str());
        match *self {
            Self::Group { id, parent_id, targets, .. } => {
                let selected = targets.iter().any(|target| target == frame_id);
                if row == id { selected && direct == parent_id } else { direct == Some(row) && !(Some(row) == parent_id && selected) }
            }
            Self::Ungroup { id } => direct == Some(row) || (direct == Some(id) && group(groups, id).and_then(|removed| removed.parent_id.as_deref()) == Some(row)),
            Self::Rename { .. } => direct == Some(row),
            Self::Join { id, targets } => direct == Some(row) || (row == id && targets.iter().any(|target| target == frame_id)),
            Self::Without { frame_id: removed } => direct == Some(row) && frame_id != removed,
            Self::Set { groups: next } => group(next, row).is_some_and(|held| held.frame_ids.iter().any(|id| id == frame_id)),
        }
    }

    /// 🧮️ The bytes [`Self::built`] allocates for an admitted change.
    pub fn bytes(&self, groups: &[FrameGroup], frames: &[Frame]) -> usize {
        let mut total = 0;
        let mut at = 0;
        while let Some(row) = self.row(groups, frames, at) {
            total += std::mem::size_of::<FrameGroup>() + row.id.len() + row.name.len() + row.parent_id.map_or(0, str::len);
            let mut last = None;
            while let Some(id) = next_frame(frames, last, |id| self.lists(groups, row.id, id)) {
                total += std::mem::size_of::<String>() + id.len();
                last = Some(id);
            }
            at += 1;
        }
        total
    }

    /// 🏗️ The groups an admitted change leaves, ascending by id with ascending frames.
    pub fn built(&self, groups: &[FrameGroup], frames: &[Frame]) -> Vec<FrameGroup> {
        let mut count = 0;
        while self.row(groups, frames, count).is_some() {
            count += 1;
        }
        let mut built = Vec::with_capacity(count);
        for at in 0..count {
            let row = self.row(groups, frames, at).expect("counted group row");
            let mut members = 0;
            let mut last = None;
            while let Some(id) = next_frame(frames, last, |id| self.lists(groups, row.id, id)) {
                members += 1;
                last = Some(id);
            }
            let mut frame_ids = Vec::with_capacity(members);
            let mut last = None;
            while let Some(id) = next_frame(frames, last, |id| self.lists(groups, row.id, id)) {
                frame_ids.push(id.to_owned());
                last = Some(id);
            }
            built.push(FrameGroup { id: row.id.to_owned(), name: row.name.to_owned(), parent_id: row.parent_id.map(str::to_owned), frame_ids });
        }
        built
    }
}

/// ♻️ The groups whose frames are all copied, innermost first, each with the ids of its copies: grouping them in this order rebuilds the nesting.
pub fn copied_groups<'a>(groups: &'a [FrameGroup], frames: &[Frame], copies: &[(String, String)]) -> Vec<(&'a FrameGroup, Vec<String>)> {
    let mut found: Vec<(usize, &FrameGroup, Vec<String>)> = groups
        .iter()
        .filter_map(|held| {
            let members: Vec<&str> = frames.iter().map(Frame::id).filter(|id| holds_frame(groups, &held.id, id)).collect();
            let copied: Vec<String> = members.iter().filter_map(|id| copies.iter().find(|pair| pair.0 == *id).map(|pair| pair.1.clone())).collect();
            let depth = groups.iter().filter(|outer| is_within(groups, &held.id, &outer.id)).count();
            (!members.is_empty() && copied.len() == members.len()).then_some((depth, held, copied))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, held, copied)| (held, copied)).collect()
}

/// 📋️ The bytes a copy of these groups allocates.
pub fn copy_bytes(groups: &[FrameGroup]) -> usize {
    groups.iter().map(|held| std::mem::size_of::<FrameGroup>() + held.id.len() + held.name.len() + held.parent_id.as_ref().map_or(0, String::len) + held.frame_ids.iter().map(|id| std::mem::size_of::<String>() + id.len()).sum::<usize>()).sum()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
