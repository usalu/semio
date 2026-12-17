//! 🔭️ Bounded reads of the immutable radix path held by an original shared owner.

use super::{Page, PagedList};
use semio_framework_value_control_contract::{
    RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind,
};
use std::{mem::{ManuallyDrop, size_of}, ptr::NonNull, sync::Arc};

/// 🧷️ Projects the stable paged field of a shared original owner.
///
/// # Safety
/// The same owner must always project the same list. Neither the list nor its
/// links or payload may move or be mutated while the owner is shared.
pub unsafe trait StablePagedListField<T, const N: usize> {
    fn stable_paged_list(&self) -> &PagedList<T, N>;
}

struct Path<T> {
    node: NonNull<Page<T>>,
    page: usize,
    level: usize,
}

/// 🪪️ Retains the shared owner and follows one radix link or copies one item per paid step.
pub struct SharedPagedListReader<S, T, const N: usize> {
    owner: ManuallyDrop<Option<Arc<S>>>,
    path: Option<Path<T>>,
}

// The pointer follows an immutable page of the Send + Sync owner retained by
// this reader. Moving the reader does not move that allocation.
unsafe impl<S, T, const N: usize> Send for SharedPagedListReader<S, T, N>
where S: StablePagedListField<T, N> + Send + Sync, T: Send + Sync {}

impl<S: StablePagedListField<T, N>, T: Copy, const N: usize> SharedPagedListReader<S, T, N> {
    /// 📏️ Quotes the shared owner and inline cursor state.
    pub fn birth_demand() -> RetirementDemand {
        demand(size_of::<Self>() + size_of::<Arc<S>>())
    }

    /// 🌱️ Retains the shared owner under a paid admission without allocating a new page.
    pub fn begin(source: &Arc<S>, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(Option<Self>, RetainedCloneProgress), ValueError>
    {
        let quote = Self::birth_demand();
        if !admit(effect, quote)? { return Ok((None, Default::default())); }
        Ok((Some(Self { owner: ManuallyDrop::new(Some(source.clone())), path: None }), progress(quote)))
    }

    /// 📐️ Quotes exactly the next item or link transfer at the requested index.
    pub fn read_demand(&self, index: usize) -> Result<RetirementDemand, ValueError> {
        let list = self.owner.as_ref().ok_or_else(fault)?.stable_paged_list();
        if index >= list.len() { return Err(fault()); }
        let page = index / list.page_items();
        Ok(demand(if self.path.as_ref().is_some_and(|path| path.page == page && path.level == 0) {
            size_of::<T>()
        } else {
            size_of::<Option<Path<T>>>()
        }))
    }

    /// 📖️ Advances one original link or copies the item from the current immutable leaf.
    /// The retained Arc and stable projection keep the pointer live and immutable for the turn.
    pub fn step(&mut self, index: usize, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(RetainedCloneProgress, Option<T>), ValueError>
    {
        let quote = self.read_demand(index)?;
        if !admit(effect, quote)? { return Ok((Default::default(), None)); }
        let list = self.owner.as_ref().ok_or_else(fault)?.stable_paged_list();
        let page_items = list.page_items();
        let page = index / page_items;
        let item = if let Some(path) = self.path.as_mut().filter(|path| path.page == page) {
            let node = unsafe { path.node.as_ref() };
            match (path.level, node) {
                (0, Page::Leaf { items, .. }) => Some(*items.get(index % page_items).ok_or_else(fault)?),
                (level, Page::Branch { children, .. }) if level > 0 => {
                    let child = children[PagedList::<T, N>::slot(page, level)].first().ok_or_else(fault)?;
                    path.node = NonNull::from(child);
                    path.level -= 1;
                    None
                }
                _ => return Err(fault()),
            }
        } else {
            let node = list.root.first().ok_or_else(fault)?;
            let level = match node { Page::Branch { height, .. } => *height, _ => 0 };
            self.path = Some(Path { node: NonNull::from(node), page, level });
            None
        };
        Ok((progress(quote), item))
    }

    /// 📏️ Quotes the pointer invalidation and shared header release.
    pub fn close_demand() -> RetirementDemand {
        demand(size_of::<Option<Path<T>>>() + 2 * size_of::<Option<Arc<S>>>())
    }

    /// ♻️ Returns the reader's share while the exact original owner remains retained by the caller.
    pub fn close(&mut self, source: &Arc<S>, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(bool, RetainedCloneProgress), ValueError>
    {
        let owner = self.owner.as_ref().ok_or_else(fault)?;
        if !Arc::ptr_eq(source, owner) { return Err(fault()); }
        let quote = Self::close_demand();
        if !admit(effect, quote)? { return Ok((false, Default::default())); }
        self.path = None;
        drop(self.owner.take());
        Ok((true, progress(quote)))
    }
}

fn demand(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn progress(quote: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() }
}

fn fault() -> ValueError {
    ValueError::invariant("shared paged reader lost original owner or path")
}

fn admit(effect: &mut RetainedAllocationEffect<'_>, quote: RetirementDemand) -> Result<bool, ValueError> {
    let grant = effect.grant();
    if grant.maximum_items == 0 || grant.maximum_copy_bytes < quote.copy_bytes
        || grant.maximum_depth < quote.depth || effect.remaining_work_units()? < 1 {
        return Ok(false);
    }
    if !effect.performed(1)? {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "shared paged reader exceeded Work"));
    }
    Ok(true)
}

impl<S, T, const N: usize> Drop for SharedPagedListReader<S, T, N> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.owner.is_none(), "shared paged reader requires funded close");
    }
}
