//! ➡️ Direction membership for flat Board edges.

use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub enum DirectedEdges {
    All,
    Only(BTreeSet<String>),
}

impl Default for DirectedEdges {
    fn default() -> Self {
        Self::Only(BTreeSet::new())
    }
}

impl DirectedEdges {
    /// 🎯️ Checks the direction of a physical edge ID.
    pub(crate) fn contains(&self, id: &str) -> bool {
        match self {
            Self::All => true,
            Self::Only(ids) => ids.contains(id),
        }
    }

    /// 📍️ Records a directed edge in a graph that has mixed directions.
    pub(crate) fn insert(&mut self, id: String) {
        if let Self::Only(ids) = self {
            ids.insert(id);
        }
    }

    /// 🧹️ Retains direction IDs from the visible page when a concrete index exists.
    pub(crate) fn retain(&mut self, mut visible: impl FnMut(&str) -> bool) {
        if let Self::Only(ids) = self {
            ids.retain(|id| visible(id));
        }
    }
}
