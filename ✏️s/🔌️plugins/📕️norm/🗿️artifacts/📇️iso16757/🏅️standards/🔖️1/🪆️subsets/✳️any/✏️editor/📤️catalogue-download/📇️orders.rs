//! 📇️ The paid indexes of the catalogue export: source ordinals and entity numbers, never copied text.

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_os_kernel::{InferenceValues, InferenceWorkFailure};
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::{IfcCatalogueOrders, IfcNote, IfcOrder};
use semio_s_artifact_norm_iso16757_model::part_1::Catalogue;
use std::cmp::Ordering;

fn original(failure: InferenceWorkFailure) -> OriginalTurnFailure {
    match failure {
        InferenceWorkFailure::Original(original) => original,
        _ => ValueError::invariant("the catalogue index has no inference driver").into(),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State { #[default] Scan, Merge, Retire, Sorted, Merged }

/// 🔢️ A stable merge sort over source ordinals; rows already in order are never allocated.
#[derive(Default)]
pub(super) struct Ranked {
    current: InferenceValues<usize>,
    next: InferenceValues<usize>,
    selected: Option<usize>,
    state: State,
    extent: usize,
    width: usize,
    at: usize,
    left: usize,
    right: usize,
}

impl Ranked {
    pub(super) fn row(&self, rank: usize) -> Option<usize> {
        if self.width < 2 { (rank < self.extent).then_some(rank) } else { self.current.get(rank).copied() }
    }

    /// ⏭️ Performs one comparison, one row publication or one step of retiring the previous pass.
    pub(super) fn advance(&mut self, extent: usize, compare: impl Fn(usize, usize) -> Ordering, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        match self.state {
            State::Sorted | State::Merged => return Ok(true),
            State::Scan => {
                if !cx.charge_work_unit() { return Ok(false); }
                self.extent = extent;
                if self.at + 1 >= extent {
                    self.state = State::Sorted;
                } else if compare(self.at, self.at + 1).is_gt() {
                    (self.state, self.width, self.at) = (State::Merge, 1, 0);
                } else {
                    self.at += 1;
                }
            }
            State::Merge => {
                if !self.next.admit_source_step(cx)? || !self.next.initialize_step(extent, cx)? { return Ok(false); }
                if self.at == extent {
                    if cx.charge_work_unit() { self.state = State::Retire; }
                    return Ok(false);
                }
                if self.selected.is_none() {
                    if !cx.charge_work_unit() { return Ok(false); }
                    let block = self.at - self.at % (2 * self.width);
                    let (middle, end) = ((block + self.width).min(extent), (block + 2 * self.width).min(extent));
                    if self.at == block { (self.left, self.right) = (block, middle); }
                    let left = (self.left < middle).then(|| self.row(self.left)).flatten();
                    let right = (self.right < end).then(|| self.row(self.right)).flatten();
                    let first = match (left, right) { (Some(left), Some(right)) => compare(left, right).is_le(), (left, _) => left.is_some() };
                    if first { self.left += 1; self.selected = left; } else { self.right += 1; self.selected = right; }
                }
                if self.next.publish_step(self.at, &mut self.selected, cx)? { self.at += 1; }
            }
            State::Retire => {
                if !self.current.terminal_is_empty() {
                    self.current.close_step(cx)?;
                } else if cx.charge_work_unit() {
                    self.current = std::mem::take(&mut self.next);
                    (self.width, self.at) = (2 * self.width, 0);
                    self.state = if self.width >= extent { State::Merged } else { State::Merge };
                }
            }
        }
        Ok(false)
    }
}

/// 📇️ Every order and entity number the walk reads.
#[derive(Default)]
pub(super) struct Orders {
    ranks: [Ranked; 7],
    products: InferenceValues<u64>,
    references: InferenceValues<u64>,
    entity: Option<u64>,
    prepared: bool,
}

impl IfcCatalogueOrders for Orders {
    fn row(&self, order: IfcOrder, rank: usize) -> Option<usize> { self.ranks[order as usize].row(rank) }
    fn product_entity(&self, product: usize) -> Option<u64> { self.products.get(product).copied() }
    fn reference_entity(&self, rank: usize) -> Option<u64> { self.references.get(rank).copied() }
}

impl Orders {
    /// 🗂️ Sorts the next unfinished order of `orders`; true once all of them are ready.
    pub(super) fn sort(&mut self, orders: &[IfcOrder], catalogue: &Catalogue, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        for order in orders {
            let slot = *order as usize;
            let mut rank = std::mem::take(&mut self.ranks[slot]);
            let ready = rank.advance(order.extent(catalogue), |left, right| order.compare(catalogue, &*self, left, right), cx);
            self.ranks[slot] = rank;
            if !ready.map_err(original)? { return Ok(false); }
        }
        Ok(true)
    }

    /// 🔗️ Prepares what the checked catalogue needs for its cross references.
    pub(super) fn prepare(&mut self, catalogue: &Catalogue, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.prepared { return Ok(true); }
        if !self.sort(&IfcOrder::DERIVED, catalogue, cx)? { return Ok(false); }
        for (values, extent) in [(&mut self.products, catalogue.products.len()), (&mut self.references, catalogue.property_definitions.len())] {
            if !values.admit_source_step(cx).map_err(original)? || !values.initialize_step(extent, cx).map_err(original)? { return Ok(false); }
        }
        self.prepared = true;
        Ok(true)
    }

    pub(super) fn is_prepared(&self) -> bool { self.prepared }

    /// 📝️ Stores one entity number the walk has just written.
    pub(super) fn publish(&mut self, note: IfcNote, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let (values, row, entity) = match note {
            IfcNote::Product { product, entity } => (&mut self.products, product, entity),
            IfcNote::Reference { rank, entity } => (&mut self.references, rank, entity),
        };
        self.entity.get_or_insert(entity);
        values.publish_step(row, &mut self.entity, cx).map_err(original)
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.ranks.iter().all(|rank| rank.current.terminal_is_empty() && rank.next.terminal_is_empty()) && self.products.terminal_is_empty() && self.references.terminal_is_empty()
    }

    pub(super) fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(values) = self.ranks.iter().flat_map(|rank| [&rank.current, &rank.next]).find(|values| !values.terminal_is_empty()) { return values.retirement_demands(bytes); }
        [&self.products, &self.references].into_iter().find(|values| !values.terminal_is_empty()).map_or(Ok(Default::default()), |values| values.retirement_demands(bytes))
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if let Some(values) = self.ranks.iter_mut().flat_map(|rank| [&mut rank.current, &mut rank.next]).find(|values| !values.terminal_is_empty()) {
            values.close_step(cx).map_err(original)?;
        } else if let Some(values) = [&mut self.products, &mut self.references].into_iter().find(|values| !values.terminal_is_empty()) {
            values.close_step(cx).map_err(original)?;
        }
        Ok(())
    }
}
