//! 🧷 Paid worksheet successor reference edits for deletion and reinsertion.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlAttrAdded, XmlAttributesDiff}, snapshot::{XmlAttr, XmlNode}};
use std::mem::{size_of, take};

#[derive(Clone, Copy)]
enum Stage { Order, Rows, Measure, Allocate(usize), Copy, Move, Done }

/// 🧷 Selects the generated reference edit after the exact successor has been proved.
pub enum SuccessorReferenceEdit<'a> { Append(&'a str), Remove }

/// 📦 Owns paid sparse successor attributes until transfer or retirement.
pub struct SuccessorPatchDraft {
    source: (u64, usize, usize, usize),
    path: [usize; 3],
    reference: Option<([u8; 10], usize)>,
    count: usize,
    index: usize,
    length: Option<usize>,
    text: Option<String>,
    name: Option<String>,
    attributes: XmlAttributesDiff,
}

impl SuccessorPatchDraft {
    /// 📥 Binds the exact worksheet successor under the caller's paid source proof.
    pub fn receive(root: RetainedCloneRef<'_, XmlNode>, path: [usize; 3], edit: SuccessorReferenceEdit<'_>) -> Result<Self, ValueError> {
        let attrs = source_attrs(root.get(), path)?;
        attrs.len().checked_add(3).ok_or_else(fault)?;
        let (reference, count) = match edit {
            SuccessorReferenceEdit::Append(reference) => {
                let mut bytes = [0; 10];
                if reference.is_empty() || reference.len() > bytes.len() || !reference.is_ascii() { return Err(fault()); }
                bytes[..reference.len()].copy_from_slice(reference.as_bytes());
                (Some((bytes, reference.len())), attrs.len() + 1)
            }
            SuccessorReferenceEdit::Remove => {
                if attrs.last().is_none_or(|attr| attr.name != "r") { return Err(fault()); }
                (None, attrs.len() - 1)
            }
        };
        Ok(Self {
            source: root.reference_identity(), path, reference, count, index: 0,
            length: None, text: None, name: None, attributes: Default::default(),
        })
    }

    fn next(&self) -> Stage {
        if self.ready() { Stage::Done }
        else if self.count != 0 && self.attributes.order.capacity() == 0 { Stage::Order }
        else if self.attributes.added.capacity() == 0 && self.attributes.removed.capacity() == 0 { Stage::Rows }
        else if let Some(length) = self.length {
            match self.text.as_ref() {
                None => Stage::Allocate(length),
                Some(text) if text.len() < length => Stage::Copy,
                Some(_) => Stage::Move,
            }
        } else { Stage::Measure }
    }

    /// ✅ Reports whether the complete patch can be transferred.
    pub fn ready(&self) -> bool { self.index > self.count + usize::from(self.reference.is_some()) }

    /// 📏 Quotes the next allocation, copy or transfer.
    pub fn quote(&self) -> Result<RetirementDemand, ValueError> {
        Ok(match self.next() {
            Stage::Order => allocation::<String>(self.count)?,
            Stage::Rows if self.reference.is_some() => allocation::<XmlAttrAdded>(1)?,
            Stage::Rows => allocation::<String>(1)?,
            Stage::Measure => fixed(size_of::<Option<usize>>()),
            Stage::Allocate(length) => RetirementDemand { capacity_bytes: length, ..fixed(size_of::<Option<String>>()) },
            Stage::Copy => fixed(size_of::<String>() + 4),
            Stage::Move => fixed(size_of::<Self>() + size_of::<XmlAttrAdded>()),
            Stage::Done => return Err(fault()),
        })
    }

    fn input<'a>(&self, attrs: &'a [XmlAttr], reference: &'a Option<([u8; 10], usize)>) -> Result<&'a str, ValueError> {
        if self.index < self.count - usize::from(reference.is_some()) {
            let attr = attrs.get(self.index).ok_or_else(fault)?;
            if attr.name.is_empty() || attr.name == "r" { return Err(fault()); }
            return Ok(attr.name.as_str());
        }
        if let Some((bytes, length)) = reference {
            if self.index == self.count + 1 { return std::str::from_utf8(&bytes[..*length]).map_err(|_| fault()); }
        }
        Ok("r")
    }

