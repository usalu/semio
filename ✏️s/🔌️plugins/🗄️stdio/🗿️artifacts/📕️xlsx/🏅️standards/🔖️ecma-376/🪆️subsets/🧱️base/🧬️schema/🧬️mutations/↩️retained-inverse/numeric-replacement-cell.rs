//! 🛠 Paid reconstruction of a direct-value cell from its original XML and typed SetCell.

use super::{NumericReplacementLayout, DirectCellContent, drive::{fixed, progress, reserve, stage_text, text_demand}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_retained_insert::ScalarNumericText;
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use std::mem::{size_of, take};

#[derive(Clone, Copy)]
enum Step<'a> {
    Text(usize, &'a str), ValueName, Number, Format, TakeNumber, Compare(Option<&'a XmlNode>),
    Attributes, PushAttribute, CellChildren, ValueChildren, Frame,
}

#[derive(Clone, Copy)]
enum Comparison { Shape, Name(usize), Number(usize), Different, Equal }

#[derive(Clone, Copy)]
enum Close {
    Begin, Formatter, Text(usize), Attribute, Attributes, CellChildren, ValueChildren,
}

const CELL_NAME: usize = 0;
const VALUE_NAME: usize = 1;
const ATTR_NAME: usize = 2;
const ATTR_VALUE: usize = 3;
const NUMBER: usize = 4;
const FRAME_WORK: u64 = 8;
const COMPARE_BYTES: usize = 64;
const COMPARE_WORK: u64 = 68;

/// 🧱 Owns every staged string and vector until the rebuilt cell moves to the caller.
pub struct NumericReplacementCell {
    layout: NumericReplacementLayout,
    issuer: OriginalSourceTurnIssuerIdentity,
    text: [Option<String>; 5],
    formatter: Option<ScalarNumericText>,
    attributes: Vec<XmlAttr>,
    cell_children: Vec<XmlNode>,
    value_children: Vec<XmlNode>,
    value_name_ready: bool,
    comparison: Comparison,
    published: bool,
    closing: bool,
    failed: bool,
}

impl NumericReplacementCell {
    /// 📏 Quotes fixed initialization from the authenticated layout and source pair.
    pub fn receive_quote() -> (RetirementDemand, u64) {
        (fixed(size_of::<Option<Self>>() + size_of::<Option<NumericReplacementLayout>>()), 1)
    }

    /// 📥 Starts reconstruction from the existing paid layout without copying workbook data.
    pub fn receive(
        layout: &mut Option<NumericReplacementLayout>, original: RetainedCloneRef<'_, XmlNode>,
        value: RetainedCloneRef<'_, XlsxCellValue>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || !layout.as_ref().is_some_and(|layout| layout.matches(original, value)) { return Err(fault()); }
        let (demand, work) = Self::receive_quote();
        if !granted(effect, demand, work)? { return Ok(pending()); }
        let issuer = effect.work_source_turn().ok_or_else(fault)?.issuer();
        charge(effect, work)?;
        *output = Some(Self {
            issuer, layout: layout.take().ok_or_else(fault)?, text: std::array::from_fn(|_| None),
            formatter: None, attributes: Vec::new(), cell_children: Vec::new(), value_children: Vec::new(),
            value_name_ready: false, comparison: Comparison::Shape, published: false, closing: false, failed: false,
        });
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 📐 Quotes only the next source-bound copy, allocation or transfer.
    pub fn next_quote(&self, original: RetainedCloneRef<'_, XmlNode>, value: RetainedCloneRef<'_, XlsxCellValue>) -> Result<(RetirementDemand, u64), ValueError> {
        Self::with_failure_quote(self.quote(self.next(original, value)?, value)?)
    }

    /// ⏭ Performs one paid staging operation or transfers the finished cell into the original output.
    pub fn advance(
        &mut self, original: RetainedCloneRef<'_, XmlNode>, value: RetainedCloneRef<'_, XlsxCellValue>,
        output: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        let step = self.next(original, value)?;
        let quote = self.quote(step, value)?;
        let (demand, work) = Self::with_failure_quote(quote)?;
        if !granted(effect, demand, work)? { return Ok(pending()); }
        match self.perform(step, quote, value, output, effect) {
            Ok(step) => Ok(step),
            Err(error) => {
                let prior = error.retained_progress();
                charge(effect, 1).map_err(|failure| failure.with_retained_progress(prior))?;
                self.failed = true;
                Err(error.with_retained_progress(prior.saturating_add(progress(fixed(size_of::<bool>()), 0))))
            }
        }
    }

    /// 📐 Quotes an exact source-free retirement action.
    pub fn close_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        let Some(step) = self.next_close() else { return Ok((Default::default(), 0)); };
        Ok((match step {
            Close::Begin => fixed(size_of::<bool>()),
            Close::Formatter => self.formatter.as_ref().ok_or_else(fault)?.close_demand(),
            Close::Text(index) => release(size_of::<Option<String>>(), self.text[index].as_ref().ok_or_else(fault)?.capacity()),
            Close::Attribute => {
                let attr = self.attributes.last().ok_or_else(fault)?;
                release(size_of::<XmlAttr>() + size_of::<Vec<XmlAttr>>(), attr.name.capacity().checked_add(attr.value.capacity()).ok_or_else(fault)?)
            }
            Close::Attributes => vector_demand::<XmlAttr>(self.attributes.capacity(), false)?,
            Close::CellChildren => vector_demand::<XmlNode>(self.cell_children.capacity(), false)?,
            Close::ValueChildren => vector_demand::<XmlNode>(self.value_children.capacity(), false)?,
        }, 1))
    }

