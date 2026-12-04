//! 🧰 Prepares all owned strings and vectors for one original XLSX array anchor.
use super::{array_anchor::ArrayAnchorParts, array_anchor_backing::ArrayAnchorBacking, array_anchor_lexemes::{ArrayAnchorCoordinates, ArrayAnchorNameCursor, ArrayAnchorText, ArrayAnchorXmlName}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use std::mem::{size_of, take};

const FIELDS: usize = 8;
type TextSlot = Option<(usize, ArrayAnchorText)>;

/// 🧮 Owns partial input and reborrows the original worksheet name on each advance.
pub struct ArrayAnchorInput {
    name: ArrayAnchorNameCursor,
    coordinates: ArrayAnchorCoordinates,
    fields: [Option<String>; FIELDS],
    text: TextSlot,
    backing: ArrayAnchorBacking,
    row: bool,
    closing: bool,
}

impl ArrayAnchorInput {
    /// 📏 Quotes the empty assembly slot before any allocation.
    pub fn receive_demand() -> RetirementDemand { copy(size_of::<Option<Self>>()) }

    /// 📥 Admits the validated original placement inputs into an empty builder.
    pub fn receive(parent: &str, coordinates: &ArrayAnchorCoordinates, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        Self::receive_for(parent, coordinates, false, output, effect)
    }

    /// 🧱 Starts preparing an original worksheet's missing parent row.
    pub fn receive_row(parent: &str, coordinates: &ArrayAnchorCoordinates, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if parent != "sheetData" && !parent.ends_with(":sheetData") {
            return Err(ValueError::invariant("array row input requires its original sheetData parent"));
        }
        Self::receive_for(parent, coordinates, true, output, effect)
    }

    fn receive_for(parent: &str, coordinates: &ArrayAnchorCoordinates, row: bool, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("array XML input slot is occupied")); }
        let demand = Self::receive_demand();
        if !paid(effect, demand)? { return Ok(waiting()); }
        *output = Some(Self { name: ArrayAnchorNameCursor::new(parent), coordinates: *coordinates, fields: Default::default(), text: None, backing: if row { ArrayAnchorBacking::for_row() } else { Default::default() }, row, closing: false });
        Ok(RetainedCloneStep::Complete(receipt(demand)))
    }

    /// 🔐 Checks the original parent allocation and exact validated coordinate text.
    pub fn matches_placement(&self, parent: &str, coordinates: &ArrayAnchorCoordinates) -> bool {
        self.name.matches_parent(parent) && &self.coordinates == coordinates
    }

    /// ✅ Reports whether the original formula and cursor fields can be transferred.
    pub fn is_ready(&self) -> bool {
        !self.closing && self.next_field().is_none() && self.backing.ready()
    }

    /// 📏 Quotes the next prefix, text or backing action.
    pub fn next_demand(&self, parent: &str) -> Option<RetirementDemand> {
        if self.closing || !self.name.matches_parent(parent) { return None; }
        let Some(prefix) = self.name.prefix(parent) else { return Some(ArrayAnchorNameCursor::step_demand()); };
        let Some(index) = self.next_field() else { return self.backing.next_demand(); };
        Some(match &self.text {
            Some((active, text)) if *active == index => text.demand(field_parts(index, prefix, &self.coordinates, self.row)).unwrap_or_else(ArrayAnchorText::transfer_demand),
            _ => copy(size_of::<TextSlot>()),
        })
    }

    /// ⏭ Performs only the independently admitted next action.
    pub fn advance(&mut self, parent: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing || !self.name.matches_parent(parent) { return Err(ValueError::invariant("array XML input requires its live original parent")); }
        let Some(prefix) = self.name.prefix(parent) else {
            let step = self.name.advance(parent, effect)?;
            if matches!(step, RetainedCloneStep::Complete(_)) && self.name.prefix(parent).is_none() {
                return Err(ValueError::invariant("array XML parent is not a qualified row or sheetData").with_retained_progress(step.progress()));
            }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        };
        let Some(index) = self.next_field() else { return self.backing.advance(effect); };
        let parts = field_parts(index, prefix, &self.coordinates, self.row);
        if let Some((active, text)) = &mut self.text {
            if *active == index {
                let step = if text.demand(parts).is_some() { text.advance(parts, effect)? } else { text.take(&mut self.fields[index], effect)? };
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
        }
        let demand = copy(size_of::<TextSlot>());
        if !paid(effect, demand)? { return Ok(waiting()); }
        let text = ArrayAnchorText::new(parts).map_err(|error| error.with_retained_progress(receipt(demand)))?;
        self.text = Some((index, text));
        Ok(RetainedCloneStep::Progress(receipt(demand)))
    }

    /// 📏 Quotes the original formula, completed fields, buffers, and destination slot.
    pub fn take_demand() -> RetirementDemand {
        copy(size_of::<[Option<String>; FIELDS]>() + size_of::<TextSlot>() + size_of::<Option<String>>() +
             size_of::<Option<ArrayAnchorParts>>() + ArrayAnchorBacking::transfer_demand().copy_bytes + size_of::<bool>())
    }

    /// 🫴 Moves the caller's original formula directly into the complete cursor input.
    pub fn take_parts(&mut self, formula: &mut Option<String>, output: &mut Option<ArrayAnchorParts>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.row || !self.is_ready() || formula.as_ref().is_none_or(String::is_empty) || output.is_some() {
            return Err(ValueError::invariant("array XML input is not ready to transfer"));
        }
        let demand = Self::take_demand();
        if !paid(effect, demand)? { return Ok(waiting()); }
        let [cell_name, formula_name, r, reference, t, array_type, key, array_ref] =
            take(&mut self.fields).map(|field| field.expect("completed XML field"));
        let mut parts = ArrayAnchorParts {
            cell_name, formula_name, reference: XmlAttr { name: r, value: reference },
            array_type: XmlAttr { name: t, value: array_type }, array_ref: XmlAttr { name: key, value: array_ref },
            expression: formula.take().expect("checked original formula"),
            cell_attrs: Vec::new(), formula_attrs: Vec::new(), formula_children: Vec::new(), cell_children: Vec::new(),
        };
        self.backing.move_into(&mut parts);
        self.text = None;
        self.closing = true;
        *output = Some(parts);
        Ok(RetainedCloneStep::Complete(receipt(demand)))
    }

    /// 📏 Quotes transfer of the prepared row fields and the two paid vector headers.
    pub fn take_row_demand() -> RetirementDemand {
        copy(3 * size_of::<Option<String>>() + size_of::<XmlAttr>() + size_of::<TextSlot>() +
            size_of::<Option<XmlNode>>() + 4 * size_of::<Vec<XmlAttr>>() + 2 * size_of::<bool>())
    }

    /// 📦 Moves the prepared row into its caller's empty slot without allocating.
    pub fn take_row(&mut self, output: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.row || !self.is_ready() || output.is_some() { return Err(ValueError::invariant("array row input is not ready to transfer")); }
        let demand = Self::take_row_demand();
        if !paid(effect, demand)? { return Ok(waiting()); }
        let [name, attribute, value] = std::array::from_fn(|index| self.fields[index].take().expect("completed XML row field"));
        let (mut attrs, children) = self.backing.move_into_row();
        attrs.push(XmlAttr { name: attribute, value });
        *output = Some(XmlNode::Element { name, attrs, children });
        self.text = None;
        self.closing = true;
        Ok(RetainedCloneStep::Complete(receipt(demand)))
    }

    /// 📉 Quotes sealing, returning the active text, or releasing one held field or buffer.
    pub fn close_demand(&self) -> RetirementDemand {
        if !self.closing { return copy(size_of::<bool>()); }
        if let Some((_, text)) = &self.text {
            return if text.is_terminal() { copy(size_of::<TextSlot>()) } else { text.close_demand() };
        }
        if let Some(index) = self.last_field() {
            return RetirementDemand { release_bytes: self.fields[index].as_ref().expect("held XML field").capacity(), ..copy(size_of::<Option<String>>()) };
        }
        if self.backing.is_empty() { return RetirementDemand::default(); }
        self.backing.close_demand()
    }

    /// ♻️ Returns one owned allocation at a time without consuming the caller's formula.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.close_demand();
        if !self.closing {
            if !paid(effect, demand)? { return Ok(waiting()); }
            self.closing = true;
            return Ok(RetainedCloneStep::Progress(receipt(demand)));
        }
        if let Some((_, text)) = &mut self.text {
            if !text.is_terminal() { return Ok(RetainedCloneStep::Progress(text.close(effect)?.progress())); }
            if !paid(effect, demand)? { return Ok(waiting()); }
            self.text = None;
            return Ok(RetainedCloneStep::Progress(receipt(demand)));
        }
        if let Some(index) = self.last_field() {
            if !paid(effect, demand)? { return Ok(waiting()); }
            drop(self.fields[index].take());
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { released_bytes: demand.release_bytes, ..receipt(demand) }));
        }
        if self.backing.is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        self.backing.close(effect)
    }

    fn next_field(&self) -> Option<usize> { self.fields[..if self.row { 3 } else { FIELDS }].iter().position(Option::is_none) }
    fn last_field(&self) -> Option<usize> { self.fields.iter().rposition(Option::is_some) }
}

impl Drop for ArrayAnchorInput {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.text.is_none() && self.last_field().is_none() && self.backing.is_empty(),
            "array XML input requires paid retirement or handback");
    }
}

fn field_parts<'a>(index: usize, prefix: &'a str, coordinates: &'a ArrayAnchorCoordinates, row: bool) -> [&'a str; 3] {
    if row {
        return match index {
            0 => ArrayAnchorXmlName::Row.parts(prefix),
            1 => ["r", "", ""],
            2 => [coordinates.decimal_row(), "", ""],
            _ => unreachable!("array XML row field"),
        };
    }
    let literal = match index {
        0 => return ArrayAnchorXmlName::Cell.parts(prefix),
        1 => return ArrayAnchorXmlName::Formula.parts(prefix),
        2 => "r",
        3 => coordinates.reference(),
        4 => "t",
        5 => "array",
        6 => "ref",
        7 => coordinates.range(),
        _ => unreachable!("array XML input field"),
    };
    [literal, "", ""]
}

fn copy(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn paid(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.performed(1)?)
}
fn waiting() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn receipt(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}