    /// 🛠 Performs one funded step against the same worksheet source.
    pub fn advance(&mut self, root: RetainedCloneRef<'_, XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if root.reference_identity() != self.source { return Err(fault()); }
        let mut demand = self.quote()?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(pending()); }
        let reference = self.reference;
        let attrs = source_attrs(root.get(), self.path).map_err(|error| error.with_retained_progress(mark(demand, 0)))?;
        if attrs.len() + usize::from(reference.is_some()) != self.count + usize::from(reference.is_none()) { return Err(fault().with_retained_progress(mark(demand, 0))); }
        let mut actual = 0;
        match self.next() {
            Stage::Order => actual = allocate(effect, demand, || {
                let success = self.attributes.order.try_reserve_exact(self.count).is_ok();
                (success, self.attributes.order.capacity() * size_of::<String>())
            })?,
            Stage::Rows if reference.is_some() => actual = allocate(effect, demand, || {
                let success = self.attributes.added.try_reserve_exact(1).is_ok();
                (success, self.attributes.added.capacity() * size_of::<XmlAttrAdded>())
            })?,
            Stage::Rows => actual = allocate(effect, demand, || {
                let success = self.attributes.removed.try_reserve_exact(1).is_ok();
                (success, self.attributes.removed.capacity() * size_of::<String>())
            })?,
            Stage::Measure => self.length = Some(self.input(attrs, &reference).map_err(|error| error.with_retained_progress(mark(demand, 0)))?.len()),
            Stage::Allocate(length) => {
                let mut text = String::new();
                let result = allocate(effect, demand, || {
                    let success = text.try_reserve_exact(length).is_ok();
                    (success, text.capacity())
                });
                self.text = Some(text);
                actual = result?;
            }
            Stage::Copy => {
                let input = self.input(attrs, &reference).map_err(|error| error.with_retained_progress(mark(demand, 0)))?;
                let text = self.text.as_mut().expect("staged successor text backing");
                let ch = input.get(text.len()..).and_then(|remaining| remaining.chars().next()).ok_or_else(|| fault().with_retained_progress(mark(demand, 0)))?;
                if text.capacity() - text.len() < ch.len_utf8() { return Err(fault().with_retained_progress(mark(demand, 0))); }
                text.push(ch);
                demand.copy_bytes = size_of::<String>() + ch.len_utf8();
            }
            Stage::Move => {
                let text = self.text.take().expect("staged successor text");
                if self.index < self.count { self.attributes.order.push(text); }
                else if reference.is_none() { self.attributes.removed.push(text); }
                else if self.index == self.count { self.name = Some(text); }
                else { self.attributes.added.push(XmlAttrAdded { name: self.name.take().expect("successor reference name"), value: text }); }
                self.length = None;
                self.index += 1;
            }
            Stage::Done => unreachable!(),
        }
        let receipt = mark(demand, actual);
        Ok(if self.ready() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// 📤 Transfers the staged attributes into the caller’s already paid sparse frame.
    pub fn take_attributes(&mut self) -> Option<XmlAttributesDiff> {
        (self.ready() && (!self.attributes.added.is_empty() || !self.attributes.removed.is_empty())).then(|| take(&mut self.attributes))
    }

    /// 📉 Quotes returning one untransferred allocation.
    pub fn close_quote(&self) -> Option<RetirementDemand> {
        let (copy, bytes) = if let Some(text) = self.text.as_ref().or(self.name.as_ref()) {
            (size_of::<Option<String>>(), text.capacity())
        } else if let Some(value) = self.attributes.added.last() {
            (size_of::<XmlAttrAdded>() + size_of::<Vec<XmlAttrAdded>>(), value.name.capacity() + value.value.capacity())
        } else if let Some(text) = self.attributes.removed.last().or(self.attributes.order.last()) {
            (size_of::<String>() + size_of::<Vec<String>>(), text.capacity())
        } else if self.attributes.added.capacity() != 0 {
            (size_of::<Vec<XmlAttrAdded>>(), self.attributes.added.capacity() * size_of::<XmlAttrAdded>())
        } else if self.attributes.removed.capacity() != 0 {
            (size_of::<Vec<String>>(), self.attributes.removed.capacity() * size_of::<String>())
        } else if self.attributes.order.capacity() != 0 {
            (size_of::<Vec<String>>(), self.attributes.order.capacity() * size_of::<String>())
        } else { return None; };
        Some(RetirementDemand { release_bytes: bytes, ..fixed(copy) })
    }

    /// ♻ Returns one privately held allocation without reborrowing the worksheet.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(demand) = self.close_quote() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(pending()); }
        if self.text.is_some() { drop(self.text.take()); }
        else if self.name.is_some() { drop(self.name.take()); }
        else if !self.attributes.added.is_empty() { drop(self.attributes.added.pop()); }
        else if !self.attributes.removed.is_empty() { drop(self.attributes.removed.pop()); }
        else if !self.attributes.order.is_empty() { drop(self.attributes.order.pop()); }
        else if self.attributes.added.capacity() != 0 { drop(take(&mut self.attributes.added)); }
        else if self.attributes.removed.capacity() != 0 { drop(take(&mut self.attributes.removed)); }
        else { drop(take(&mut self.attributes.order)); }
        Ok(RetainedCloneStep::Progress(mark(demand, 0)))
    }
}

impl Drop for SuccessorPatchDraft {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.close_quote().is_none(), "successor anchor requires paid retirement or transfer");
    }
}

fn source_attrs(root: &XmlNode, path: [usize; 3]) -> Result<&[XmlAttr], ValueError> {
    let mut node = root;
    for index in path {
        let XmlNode::Element { children, .. } = node else { return Err(fault()); };
        node = children.get(index).ok_or_else(fault)?;
    }
    let XmlNode::Element { attrs, .. } = node else { return Err(fault()); };
    Ok(attrs)
}

fn allocate(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, reserve: impl FnOnce() -> (bool, usize)) -> Result<usize, ValueError> {
    if effect.actual().is_some() { return Err(fault().with_retained_progress(mark(demand, 0))); }
    *effect.actual() = Some(0);
    let (success, actual) = reserve();
    *effect.actual() = Some(actual);
    if !success || actual < demand.capacity_bytes || actual > effect.grant().maximum_capacity_bytes {
        return Err(fault().with_retained_progress(mark(demand, actual)));
    }
    Ok(actual)
}
fn allocation<T>(count: usize) -> Result<RetirementDemand, ValueError> {
    Ok(RetirementDemand { capacity_bytes: count.checked_mul(size_of::<T>()).ok_or_else(fault)?, ..fixed(size_of::<Vec<T>>()) })
}
fn mark(demand: RetirementDemand, actual: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, released_bytes: demand.release_bytes }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn fault() -> ValueError { ValueError::invariant("successor anchor changed its original cell or staged attributes") }
