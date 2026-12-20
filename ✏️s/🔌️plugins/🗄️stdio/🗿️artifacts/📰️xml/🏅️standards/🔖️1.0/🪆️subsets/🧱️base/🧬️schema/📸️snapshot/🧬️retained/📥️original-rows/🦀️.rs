//! 📥️ Original retained XML row placement for incrementally authored documents.
use super::{RetainedXmlAttribute, RetainedXmlDocument, RetainedXmlNode, RetainedXmlNodeKind};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_persistent::list::{PagedList, PagedListReservationFailure, PagedListReservationOutcome};

impl RetainedXmlDocument {
    /// 📏️ Quotes the next attribute backing reservation or donation.
    pub fn attribute_append_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        append_demand(&self.attributes)
    }

    /// 🏷️ Donates an authored attribute into the next indexed slot.
    pub fn append_attribute_original(&mut self, attribute: &mut Option<RetainedXmlAttribute>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        append_row(&mut self.attributes, attribute, effect)
    }

    /// 📐️ Quotes the next node backing reservation or donation.
    pub fn node_append_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        append_demand(&self.nodes)
    }

    /// 🌱️ Donates one unlinked node after its children and attributes exist.
    pub fn append_node_original(&mut self, node: &mut Option<RetainedXmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        if let Some(node) = node.as_ref() {
            if node.next_sibling.is_some() {
                return invalid_row("an authored XML node must be linked after donation");
            }
            if let RetainedXmlNodeKind::Element { first_attribute, attribute_count, first_child, .. } = &node.value {
                if first_attribute.checked_add(*attribute_count).is_none_or(|end| end > self.attributes.len())
                    || first_child.is_some_and(|index| index >= self.nodes.len())
                {
                    return invalid_row("an authored XML node references an unfinished child or attribute");
                }
            }
        }
        append_row(&mut self.nodes, node, effect)
    }

    /// 🔗️ Quotes one indexed sibling update and its payload.
    pub fn next_link_demand(&self, previous: usize, next: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if previous >= next || next >= self.nodes.len() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "an authored XML sibling must point to a later node"));
        }
        let depth = self.nodes.next_get_depth_demand(previous).map_err(ValueError::from)?;
        let work = self.nodes.get_source_work_demand(previous)?.checked_add(1)
            .ok_or_else(|| ValueError::invariant("XML sibling update exceeds Work"))?;
        Ok((RetirementDemand { copy_bytes: size_of::<Option<usize>>(), depth, ..Default::default() }, work))
    }

    /// 🧷️ Links two previously donated siblings through a single paid indexed mutation.
    pub fn link_siblings_original(&mut self, previous: usize, next: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_work();
        let result = (|| {
            let (demand, work) = self.next_link_demand(previous, next)?;
            if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            if !effect.performed(work)? {
                return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "XML sibling update exceeded Work"));
            }
            let node = self.nodes.get_mut(previous).ok_or_else(|| ValueError::invariant("XML sibling disappeared"))?;
            match node.next_sibling {
                None => node.next_sibling = Some(next),
                Some(existing) if existing == next => return Ok(RetainedCloneStep::Complete(Default::default())),
                Some(_) => return Err(ValueError::invariant("XML sibling was already linked to a different node")),
            }
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
    /// 👑️ Finalizes the most recently donated node as the document root.
    pub fn select_root_original(&mut self, root: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_work();
        let result = (|| {
            if self.root == Some(root) { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if self.root.is_some() || self.nodes.len().checked_sub(1) != Some(root) {
                return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "the authored XML root must be the last donated node"));
            }
            let copy_bytes = size_of::<Option<usize>>();
            let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
            if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            if !effect.performed(1)? {
                return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "XML root selection exceeded Work"));
            }
            self.root = Some(root);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

}

fn append_demand<T, const N: usize>(rows: &PagedList<T, N>) -> Result<(RetirementDemand, u64), ValueError> {
    if rows.has_reserved_slot() {
        return Ok((rows.push_reserved_source_demand()?, rows.push_reserved_source_work_demand()?));
    }
    let demand = RetirementDemand {
        copy_bytes: rows.next_reserve_copy_byte_demand()?,
        capacity_bytes: rows.next_allocation_bytes()?,
        depth: rows.next_reserve_depth_demand()?,
        ..Default::default()
    };
    Ok((demand, rows.reserve_one_work_demand()?))
}

fn append_row<T, const N: usize>(rows: &mut PagedList<T, N>, input: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
    if input.is_none() {
        return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 };
    }
    if rows.has_reserved_slot() { return rows.push_reserved_effect(input, effect); }
    let turn = rows.reserve_one_funded(effect);
    let result = match turn.result {
        Ok(PagedListReservationOutcome::Denied) => Ok(RetainedCloneStep::Progress(Default::default())),
        Ok(PagedListReservationOutcome::Ready(progress)) => Ok(RetainedCloneStep::Progress(progress)),
        Err(PagedListReservationFailure::Work(error)) => Err(error),
        Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
            Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress {
                copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default()
            }))
        }
    };
    RetainedWorkOutcome { result, work: turn.work }
}

fn invalid_row(message: &'static str) -> RetainedWorkOutcome {
    RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::InvalidValue, message)), work: 0 }
}

