//! 📋️ Planner: changed set to the ordered units that must be revisited.

use super::*;

/// 🔺️ What a mutation touched: document paths and entities, or everything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangedSet {
    pub paths: Vec<String>,
    pub entities: Vec<EntityRef>,
    pub everything: bool,
}

impl ChangedSet {
    pub fn all() -> Self {
        Self { everything: true, ..Self::default() }
    }

    pub fn at(paths: impl IntoIterator<Item = impl Into<String>>, entities: Vec<EntityRef>) -> Self {
        Self { paths: paths.into_iter().map(Into::into).collect(), entities, everything: false }
    }
}

/// 📌️ One unit scheduled by a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedUnit {
    pub index: usize,
    pub id: UnitId,
    pub tier: CostTier,
}

/// 🗺️ Ordered units to revisit (cheap tiers first, units near the focus first) and the token that supersedes it.
#[derive(Clone, Debug)]
pub struct Plan {
    pub units: Vec<PlannedUnit>,
    pub token: CancelToken,
}

enum SelectedInput<'a> { All, Borrowed(&'a [String]), Owned(Vec<String>) }

impl SelectedInput<'_> {
    fn ids(&self) -> Option<&[String]> { match self { Self::All => None, Self::Borrowed(ids) => Some(ids), Self::Owned(ids) => Some(ids) } }
}

fn selection_count<D>(units: &[CheckUnit<D>], selected: Option<&[String]>) -> Result<usize, &'static str> {
    if selected.is_some_and(|ids| ids.iter().any(|id| !units.iter().any(|unit| unit.id.0.as_str() == id.as_str()))) { return Err("evaluation-unknown-unit"); }
    Ok(units.iter().filter(|unit| selected.is_none_or(|ids| ids.contains(&unit.id.0))).count())
}

/// 🎯️ A validated explicit selection traversed by tier and inventory order without allocating a plan.
pub struct SelectedUnits<'a> {
    selected: SelectedInput<'a>,
    tier: usize,
    index: usize,
    count: usize,
}

impl<'a> SelectedUnits<'a> {
    /// 🛂️ Rejects every unknown id before any unit is run; duplicates select one inventory entry.
    pub fn new<D>(units: &[CheckUnit<D>], selected: Option<&'a [String]>) -> Result<Self, &'static str> {
        let count = selection_count(units, selected)?;
        Ok(Self { selected: selected.map_or(SelectedInput::All, SelectedInput::Borrowed), tier: 0, index: 0, count })
    }

    pub fn len(&self) -> usize { self.count }
    pub fn is_empty(&self) -> bool { self.count == 0 }

    /// ▶️ Finds the next selected inventory index in the planner's stable tier order.
    pub fn next<D>(&mut self, units: &[CheckUnit<D>]) -> Option<usize> {
        let tiers = [CostTier::T0, CostTier::T1, CostTier::T2];
        while let Some(tier) = tiers.get(self.tier) {
            while let Some(unit) = units.get(self.index) {
                let index = self.index; self.index += 1;
                if unit.tier == *tier && self.selected.ids().is_none_or(|ids| ids.contains(&unit.id.0)) { return Some(index); }
            }
            self.tier += 1; self.index = 0;
        }
        None
    }
}

impl SelectedUnits<'static> {
    fn new_owned<D>(units: &[CheckUnit<D>], selected: Option<Vec<String>>) -> Result<Self, (&'static str, Option<Vec<String>>)> {
        let count = match selection_count(units, selected.as_deref()) { Ok(count) => count, Err(error) => return Err((error, selected)) };
        Ok(Self { selected: selected.map_or(SelectedInput::All, SelectedInput::Owned), tier: 0, index: 0, count })
    }

    fn take_owned(&mut self) -> Option<Vec<String>> {
        match std::mem::replace(&mut self.selected, SelectedInput::All) {
            SelectedInput::All => None,
            SelectedInput::Owned(ids) => Some(ids),
            SelectedInput::Borrowed(_) => unreachable!("owned selection cannot borrow ids"),
        }
    }
}

/// 🚦️ One selected index or the terminal reason a cursor cannot advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionAdvance { Unit(usize), Finished, Superseded, Cancelled }

/// 🪪️ A borrowed selection fenced by the generation supplied by its session owner, which must keep the inventory unchanged for that generation.
pub struct SelectedGeneration<'a> {
    units: SelectedUnits<'a>,
    generation: u64,
    terminal: Option<SelectionAdvance>,
}

impl<'a> SelectedGeneration<'a> {
    /// 🛂️ Validates the complete inventory before recording its generation.
    pub fn new<D>(units: &[CheckUnit<D>], selected: Option<&'a [String]>, generation: u64) -> Result<Self, &'static str> {
        Ok(Self { units: SelectedUnits::new(units, selected)?, generation, terminal: None })
    }

    pub fn len(&self) -> usize { self.units.len() }
    pub fn is_empty(&self) -> bool { self.units.is_empty() }

    /// 🛑️ Latches a lost source authority without advancing the selection.
    pub fn supersede(&mut self) -> SelectionAdvance {
        *self.terminal.get_or_insert(SelectionAdvance::Superseded)
    }

    /// 🛑️ Latches cancellation without advancing the selection.
    pub fn cancel(&mut self) -> SelectionAdvance {
        *self.terminal.get_or_insert(SelectionAdvance::Cancelled)
    }

    /// ▶️ Advances one index only while the owner generation and cancellation state hold.
    pub fn next<D>(&mut self, units: &[CheckUnit<D>], generation: u64, cancelled: bool) -> SelectionAdvance {
        if let Some(terminal) = self.terminal { return terminal; }
        let next = if generation != self.generation { SelectionAdvance::Superseded }
            else if cancelled { SelectionAdvance::Cancelled }
            else { self.units.next(units).map_or(SelectionAdvance::Finished, SelectionAdvance::Unit) };
        if !matches!(next, SelectionAdvance::Unit(_)) { self.terminal = Some(next); }
        next
    }
}

impl SelectedGeneration<'static> {
    pub(crate) fn new_owned<D>(units: &[CheckUnit<D>], selected: Option<Vec<String>>, generation: u64) -> Result<Self, (&'static str, Option<Vec<String>>)> {
        Ok(Self { units: SelectedUnits::new_owned(units, selected)?, generation, terminal: None })
    }

    pub(crate) fn take_owned(&mut self) -> Option<Vec<String>> { self.units.take_owned() }
}

/// 🧭️ Plans the units whose declared reads overlap the changed paths, whose subjects depend on a changed entity, or that are stale.
pub fn plan_units<D>(units: &[CheckUnit<D>], graph: &EntityGraph, changed: &ChangedSet, stale: &HashSet<UnitId>, focus: &[EntityRef], token: CancelToken) -> Plan {
    let dirty = graph.closure(&changed.entities);
    let mut planned: Vec<(bool, PlannedUnit)> = units
        .iter()
        .enumerate()
        .filter(|(_, unit)| changed.everything || stale.contains(&unit.id) || unit.subjects.iter().any(|subject| dirty.contains(subject)) || changed.paths.iter().any(|path| unit.reads.overlaps(path)))
        .map(|(index, unit)| (!unit.subjects.iter().any(|subject| focus.contains(subject)), PlannedUnit { index, id: unit.id.clone(), tier: unit.tier }))
        .collect();
    planned.sort_by_key(|(far, unit)| (unit.tier, *far, unit.index));
    Plan { units: planned.into_iter().map(|(_, unit)| unit).collect(), token }
}
