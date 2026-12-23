//! 🎯️ Pick targets of a tree body without a mounted surface: the framework renders the owning body with a query
//! pending, and the tree kit answers it by walking its own source instead of building rows. A read is bounded by the
//! query, never by the size of the document: a page stops at its count, a named lookup follows only the named paths.

use std::cell::RefCell;

/// 🧢️ The most targets one read returns; an answer that stops here says `more`.
pub const TREE_TARGET_CAP: usize = 4096;

/// ❓️ What a read asks of the tree body that owns a domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeTargetQuery {
    /// 📄️ `count` rows in pre-order, from row `from`.
    Page { from: usize, count: usize },
    /// 🔎️ The named rows that exist.
    Named(Vec<String>),
    /// ↔️ The named rows that exist and every row between the first and the last of them.
    Span(Vec<String>),
}

/// 🎯️ One row a selection may name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeTarget {
    pub id: String,
    pub parent: Option<String>,
    pub label: String,
}

/// 📬️ The rows one read found, in pre-order; `more` when the walk stopped before the tree ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeTargets {
    pub targets: Vec<TreeTarget>,
    pub more: bool,
}

/// 🌳️ A tree a kit can walk without building it. A row is addressed by the child indices leading to it from the root.
pub trait TreeTargetSource {
    fn child_count(&self, path: &[usize]) -> usize;
    fn label(&self, path: &[usize]) -> Option<String>;
    fn id(&self, path: &[usize]) -> String;
    /// 🔙️ The path `id` spells, whether or not a row is there.
    fn path(&self, id: &str) -> Option<Vec<usize>>;
}

fn target(source: &dyn TreeTargetSource, path: &[usize]) -> Option<TreeTarget> {
    Some(TreeTarget { id: source.id(path), parent: (path.len() > 1).then(|| source.id(&path[..path.len() - 1])), label: source.label(path)? })
}

/// ✅️ The path of `id` when a row is there: one `child_count` per level.
fn existing(source: &dyn TreeTargetSource, id: &str) -> Option<Vec<usize>> {
    let path = source.path(id)?;
    let there = !path.is_empty() && (0..path.len()).all(|depth| path[depth] < source.child_count(&path[..depth]));
    there.then_some(path)
}

/// 🚶️ Visits rows in pre-order from `start` until `visit` answers `false`, holding one cursor per level, so a container of
/// any width costs nothing beyond the rows visited.
fn walk(source: &dyn TreeTargetSource, start: &[usize], mut visit: impl FnMut(&[usize]) -> bool) {
    let mut frames = vec![(start.first().copied().unwrap_or(0), source.child_count(&[]))];
    let mut path: Vec<usize> = Vec::new();
    let mut following = !start.is_empty();
    while let Some((next, count)) = frames.last_mut() {
        if *next >= *count {
            frames.pop();
            path.pop();
            following = false;
            continue;
        }
        let index = *next;
        *next += 1;
        path.push(index);
        following = following && start.get(path.len() - 1) == Some(&index);
        let below = following && path.len() < start.len();
        if !below && !visit(&path) {
            return;
        }
        let children = source.child_count(&path);
        if children > 0 {
            frames.push((if below { start[path.len()] } else { 0 }, children));
        } else {
            path.pop();
            following = false;
        }
    }
}

/// 📖️ Answers `query` over `source`.
pub fn read(source: &dyn TreeTargetSource, query: &TreeTargetQuery) -> TreeTargets {
    let mut answer = TreeTargets::default();
    match query {
        TreeTargetQuery::Page { from, count } => {
            let count = (*count).min(TREE_TARGET_CAP);
            let mut seen = 0_usize;
            walk(source, &[], |path| {
                seen += 1;
                if seen <= *from {
                    return true;
                }
                if answer.targets.len() == count {
                    answer.more = true;
                    return false;
                }
                answer.targets.extend(target(source, path));
                true
            });
        }
        TreeTargetQuery::Named(ids) | TreeTargetQuery::Span(ids) => {
            let mut paths: Vec<Vec<usize>> = ids.iter().filter_map(|id| existing(source, id)).collect();
            paths.sort_unstable();
            paths.dedup();
            match (query, paths.first(), paths.last()) {
                (TreeTargetQuery::Span(_), Some(first), Some(last)) if first != last => walk(source, first, |path| {
                    if path > last.as_slice() {
                        return false;
                    }
                    if answer.targets.len() == TREE_TARGET_CAP {
                        answer.more = true;
                        return false;
                    }
                    answer.targets.extend(target(source, path));
                    true
                }),
                _ => answer.targets.extend(paths.iter().take(TREE_TARGET_CAP).filter_map(|path| target(source, path))),
            }
        }
    }
    answer
}

struct Pending {
    domain: String,
    query: TreeTargetQuery,
    answer: Option<TreeTargets>,
}

thread_local! {
    static PENDING: RefCell<Option<Pending>> = const { RefCell::new(None) };
}

/// 📮️ Called by a tree kit before it builds rows: answers the pending query of `domain` from `source`. `true` means the
/// render only asked for targets, so the kit builds no rows.
pub fn answer(domain: &str, source: &dyn TreeTargetSource) -> bool {
    let Some(query) = PENDING.with_borrow(|pending| pending.as_ref().filter(|pending| pending.domain == domain).map(|pending| pending.query.clone())) else { return false };
    let found = read(source, &query);
    PENDING.with_borrow_mut(|pending| pending.as_mut().map(|pending| pending.answer = Some(found)));
    true
}

/// 🎣️ Runs `render` with `query` pending for `domain`; `None` when no kit of that domain answered.
pub async fn collect<T>(domain: &str, query: TreeTargetQuery, render: impl std::future::Future<Output = T>) -> (Option<TreeTargets>, T) {
    PENDING.set(Some(Pending { domain: domain.to_string(), query, answer: None }));
    let rendered = render.await;
    (PENDING.take().and_then(|pending| pending.answer), rendered)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
