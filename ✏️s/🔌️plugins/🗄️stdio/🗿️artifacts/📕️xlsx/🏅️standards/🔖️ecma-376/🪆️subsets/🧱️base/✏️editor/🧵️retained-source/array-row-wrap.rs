//! 🧱 Reversible paid transfer of an array anchor into a newly authored worksheet row.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::XmlNode;
use std::mem::size_of;

type Storage = [usize; 3];

/// 📍 Remembers the physical row and child storage while the staged row is borrowed.
#[derive(Default)]
pub struct FundedArrayRow(Option<(Storage, Storage)>);

impl FundedArrayRow {
    pub(super) fn is_attached(&self) -> bool { self.0.is_some() }

    /// 📏 Quotes the node moves, two caller slots, vector header and placement witness.
    pub fn demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: 2 * size_of::<Option<XmlNode>>() + size_of::<XmlNode>() +
                size_of::<Vec<XmlNode>>() + size_of::<Option<(Storage, Storage)>>(),
            depth: 1, ..Default::default()
        }
    }

    /// 🧱 Wraps the existing cell in the paid empty row and returns it in the same slot.
    pub fn attach(&mut self, row: &mut Option<XmlNode>, slot: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(XmlNode::Element { name, attrs, children }) = row.as_ref() else { return Err(invalid()); };
        if self.0.is_some() || !(name == "row" || name.ends_with(":row")) || attrs.len() != 1 ||
            attrs[0].name != "r" || !children.is_empty() || children.capacity() == 0
        {
            return Err(invalid());
        }
        let row_id = storage(row.as_ref().expect("checked row")).expect("row element");
        let cell_id = slot.as_ref().and_then(storage).ok_or_else(invalid)?;
        let demand = Self::demand();
        if !paid(effect, demand)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let Some(XmlNode::Element { name, attrs, mut children }) = row.take() else { unreachable!() };
        children.push(slot.take().expect("checked cell element"));
        *slot = Some(XmlNode::Element { name, attrs, children });
        self.0 = Some((row_id, cell_id));
        Ok(complete(demand))
    }

    /// ♻️ Returns the exact original anchor to the slot and the empty row to its owner.
    pub fn detach(&mut self, row: &mut Option<XmlNode>, slot: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some((row_id, cell_id)) = self.0 else { return Err(invalid()); };
        let Some(staged @ XmlNode::Element { children, .. }) = slot.as_ref() else { return Err(invalid()); };
        if row.is_some() || storage(staged) != Some(row_id) || children.len() != 1 || storage(&children[0]) != Some(cell_id) {
            return Err(invalid());
        }
        let demand = Self::demand();
        if !paid(effect, demand)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let Some(XmlNode::Element { name, attrs, mut children }) = slot.take() else { unreachable!() };
        *slot = children.pop();
        *row = Some(XmlNode::Element { name, attrs, children });
        self.0 = None;
        Ok(complete(demand))
    }
}

fn storage(node: &XmlNode) -> Option<Storage> {
    let XmlNode::Element { name, attrs, children } = node else { return None; };
    Some([name.as_ptr() as usize, attrs.as_ptr() as usize, children.as_ptr() as usize])
}

fn paid(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.performed(1)?)
}

fn complete(demand: RetirementDemand) -> RetainedCloneStep {
    RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
}

fn invalid() -> ValueError { ValueError::invariant("array row requires its original cell and funded row storage") }