    /// ♻ Returns staged owned data without reborrowing the worksheet or typed value.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(step) = self.next_close() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        let (demand, work) = self.close_quote()?;
        if !granted(effect, demand, work)? { return Ok(pending()); }
        if matches!(step, Close::Formatter) {
            let mark = self.formatter.as_mut().ok_or_else(fault)?.close(effect)?.progress();
            return Ok(RetainedCloneStep::Progress(mark));
        }
        charge(effect, work)?;
        match step {
            Close::Begin => self.closing = true,
            Close::Text(index) => drop(self.text[index].take()),
            Close::Attribute => drop(self.attributes.pop()),
            Close::Attributes => drop(take(&mut self.attributes)),
            Close::CellChildren => drop(take(&mut self.cell_children)),
            Close::ValueChildren => drop(take(&mut self.value_children)),
            Close::Formatter => unreachable!(),
        }
        let mark = progress(demand, 0);
        Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(mark) } else { RetainedCloneStep::Progress(mark) })
    }

    /// 🟰 Reports exact XML equality after canonical direct-cell reconstruction.
    pub fn unchanged(&self) -> bool { matches!(self.comparison, Comparison::Equal) }

    /// ✅ Reports complete transfer or retirement of every owned allocation.
    pub fn terminal_is_empty(&self) -> bool { self.next_close().is_none() }

    fn next<'a>(&self, original: RetainedCloneRef<'a, XmlNode>, value: RetainedCloneRef<'_, XlsxCellValue>) -> Result<Step<'a>, ValueError> {
        if self.published || self.closing || self.failed || self.unchanged() || !self.layout.matches(original, value) { return Err(fault()); }
        let XmlNode::Element { name, attrs, children } = original.get() else { return Err(fault()); };
        if !complete(&self.text[CELL_NAME], name) { return Ok(Step::Text(CELL_NAME, name)); }
        let content = self.layout.content();
        if !matches!(content, DirectCellContent::Empty) {
            if !self.value_name_ready {
                return Ok(if complete(&self.text[VALUE_NAME], name) { Step::ValueName } else { Step::Text(VALUE_NAME, name) });
            }
            match content {
                DirectCellContent::Boolean(spelling) if !complete(&self.text[NUMBER], spelling) => {
                    return Ok(Step::Text(NUMBER, spelling));
                }
                DirectCellContent::Number if self.text[NUMBER].is_none() => {
                    return Ok(match self.formatter.as_ref() {
                        None => Step::Format,
                        Some(formatter) if formatter.next_demand(value)?.is_some() => Step::Number,
                        Some(_) => Step::TakeNumber,
                    });
                }
                _ => {}
            }
        }
        if !matches!(self.comparison, Comparison::Different) {
            let old = match children.as_slice() { [] => None, [old] => Some(old), _ => return Err(fault()) };
            return Ok(Step::Compare(old));
        }
        if self.attributes.capacity() < self.layout.attribute_count() { return Ok(Step::Attributes); }
        let index = self.attributes.len();
        if index < self.layout.attribute_count() {
            let (name, value) = if self.layout.writes_type_at(index) { ("t", "b") }
                else {
                    let old = self.layout.original_attribute(index).ok_or_else(fault)?;
                    let attr = attrs.get(old).ok_or_else(fault)?;
                    (attr.name.as_str(), attr.value.as_str())
                };
            return Ok(if !complete(&self.text[ATTR_NAME], name) { Step::Text(ATTR_NAME, name) }
                else if !complete(&self.text[ATTR_VALUE], value) { Step::Text(ATTR_VALUE, value) }
                else { Step::PushAttribute });
        }
        if !matches!(content, DirectCellContent::Empty) {
            if self.cell_children.capacity() == 0 { return Ok(Step::CellChildren); }
            if self.value_children.capacity() == 0 { return Ok(Step::ValueChildren); }
        }
        Ok(Step::Frame)
    }

    fn quote(&self, step: Step<'_>, value: RetainedCloneRef<'_, XlsxCellValue>) -> Result<(RetirementDemand, u64), ValueError> {
        Ok(match step {
            Step::Text(index, original) if !original.is_empty() => (text_demand(original, &self.text[index])?, 1),
            Step::Text(_, _) => (fixed(size_of::<Option<String>>()), 1),
            Step::ValueName => (fixed(size_of::<String>() + size_of::<bool>() + 1), 1),
            Step::Format => (ScalarNumericText::receive_demand(), ScalarNumericText::receive_work()),
            Step::Number => (self.formatter.as_ref().ok_or_else(fault)?.next_demand(value)?.ok_or_else(fault)?, 1),
            Step::TakeNumber => (ScalarNumericText::take_demand(), 1),
            Step::Compare(_) => (fixed(size_of::<Comparison>()), COMPARE_WORK),
            Step::Attributes => (vector_demand::<XmlAttr>(self.layout.attribute_count(), true)?, 1),
            Step::PushAttribute => (fixed(2 * size_of::<Option<String>>() + size_of::<XmlAttr>() + size_of::<Vec<XmlAttr>>()), 1),
            Step::CellChildren | Step::ValueChildren => (vector_demand::<XmlNode>(1, true)?, 1),
            Step::Frame => (fixed(3 * size_of::<Option<String>>() + 3 * size_of::<XmlNode>() + 3 * size_of::<Vec<XmlNode>>() + size_of::<bool>()), FRAME_WORK),
        })
    }

    fn with_failure_quote((demand, work): (RetirementDemand, u64)) -> Result<(RetirementDemand, u64), ValueError> {
        let copy_bytes = demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(fault)?;
        Ok((RetirementDemand { copy_bytes, ..demand }, work.checked_add(1).ok_or_else(fault)?))
    }

    fn perform(
        &mut self, step: Step<'_>, (demand, work): (RetirementDemand, u64), value: RetainedCloneRef<'_, XlsxCellValue>,
        output: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let mark = match step {
            Step::Text(index, original) if !original.is_empty() => return stage_text(original, &mut self.text[index], effect).map(|step| RetainedCloneStep::Progress(step.progress())),
            Step::Text(index, _) => {
                charge(effect, work)?;
                self.text[index] = Some(String::new());
                progress(demand, 0)
            }
            Step::ValueName => {
                charge(effect, work)?;
                let name = self.text[VALUE_NAME].as_mut().ok_or_else(fault)?;
                name.truncate(self.layout.qualified_prefix_bytes());
                name.push('v');
                self.value_name_ready = true;
                progress(demand, 0)
            }
            Step::Format => ScalarNumericText::receive(value, &mut self.formatter, effect)?.progress(),
            Step::Number => self.formatter.as_mut().ok_or_else(fault)?.advance(value, effect)?.progress(),
            Step::TakeNumber => self.formatter.as_mut().ok_or_else(fault)?.take(value, &mut self.text[NUMBER], effect)?.progress(),
            Step::Compare(old) => {
                charge(effect, work)?;
                self.comparison = self.compare(old)?;
                if self.unchanged() { return Ok(RetainedCloneStep::Complete(progress(demand, 0))); }
                progress(demand, 0)
            }
            Step::Attributes => allocate(&mut self.attributes, self.layout.attribute_count(), demand.copy_bytes, effect)?.progress(),
            Step::CellChildren => allocate(&mut self.cell_children, 1, demand.copy_bytes, effect)?.progress(),
            Step::ValueChildren => allocate(&mut self.value_children, 1, demand.copy_bytes, effect)?.progress(),
            Step::PushAttribute => {
                charge(effect, work)?;
                let name = self.text[ATTR_NAME].take().expect("selected attribute name");
                let value = self.text[ATTR_VALUE].take().expect("selected attribute value");
                self.attributes.push(XmlAttr { name, value });
                progress(demand, 0)
            }
            Step::Frame => {
                charge(effect, work)?;
                let name = self.text[CELL_NAME].take().expect("selected cell name");
                if !matches!(self.layout.content(), DirectCellContent::Empty) {
                    let value_name = self.text[VALUE_NAME].take().expect("selected value name");
                    let text = self.text[NUMBER].take().expect("selected direct value spelling");
                    self.value_children.push(XmlNode::Text { text });
                    self.cell_children.push(XmlNode::Element { name: value_name, attrs: Vec::new(), children: take(&mut self.value_children) });
                }
                *output = Some(XmlNode::Element { name, attrs: take(&mut self.attributes), children: take(&mut self.cell_children) });
                self.published = true;
                return Ok(RetainedCloneStep::Complete(progress(demand, 0)));
            }
        };
        Ok(RetainedCloneStep::Progress(mark))
    }

    fn compare(&self, old: Option<&XmlNode>) -> Result<Comparison, ValueError> {
        if matches!(self.layout.content(), DirectCellContent::Empty) {
            return Ok(if self.layout.type_changes() || old.is_some() { Comparison::Different } else { Comparison::Equal });
        }
        let Some(old) = old else { return Ok(Comparison::Different); };
        let XmlNode::Element { name, attrs, children } = old else { return Err(fault()); };
        let [XmlNode::Text { text }] = children.as_slice() else { return Ok(Comparison::Different); };
        let expected_name = self.text[VALUE_NAME].as_ref().ok_or_else(fault)?;
        let expected_number = self.text[NUMBER].as_ref().ok_or_else(fault)?;
        Ok(match self.comparison {
            Comparison::Shape if self.layout.type_changes() || !attrs.is_empty()
                || name.len() != expected_name.len() || text.len() != expected_number.len() => Comparison::Different,
            Comparison::Shape => Comparison::Name(0),
            Comparison::Name(offset) => match compare_bytes(name, expected_name, offset) {
                Some(next) if next == name.len() => Comparison::Number(0),
                Some(next) => Comparison::Name(next),
                None => Comparison::Different,
            },
            Comparison::Number(offset) => match compare_bytes(text, expected_number, offset) {
                Some(next) if next == text.len() => Comparison::Equal,
                Some(next) => Comparison::Number(next),
                None => Comparison::Different,
            },
            _ => return Err(fault()),
        })
    }

    fn next_close(&self) -> Option<Close> {
        if self.published { return None; }
        if !self.closing { return Some(Close::Begin); }
        if self.formatter.as_ref().is_some_and(|formatter| !formatter.is_terminal()) { return Some(Close::Formatter); }
        if let Some(index) = self.text.iter().position(Option::is_some) { return Some(Close::Text(index)); }
        if !self.attributes.is_empty() { return Some(Close::Attribute); }
        if self.attributes.capacity() > 0 { return Some(Close::Attributes); }
        if self.cell_children.capacity() > 0 { return Some(Close::CellChildren); }
        if self.value_children.capacity() > 0 { return Some(Close::ValueChildren); }
        None
    }
}

