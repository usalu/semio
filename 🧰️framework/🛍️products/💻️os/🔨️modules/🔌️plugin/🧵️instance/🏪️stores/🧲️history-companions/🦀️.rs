//! 🧲️ Config edits that follow one document edit through undo and redo: the config lane keeps its own history, so the
//! instance remembers which config writes rode a document edit and replays their inverse (or forwards) when that edit
//! leaves (or returns to) the applied set.
use semio_framework_value::ValueError;
use std::collections::VecDeque;

/// 🧮️ How many document edits keep their companions; older ones are dropped.
pub const HISTORY_COMPANION_CAPACITY: usize = 64;

struct Companion<M> {
    edit_id: String,
    forwards: Vec<M>,
    inverse: Vec<M>,
    applied: bool,
}

/// 📒️ Session-local ledger of the config writes bound to document edits, oldest first.
pub struct HistoryCompanions<M> {
    rows: VecDeque<Companion<M>>,
}

impl<M> Default for HistoryCompanions<M> {
    fn default() -> Self {
        Self { rows: VecDeque::new() }
    }
}

impl<M: Clone + PartialEq> HistoryCompanions<M> {
    /// ✍️ Binds `forwards`, about to be applied, to the document edit `edit_id`; `inverse` answers what restores the
    /// current config. A second write under the same edit (an amended gesture) keeps the first inverse and takes the
    /// newest forwards.
    pub fn record(&mut self, edit_id: &str, forwards: Vec<M>, inverse: impl Fn(&M) -> Result<Vec<M>, ValueError>) -> Result<(), ValueError> {
        if forwards.is_empty() {
            return Ok(());
        }
        if let Some(row) = self.rows.iter_mut().find(|row| row.edit_id == edit_id) {
            row.forwards = forwards;
            row.applied = true;
            return Ok(());
        }
        let inverse = inverses(&forwards, &inverse)?;
        if self.rows.len() == HISTORY_COMPANION_CAPACITY {
            self.rows.pop_front();
        }
        self.rows.push_back(Companion { edit_id: edit_id.to_string(), forwards, inverse, applied: true });
        Ok(())
    }

    /// ⏭️ The next config write the current config (seen through `inverse`) needs after the applied document edits changed: newest undone edit first,
    /// then oldest redone one. A row whose own result is no longer current (the user changed it since) is skipped.
    pub fn next(&mut self, applied: impl Fn(&str) -> bool, inverse: impl Fn(&M) -> Result<Vec<M>, ValueError>) -> Result<Option<Vec<M>>, ValueError> {
        loop {
            let position = self.rows.iter().rposition(|row| row.applied && !applied(&row.edit_id)).or_else(|| self.rows.iter().position(|row| !row.applied && applied(&row.edit_id)));
            let Some(row) = position.and_then(|position| self.rows.get_mut(position)) else { return Ok(None) };
            row.applied = !row.applied;
            let (from, to) = if row.applied { (&row.inverse, &row.forwards) } else { (&row.forwards, &row.inverse) };
            if inverses(from, &inverse)? == *from {
                return Ok(Some(to.clone()));
            }
        }
    }
}

fn inverses<M>(mutations: &[M], inverse: &impl Fn(&M) -> Result<Vec<M>, ValueError>) -> Result<Vec<M>, ValueError> {
    let mut rows = Vec::with_capacity(mutations.len());
    for mutation in mutations {
        rows.extend(inverse(mutation)?);
    }
    Ok(rows)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
