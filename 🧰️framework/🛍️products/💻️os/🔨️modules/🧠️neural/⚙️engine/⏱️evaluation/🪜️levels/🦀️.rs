//! 🪜️ The values inside the open levels of a document, recorded by the evaluation that produces them and shared with it.

use super::{ColdRetire, EvalChannels, SharedOwner};
use semio_framework_value::retirement::allocation_return::original::SharedOriginalRelease;

/// 📌️ One step into a level: the function node and the item or round of it that is shown.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::RetireOwned)]
pub struct LevelPick {
    pub id: String,
    pub item: usize,
    pub round: usize,
}

/// 🧾️ The channels of one body run at the level `path`, shared with the evaluation that produced them.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct LevelRecord {
    pub path: String,
    pub instance: usize,
    pub total: usize,
    pub rounds: bool,
    pub stale: bool,
    pub channels: SharedOwner<EvalChannels>,
}

impl LevelRecord {
    /// 🧊️ Releases this lease outside a retained turn.
    pub fn retire_cold(self) {
        match self.channels.retire() {
            SharedOriginalRelease::Alias => {}
            SharedOriginalRelease::Original(mut original) => {
                if let Some(channels) = original.take_value() {
                    channels.retire_cold();
                }
            }
        }
    }

    /// 🪞️ A second lease of the same channels.
    pub fn share(&self) -> Self {
        Self { path: self.path.clone(), instance: self.instance, total: self.total, rounds: self.rounds, stale: false, channels: self.channels.alias() }
    }
}

/// 📼️ What an evaluation is asked to keep: the open path, the instances asked at its end, and the records it already has.
#[derive(Default, semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct LevelRecorder {
    pub count: usize,
    pub picks: Vec<LevelPick>,
    pub former: Vec<LevelRecord>,
    pub records: Vec<LevelRecord>,
}

impl LevelRecorder {
    /// 🌱️ Asks for `count` instances at the end of `picks`, over the records `former` already holds.
    pub fn new(picks: Vec<LevelPick>, count: usize, former: Vec<LevelRecord>) -> Self {
        Self { count: count.max(1), picks, former, records: Vec::new() }
    }

    /// 🧊️ Releases every lease outside a retained turn.
    pub fn retire_cold(self) {
        self.former.into_iter().chain(self.records).for_each(LevelRecord::retire_cold);
    }

    /// 🛤️ Whether `path` names the first `depth` picks.
    fn prefix(&self, path: &str, depth: usize) -> bool {
        let mut segments = path.split('/');
        self.picks.len() >= depth && self.picks[..depth].iter().all(|pick| segments.next() == Some(pick.id.as_str())) && segments.next().is_none()
    }

    /// 🔭️ Whether `path` is a level that is still open.
    pub fn open(&self, path: &str) -> bool {
        (1..=self.picks.len()).any(|depth| self.prefix(path, depth))
    }

    /// 📼️ Whether every instance asked at the deepest open level is already recorded, so the calls above it need not run again.
    pub fn covered(&self) -> bool {
        self.covers(&self.former)
    }

    /// 📚️ Whether `records` hold every instance asked at the deepest open level.
    pub fn covers(&self, records: &[LevelRecord]) -> bool {
        let depth = self.picks.len();
        let held = || records.iter().filter(move |record| !record.stale && self.prefix(&record.path, depth));
        let Some(known) = held().next() else { return depth == 0 };
        let focus = self.focus(depth - 1, known.rounds);
        let first = focus.min(known.total.saturating_sub(1));
        let end = focus.saturating_add(self.count).min(known.total).max(first + 1);
        (first..end).all(|instance| held().any(|record| record.instance == instance))
    }

    /// 🎯️ The instance shown at `depth`.
    pub fn focus(&self, depth: usize, rounds: bool) -> usize {
        self.picks.get(depth).map_or(0, |pick| if rounds { pick.round } else { pick.item })
    }

    /// 🪟️ Whether instance `instance` of the level `depth` is kept: the asked window, and below it the latest one as a stand-in for a level that ends earlier.
    pub fn wants(&self, depth: usize, instance: usize, rounds: bool) -> bool {
        let window = if depth + 1 == self.picks.len() { self.count } else { 1 };
        instance < self.focus(depth, rounds).saturating_add(window)
    }

    /// ♻️ The record that `instance` of `path` replaces: itself when recorded before, or an earlier stand-in.
    pub fn replaced(&self, path: &str, depth: usize, instance: usize, rounds: bool) -> Option<usize> {
        let focus = self.focus(depth, rounds);
        self.records.iter().position(|record| record.path == path && (record.instance == instance || record.instance < focus && record.instance < instance))
    }

    /// 🧓️ The former channels of instance `instance` at the level `path`, the baseline of a body that runs again.
    pub fn former_channels(&self, matches: impl Fn(&str) -> bool, instance: usize) -> Option<&EvalChannels> {
        self.former.iter().find(|record| record.instance == instance && matches(&record.path)).map(|record| &*record.channels)
    }

    /// 🚮️ Marks the former records of a level that is about to run again.
    pub fn enter(&mut self, matches: impl Fn(&str) -> bool) {
        for record in self.former.iter_mut().filter(|record| matches(&record.path)) {
            record.stale = true;
        }
    }

    /// 🔢️ Names how many instances the finished call at `path` ran.
    pub fn finish(&mut self, matches: impl Fn(&str) -> bool, total: usize) {
        for record in self.records.iter_mut().filter(|record| matches(&record.path)) {
            record.total = total;
        }
    }
}
