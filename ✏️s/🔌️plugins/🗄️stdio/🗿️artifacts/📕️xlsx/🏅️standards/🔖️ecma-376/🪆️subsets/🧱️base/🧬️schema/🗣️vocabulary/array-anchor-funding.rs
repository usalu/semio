//! 🎟 Funded assembly and unwind of an existing XML array anchor cursor.
use super::array_anchor::{ArrayAnchorCursor, ArrayAnchorParts};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use std::mem::size_of;

/// 🧵 Moves original components inside one scheduler turn at a time.
pub struct FundedArrayAnchor(ArrayAnchorCursor, Option<[usize; 9]>);

impl FundedArrayAnchor {
    /// 📏 Quotes the original parts and empty cursor slots.
    pub fn receive_demand() -> RetirementDemand {
        copy_demand(size_of::<Option<ArrayAnchorParts>>() + size_of::<Option<Self>>())
    }

    /// 📥 Admits the exact authored fields and their already paid buffers.
    pub fn receive(input: &mut Option<ArrayAnchorParts>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || !input.as_ref().is_some_and(ArrayAnchorParts::has_empty_backing) {
            return Err(ValueError::invariant("array XML cursor requires original parts with paid backing"));
        }
        apply(effect, Self::receive_demand(), || {
            let parts = input.take().expect("checked original anchor parts");
            match ArrayAnchorCursor::new(parts) {
                Ok(cursor) => {
                    *output = Some(Self(cursor, None));
                    Ok(true)
                }
                Err(returned) => {
                    *input = Some(returned);
                    Err("array XML cursor refused original parts")
                }
            }
        })
    }

    /// 📏 Quotes the actual component and slot writes for the next assembly move.
    pub fn advance_demand(&self) -> Result<RetirementDemand, ValueError> {
        match self.0.structural_state() {
            Some((5, false)) => Ok(RetirementDemand::default()),
            Some((phase, false)) => Ok(component_demand(phase)),
            _ => Err(ValueError::invariant("array XML cursor is not assembling")),
        }
    }

    /// ⏭ Moves one original field into its final vector slot.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        apply(effect, self.advance_demand()?, || self.0.advance(1))
    }

    /// 📏 Quotes transfer of the finished XML node and clearing its parts.
    pub fn finish_demand() -> RetirementDemand {
        copy_demand(size_of::<Option<XmlNode>>() + size_of::<Option<ArrayAnchorParts>>() + size_of::<Option<[usize; 9]>>())
    }

    /// 📤 Transfers the original completed node to an empty caller slot.
    pub fn finish(&mut self, output: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.0.structural_state() != Some((5, false)) || output.is_some() {
            return Err(ValueError::invariant("array XML cursor has no transferable output"));
        }
        apply(effect, Self::finish_demand(), || {
            let complete = self.0.finish(output)?;
            self.1 = output.as_ref().and_then(completed_storage);
            Ok(complete)
        })
    }

    /// 📏 Quotes recovery of the original node before irreversible publication.
    pub fn reclaim_demand() -> RetirementDemand { Self::finish_demand() }

    /// 🔄 Restores transferred storage so retirement can recover the original expression.
    pub fn reclaim(&mut self, input: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.1.is_none() || self.1 != input.as_ref().and_then(completed_storage) {
            return Err(ValueError::invariant("array XML cursor requires its original completed node"));
        }
        apply(effect, Self::reclaim_demand(), || {
            let complete = self.0.restore_finished(input)?;
            self.1 = None;
            Ok(complete)
        })
    }

    /// 📏 Quotes sealing the cursor against further forward moves.
    pub fn seal_demand() -> RetirementDemand { copy_demand(size_of::<bool>()) }

    /// 🛑 Seals the cursor before returning any components.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.1.is_some() { return Err(ValueError::invariant("completed array anchor must return before cursor retirement")); }
        if !matches!(self.0.structural_state(), Some((_, false))) {
            return Ok(RetainedCloneStep::Complete(Default::default()));
        }
        apply(effect, Self::seal_demand(), || {
            self.0.begin_close();
            Ok(true)
        })
    }

    /// 📏 Quotes one inverse component move in the sealed cursor.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.1.is_some() { return Err(ValueError::invariant("completed array anchor must return before cursor retirement")); }
        match self.0.structural_state() {
            Some((0, true)) | None => Ok(RetirementDemand::default()),
            Some((phase, true)) => Ok(component_demand(phase - 1)),
            _ => Err(ValueError::invariant("array XML cursor has not begun retirement")),
        }
    }

    /// ♻️ Returns one component to its original input field.
    pub fn unwind(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        apply(effect, self.close_demand()?, || self.0.close_step(1))
    }

    /// 📏 Quotes handback of the exact unwound parts.
    pub fn return_demand() -> RetirementDemand { copy_demand(2 * size_of::<Option<ArrayAnchorParts>>()) }

    /// 🫴 Returns original storage and formula for separately controlled retirement.
    pub fn take_parts(&mut self, output: &mut Option<ArrayAnchorParts>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.0.structural_state() != Some((0, true)) || output.is_some() {
            return Err(ValueError::invariant("array XML cursor has no returnable parts"));
        }
        apply(effect, Self::return_demand(), || self.0.take_parts(output))
    }
}

fn completed_storage(node: &XmlNode) -> Option<[usize; 9]> {
    let XmlNode::Element { name, attrs, children } = node else { return None; };
    let [XmlNode::Element { name: formula, attrs: formula_attrs, children: formula_children }] = children.as_slice() else { return None; };
    let [XmlNode::Text { text }] = formula_children.as_slice() else { return None; };
    if attrs.len() != 1 || formula_attrs.len() != 2 { return None; }
    Some([
        name.as_ptr() as usize, attrs.as_ptr() as usize, children.as_ptr() as usize,
        formula.as_ptr() as usize, formula_attrs.as_ptr() as usize, formula_children.as_ptr() as usize,
        text.as_ptr() as usize, text.len(), text.capacity(),
    ])
}

fn copy_demand(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn component_demand(phase: u8) -> RetirementDemand {
    let bytes = match phase {
        0..=2 => 2 * size_of::<XmlAttr>() + size_of::<Vec<XmlAttr>>(),
        3 => size_of::<String>() + size_of::<XmlNode>() + size_of::<Vec<XmlNode>>(),
        4 => size_of::<String>() + size_of::<XmlNode>() + size_of::<Vec<XmlAttr>>() + 2 * size_of::<Vec<XmlNode>>(),
        _ => unreachable!("array XML cursor phase"),
    };
    copy_demand(bytes + size_of::<u8>())
}

fn apply(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, action: impl FnOnce() -> Result<bool, &'static str>) -> Result<RetainedCloneStep, ValueError> {
    if demand.copy_bytes == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
    if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
        return Ok(RetainedCloneStep::Progress(Default::default()));
    }
    let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
    let complete = action().map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?;
    Ok(if complete { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
}
