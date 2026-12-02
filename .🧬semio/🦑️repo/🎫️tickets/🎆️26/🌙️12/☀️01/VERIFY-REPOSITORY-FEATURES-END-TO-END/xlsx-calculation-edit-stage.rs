//! ♻️ Staged reversible calculation-property construction from admitted original owners.
use super::{CalculationPlacement, SetCalculationProperties, XmlAttr, XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNode, XmlNodeDiff};

/// 📦 Owns a verified original property clone and a separately admitted forward node.
pub struct CalculationEditParts {
    pub forward_path: String,
    pub inverse_path: String,
    pub original: Option<XmlNode>,
    pub forward: Option<XmlNode>,
    pub flag: Option<XmlAttr>,
    pub modified: Vec<XmlChildModified>,
    pub added: Vec<XmlChildAdded>,
}

/// 📤 Transfers both mutations and the replaced flag allocation for separate retirement.
pub struct CalculationEdit {
    pub forward_path: String,
    pub forward: XmlNodeDiff,
    pub inverse: SetCalculationProperties,
    pub displaced_flag: Option<XmlAttr>,
}

/// 🧮 Writes one property flag and one forward diff edge in separate granted turns.
pub struct CalculationEditCursor {
    placement: CalculationPlacement,
    parts: CalculationEditParts,
    replaced: Option<XmlAttr>,
    done: bool,
}

impl CalculationEditCursor {
    /// 🔐 Takes owners only after checking their spare capacity and expected origin.
    pub fn new(placement: CalculationPlacement, parts: CalculationEditParts) -> Result<Self, CalculationEditParts> {
        if placement.existing.is_some_and(|location| location.already_enabled) {
            return Err(parts);
        }
        let Some(XmlNode::Element { attrs, .. }) = &parts.forward else { return Err(parts) };
        let existing = placement.existing;
        let has_valid_flag = match existing.and_then(|location| location.full_calc_attribute) {
            Some(index) => attrs.get(index).is_some_and(|attr| attr.name == "fullCalcOnLoad"),
            None => attrs.len() < attrs.capacity(),
        };
        let reserved_slot = if existing.is_some() { parts.modified.capacity() } else { parts.added.capacity() };
        if !has_valid_flag || reserved_slot == 0 || existing.is_some() != parts.original.is_some()
            || !parts.modified.is_empty() || !parts.added.is_empty()
            || !parts.flag.as_ref().is_some_and(|flag| flag.name == "fullCalcOnLoad" && flag.value == "1") {
            return Err(parts);
        }
        Ok(Self { placement, parts, replaced: None, done: false })
    }

    /// ⏭ Performs one flag transfer or one diff edge without allocating.
    pub fn advance(&mut self, fuel: usize) -> bool {
        if fuel == 0 || self.done { return self.done; }
        if let Some(flag) = self.parts.flag.take() {
            let Some(XmlNode::Element { attrs, .. }) = &mut self.parts.forward else { unreachable!() };
            if let Some(index) = self.placement.existing.and_then(|location| location.full_calc_attribute) {
                self.replaced = Some(std::mem::replace(&mut attrs[index], flag));
            } else {
                attrs.push(flag);
            }
            return false;
        }
        let node = self.parts.forward.take().expect("marked calculation properties");
        if let Some(location) = self.placement.existing {
            self.parts.modified.push(XmlChildModified { index: location.index, diff: XmlNodeDiff::Replace { node: Some(node) } });
        } else {
            self.parts.added.push(XmlChildAdded { index: self.placement.insertion, item: node });
        }
        self.done = true;
        true
    }

    /// ♻ Recovers the admitted owners at either construction stage for controlled retirement.
    pub fn cancel(mut self) -> CalculationEditParts {
        if self.done {
            self.parts.forward = if self.placement.existing.is_some() {
                let XmlNodeDiff::Replace { node } = self.parts.modified.pop().expect("calculation replacement").diff else { unreachable!() };
                node
            } else {
                Some(self.parts.added.pop().expect("calculation insertion").item)
            };
        }
        if self.parts.flag.is_none() {
            let Some(XmlNode::Element { attrs, .. }) = &mut self.parts.forward else { unreachable!() };
            self.parts.flag = if let Some(index) = self.placement.existing.and_then(|location| location.full_calc_attribute) {
                Some(std::mem::replace(&mut attrs[index], self.replaced.take().expect("displaced flag")))
            } else {
                attrs.pop()
            };
        }
        self.parts
    }

    /// 🧾 Emits the exact existing inverse shape and retains the displaced allocation.
    pub fn finish(mut self) -> Result<CalculationEdit, Self> {
        if !self.done { return Err(self); }
        let forward = XmlNodeDiff::Element(XmlElementDiff { children: Some(XmlChildrenDiff {
            removed: Vec::new(), modified: std::mem::take(&mut self.parts.modified), added: std::mem::take(&mut self.parts.added),
        }), ..Default::default() });
        let inverse = SetCalculationProperties {
            part_path: self.parts.inverse_path, node: self.parts.original,
            index: self.placement.existing.map(|location| location.index),
        };
        Ok(CalculationEdit { forward_path: self.parts.forward_path, forward, inverse, displaced_flag: self.replaced })
    }
}
