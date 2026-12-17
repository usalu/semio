/// 🧺️ The original owners built from captured tag ranges.
pub struct XmlTagAccumulator {
    name: String,
    attrs: Vec<XmlAttr>,
    attr_name: String,
    attr_value: String,
    pending: Option<XmlTagItem>,
    pos: usize,
    entity: Option<usize>,
    entity_number: Option<(u32, u32, bool)>,
    end: Option<(usize, bool)>,
    source_identity: Option<(usize, usize, usize)>,
    name_done: bool,
    last: Option<XmlTagItem>,
}

/// 🧵️ One bounded accumulator turn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum XmlTagBuildTurn { More, Accepted, NeedsName, NeedsAttributeName, NeedsAttributeValue, NeedsAttributeSlot, Complete, Denied, Malformed }

/// 🎯️ The exact original string backing to reserve.
#[derive(Clone, Copy)]
pub enum XmlTagBuffer { Name, AttributeName, AttributeValue }

impl XmlTagAccumulator {
    /// 🌱️ Starts an empty, allocation-free owner.
    pub fn new() -> Self {
        Self { name: String::new(), attrs: Vec::new(), attr_name: String::new(), attr_value: String::new(), pending: None, pos: 0, entity: None, entity_number: None, end: None, source_identity: None, name_done: false, last: None }
    }

    /// 📥️ Holds one capture item until its complete owned form is retained.
    fn queue(&mut self, item: XmlTagItem, identity: (usize, usize, usize)) -> bool {
        if self.pending.is_some() || self.end.is_some() || self.last == Some(item) || self.source_identity.is_some_and(|prior| prior != identity) { return false; }
        if matches!(item, XmlTagItem::Name { .. }) == self.name_done { return false; }
        self.pos = match item { XmlTagItem::Name { start, .. } => start, XmlTagItem::Attribute { name_start, .. } => name_start, XmlTagItem::End { .. } => 0 };
        self.source_identity = Some(identity);
        self.pending = Some(item);
        true
    }

    /// 🌱️ Reports whether this inline owner has never acquired a source range or backing.
    pub fn is_pristine(&self) -> bool {
        self.name.capacity() == 0 && self.attrs.capacity() == 0 && self.attr_name.capacity() == 0 && self.attr_value.capacity() == 0 && self.pending.is_none() && self.pos == 0 && self.entity.is_none() && self.entity_number.is_none() && self.end.is_none() && self.source_identity.is_none() && !self.name_done && self.last.is_none()
    }

    fn buffer(&mut self, which: XmlTagBuffer) -> &mut String {
        match which { XmlTagBuffer::Name => &mut self.name, XmlTagBuffer::AttributeName => &mut self.attr_name, XmlTagBuffer::AttributeValue => &mut self.attr_value }
    }