impl Drop for NumericReplacementCell {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "direct-cell replacement requires paid retirement or transfer");
    }
}

fn compare_bytes(left: &str, right: &str, start: usize) -> Option<usize> {
    let end = start.saturating_add(COMPARE_BYTES).min(left.len());
    (left.as_bytes().get(start..end)? == right.as_bytes().get(start..end)?).then_some(end)
}

fn allocate<T>(items: &mut Vec<T>, count: usize, header: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    let bytes = count.checked_mul(size_of::<T>()).ok_or_else(fault)?;
    reserve(bytes, header, effect, |_| {
        let success = items.try_reserve_exact(count).is_ok();
        (success, items.capacity() * size_of::<T>())
    }).map(RetainedCloneStep::Progress)
}

fn vector_demand<T>(count: usize, admit: bool) -> Result<RetirementDemand, ValueError> {
    let bytes = count.checked_mul(size_of::<T>()).ok_or_else(fault)?;
    let header = size_of::<Vec<T>>();
    Ok(if admit { RetirementDemand { capacity_bytes: bytes, ..fixed(header) } } else { release(header, bytes) })
}

fn complete(output: &Option<String>, input: &str) -> bool { output.as_ref().is_some_and(|output| output.len() == input.len()) }
fn release(copy: usize, bytes: usize) -> RetirementDemand { RetirementDemand { release_bytes: bytes, ..fixed(copy) } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn granted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}
fn charge(effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<(), ValueError> {
    if effect.performed(work)? { Ok(()) } else { Err(fault()) }
}
fn fault() -> ValueError { ValueError::invariant("direct-cell replacement changed its original source, work or custody") }