    /// 🎟️ Replaces one original string backing under separately admitted copy, capacity, release and work.
    pub fn reserve_buffer(&mut self, which: XmlTagBuffer, capacity: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let text = self.buffer(which);
        let old = text.capacity();
        if capacity <= old || capacity > 32768 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "XML tag buffer growth must fit one page")); }
        let copy = old.checked_add(std::mem::size_of::<String>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "XML tag buffer extent overflow"))?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < capacity || grant.maximum_release_bytes < old || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag buffer marker occupied")); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        if text.try_reserve_exact(capacity - text.len()).is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "XML tag buffer allocation failed")); }
        let actual = text.capacity();
        *effect.actual() = Some(actual);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, released_bytes: old };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML tag buffer exceeded admitted capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    /// 🎟️ Reserves one bounded original attribute-vector replacement.
    pub fn reserve_attributes(&mut self, slots: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let unit = std::mem::size_of::<XmlAttr>();
        let old = self.attrs.capacity().checked_mul(unit).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "XML attribute extent overflow"))?;
        let target = self.attrs.capacity().checked_add(slots).and_then(|n| n.checked_mul(unit)).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "XML attribute extent overflow"))?;
        let copy = old.checked_add(std::mem::size_of::<Vec<XmlAttr>>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "XML attribute copy extent overflow"))?;
        if slots == 0 || target > 32768 || copy > 32768 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "XML attribute growth must fit one page")); }
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < target || grant.maximum_release_bytes < old || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML attribute marker occupied")); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *effect.actual() = Some(0);
        if self.attrs.try_reserve_exact(target / unit - self.attrs.len()).is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "XML attribute allocation failed")); }
        let actual = self.attrs.capacity() * unit;
        *effect.actual() = Some(actual);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, released_bytes: old };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "XML attributes exceeded admitted capacity").with_retained_progress(receipt)); }
        Ok(receipt)
    }

    /// ⏱️ Copies at most one scalar or moves one completed attribute after work and metadata admission.
    fn advance(&mut self, source: &str, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(XmlTagBuildTurn, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        use semio_framework_value::RetainedCloneProgress;
        let copy = std::mem::size_of::<XmlTagAccumulator>() + std::mem::size_of::<XmlAttr>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok((XmlTagBuildTurn::Denied, Default::default())); }
        if !effect.performed(copy as u64)? { return Ok((XmlTagBuildTurn::Denied, Default::default())); }
        let result = match self.pending {
            None => XmlTagBuildTurn::Malformed,
            Some(XmlTagItem::End { end, empty }) => { self.end = Some((end, empty)); self.pending = None; XmlTagBuildTurn::Complete }
            Some(XmlTagItem::Name { end, .. }) => {
                if self.pos == end { self.last = self.pending.take(); self.name_done = true; XmlTagBuildTurn::Accepted }
                else if self.pos > end || !source.is_char_boundary(self.pos) || end > source.len() { XmlTagBuildTurn::Malformed }
                else { let c = source[self.pos..].chars().next().unwrap(); if self.name.capacity() - self.name.len() < c.len_utf8() { XmlTagBuildTurn::NeedsName } else { self.name.push(c); self.pos += c.len_utf8(); XmlTagBuildTurn::More } }
            }
            Some(XmlTagItem::Attribute { name_end, value_start, value_end, .. }) => {
                if self.pos < name_end {
                    let c = source[self.pos..].chars().next().unwrap();
                    if self.attr_name.capacity() - self.attr_name.len() < c.len_utf8() { XmlTagBuildTurn::NeedsAttributeName }
                    else { self.attr_name.push(c); self.pos += c.len_utf8(); XmlTagBuildTurn::More }
                } else if self.pos == name_end { self.pos = value_start; XmlTagBuildTurn::More }
                else if self.pos < value_start || self.pos > value_end || value_end > source.len() || !source.is_char_boundary(self.pos) { XmlTagBuildTurn::Malformed }
                else if self.pos == value_end {
                    if self.entity.is_some() { XmlTagBuildTurn::Malformed }
                    else if self.attrs.len() == self.attrs.capacity() { XmlTagBuildTurn::NeedsAttributeSlot }
                    else { self.attrs.push(XmlAttr { name: std::mem::take(&mut self.attr_name), value: std::mem::take(&mut self.attr_value) }); self.last = self.pending.take(); XmlTagBuildTurn::Accepted }
                } else {
                    let c = source[self.pos..].chars().next().unwrap();
                    if let Some(start) = self.entity {
                        if c == ';' {
                            let decoded = if let Some((number, _, digits)) = self.entity_number { if digits { char::from_u32(number) } else { None } } else { match &source[start..self.pos] { "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some(39 as char), _ => None } };
                            match decoded { None => XmlTagBuildTurn::Malformed, Some(decoded) if self.attr_value.capacity() - self.attr_value.len() < decoded.len_utf8() => XmlTagBuildTurn::NeedsAttributeValue, Some(decoded) => { self.attr_value.push(decoded); self.entity = None; self.entity_number = None; self.pos += 1; XmlTagBuildTurn::More } }
                        } else if self.pos == start && c == '#' { self.entity_number = Some((0, 10, false)); self.pos += 1; XmlTagBuildTurn::More }
                        else if let Some((number, radix, digits)) = self.entity_number {
                            if self.pos == start + 1 && (c == 'x' || c == 'X') { self.entity_number = Some((0, 16, false)); self.pos += 1; XmlTagBuildTurn::More }
                            else if let Some(next) = c.to_digit(radix).and_then(|digit| number.checked_mul(radix).and_then(|value| value.checked_add(digit))) { self.entity_number = Some((next, radix, true)); self.pos += c.len_utf8(); XmlTagBuildTurn::More }
                            else { let _ = digits; XmlTagBuildTurn::Malformed }
                        } else if self.pos - start >= 4 { XmlTagBuildTurn::Malformed }
                        else { self.pos += c.len_utf8(); XmlTagBuildTurn::More }
                    } else if c == '&' { self.pos += 1; self.entity = Some(self.pos); XmlTagBuildTurn::More }
                    else if self.attr_value.capacity() - self.attr_value.len() < c.len_utf8() { XmlTagBuildTurn::NeedsAttributeValue }
                    else { self.attr_value.push(c); self.pos += c.len_utf8(); XmlTagBuildTurn::More }
                }
            }
        };
        Ok((result, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }
}

/// 🧷️ A start-tag publication frontier.
pub enum XmlTagCommitTurn { Denied, NeedsOpenSlot, NeedsChildSlot, Committed }
