//! 📣️ Funded publication of result notices: each string and dictionary entry is receipted like the geometry output it joins.
//!
//! Wire shape: the neural engine's reserved [`neural_engine::NOTICES_KEY`] entry.

use std::fmt::{self, Write};
use std::mem::take;

use neural_engine::{Atom, BudgetedOwnedEntry, Dictionary, Value, NOTICES_KEY};
use semio_framework_3d_brep_engine::{BlendAdjustment, BooleanAdjustment, EvaluationAdjustment, OffsetAdjustment, PrimitiveAdjustment, INSIDE_OUT};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant as Grant, RetainedCloneProgress as Progress, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_stdio_step_geometry::geometry::StepAdjustment;

use super::{item, list_key, GeometryOutputData};

/// 🔧️ One adjustment of a retained job, held without heap storage until its sentences are written.
#[derive(Clone, Copy)]
pub(super) enum Adjustment {
    Fixed { code: &'static str, english: &'static str, german: &'static str },
    Evaluation(EvaluationAdjustment),
    Primitive(PrimitiveAdjustment),
    LengthUnit(f64),
    SolidsCombined(usize),
    DistanceBounded(f64, f64),
}

/// 🧾️ The adjustments of one result, in reporting order.
pub(super) type Adjustments = [Option<Adjustment>; 2];

impl Adjustment {
    pub(super) fn plane_beside() -> Self {
        let (english, german) = BooleanAdjustment::PlaneBesideSolid.text();
        Self::Fixed { code: BooleanAdjustment::PlaneBesideSolid.code(), english, german }
    }

    pub(super) fn blend_zero() -> Self {
        let (english, german) = BlendAdjustment::ZERO_AMOUNT_TEXT;
        Self::Fixed { code: BlendAdjustment::ZeroAmount.code(), english, german }
    }

    pub(super) fn offset_zero() -> Self {
        let (english, german) = OffsetAdjustment::AMOUNT_ZERO_TEXT;
        Self::Fixed { code: OffsetAdjustment::AmountZero.code(), english, german }
    }

    pub(super) fn inside_out() -> Self {
        Self::Fixed { code: INSIDE_OUT.code, english: INSIDE_OUT.en, german: INSIDE_OUT.de }
    }

    fn code(self) -> &'static str {
        match self {
            Self::Fixed { code, .. } => code,
            Self::Evaluation(adjustment) => adjustment.code(),
            Self::Primitive(adjustment) => adjustment.code(),
            Self::LengthUnit(_) => StepAdjustment::LENGTH_UNIT_CONVERTED,
            Self::SolidsCombined(_) => StepAdjustment::SOLIDS_COMBINED,
            Self::DistanceBounded(..) => "brep.measure.distance-bounded",
        }
    }

    fn parameter_name(self, index: usize) -> Option<&'static str> {
        match self {
            Self::Fixed { .. } => None,
            Self::Evaluation(adjustment) => adjustment.parameters().into_iter().flatten().nth(index).map(|(name, _)| name),
            Self::Primitive(adjustment) => adjustment.parameter_name().filter(|_| index == 0),
            Self::LengthUnit(_) => ["unit", "millimetres"].get(index).copied(),
            Self::SolidsCombined(_) => (index == 0).then_some("count"),
            Self::DistanceBounded(..) => ["lower", "upper"].get(index).copied(),
        }
    }

    fn parameter_count(self) -> usize {
        (0..).take_while(|&index| self.parameter_name(index).is_some()).count()
    }

    fn write_parameter(self, index: usize, unit: &str, out: &mut dyn Write) -> fmt::Result {
        match self {
            Self::Fixed { .. } => Ok(()),
            Self::Evaluation(adjustment) => adjustment.parameters().into_iter().flatten().nth(index).map_or(Ok(()), |(_, value)| write!(out, "{value}")),
            Self::Primitive(adjustment) => adjustment.write_parameter(out),
            Self::LengthUnit(millimetres) => if index == 0 { out.write_str(unit) } else { write!(out, "{millimetres}") },
            Self::SolidsCombined(count) => write!(out, "{count}"),
            Self::DistanceBounded(lower, upper) => write!(out, "{}", if index == 0 { lower } else { upper }),
        }
    }

    fn write_text(self, german: bool, unit: &str, out: &mut dyn Write) -> fmt::Result {
        match self {
            Self::Fixed { english, german: deutsch, .. } => out.write_str(if german { deutsch } else { english }),
            Self::Evaluation(adjustment) => out.write_str(if german { adjustment.message_de() } else { adjustment.message() }),
            Self::Primitive(adjustment) => adjustment.write_text(german, out),
            Self::LengthUnit(millimetres) => StepAdjustment::write_converted(unit, millimetres, german, out),
            Self::SolidsCombined(count) => StepAdjustment::write_combined(count, german, out),
            Self::DistanceBounded(lower, upper) => if german {
                write!(out, "Der Abstand ist nur eingegrenzt: er liegt zwischen {lower} und {upper}; gezeigt wird die obere Schranke.")
            } else {
                write!(out, "The distance is only bounded: it lies between {lower} and {upper}; the upper bound is shown.")
            },
        }
    }
}

/// 📍️ The next dictionary entry to publish: `op` within the notice `notice`, then the two closing entries.
#[derive(Clone, Copy, Default)]
pub(super) struct Cursor {
    notice: usize,
    op: usize,
}

#[derive(Clone, Copy)]
enum Slot { Leaf, Body, List, Output }

#[derive(Clone, Copy)]
enum Text { Parameter(usize), English, German, Code, Schema }

#[derive(Clone, Copy)]
enum Payload { Text(Text), Dictionary(Slot) }

#[derive(Clone, Copy)]
enum Key { Name(&'static str), Index(usize) }

fn nth(adjustments: &Adjustments, index: usize) -> Option<Adjustment> {
    adjustments.iter().flatten().nth(index).copied()
}

fn entry(adjustments: &Adjustments, cursor: Cursor) -> (Slot, Key, Payload) {
    let Some(adjustment) = nth(adjustments, cursor.notice) else {
        return if cursor.op == 0 { (Slot::List, Key::Name("$schema"), Payload::Text(Text::Schema)) } else { (Slot::Output, Key::Name(NOTICES_KEY), Payload::Dictionary(Slot::List)) };
    };
    let count = adjustment.parameter_count();
    if let Some(name) = adjustment.parameter_name(cursor.op) {
        return (Slot::Leaf, Key::Name(name), Payload::Text(Text::Parameter(cursor.op)));
    }
    match cursor.op - count {
        0 => (Slot::Body, Key::Name("params"), Payload::Dictionary(Slot::Leaf)),
        1 => (Slot::Leaf, Key::Name("en"), Payload::Text(Text::English)),
        2 => (Slot::Leaf, Key::Name("de"), Payload::Text(Text::German)),
        3 => (Slot::Body, Key::Name("text"), Payload::Dictionary(Slot::Leaf)),
        4 => (Slot::Body, Key::Name("code"), Payload::Text(Text::Code)),
        _ => (Slot::List, Key::Index(cursor.notice), Payload::Dictionary(Slot::Body)),
    }
}

fn advance(adjustments: &Adjustments, cursor: &mut Cursor) -> bool {
    cursor.op += 1;
    match nth(adjustments, cursor.notice) {
        Some(adjustment) if cursor.op == adjustment.parameter_count() + 6 => *cursor = Cursor { notice: cursor.notice + 1, op: 0 },
        Some(_) => {}
        None => return cursor.op == 2,
    }
    false
}

fn write_key(key: Key, out: &mut dyn Write) -> fmt::Result {
    match key {
        Key::Name(name) => out.write_str(name),
        Key::Index(index) => out.write_str(list_key(index, &mut [0; 20])),
    }
}

fn write_value(adjustments: &Adjustments, cursor: Cursor, text: Text, unit: &str, out: &mut dyn Write) -> fmt::Result {
    let adjustment = nth(adjustments, cursor.notice);
    match (text, adjustment) {
        (Text::Schema, _) => out.write_str("notices"),
        (Text::Parameter(index), Some(adjustment)) => adjustment.write_parameter(index, unit, out),
        (Text::English, Some(adjustment)) => adjustment.write_text(false, unit, out),
        (Text::German, Some(adjustment)) => adjustment.write_text(true, unit, out),
        (Text::Code, Some(adjustment)) => out.write_str(adjustment.code()),
        (_, None) => Ok(()),
    }
}

/// 🪟️ Counts a formatted string and copies the part that continues `target` up to `limit` bytes.
struct Window<'a> {
    target: Option<&'a mut String>,
    limit: usize,
    position: usize,
}

impl Write for Window<'_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for character in text.chars() {
            if let Some(target) = self.target.as_deref_mut() {
                if self.position == target.len() && target.len() + character.len_utf8() <= self.limit { target.push(character); }
            }
            self.position += character.len_utf8();
        }
        Ok(())
    }
}

fn length(write: &dyn Fn(&mut dyn Write) -> fmt::Result) -> usize {
    let mut window = Window { target: None, limit: 0, position: 0 };
    let _ = write(&mut window);
    window.position
}

fn string_demand(target: &str, capacity: usize, length: usize) -> RetirementDemand {
    let (copy_bytes, capacity_bytes) = if capacity == 0 { (0, length) } else { ((length - target.len()).min(char::MAX.len_utf8()), 0) };
    RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() }
}

fn write_string(target: &mut String, length: usize, write: &dyn Fn(&mut dyn Write) -> fmt::Result, effect: &mut RetainedAllocationEffect<'_>) -> Result<Progress, ValueError> {
    let grant: Grant = effect.grant();
    if target.capacity() == 0 {
        if grant.maximum_capacity_bytes < length || !effect.performed(1)? { return Ok(Progress::default()); }
        target.try_reserve_exact(length).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "notice text allocation failed"))?;
        return Ok(Progress { retained_capacity_bytes: target.capacity(), ..item() });
    }
    if grant.maximum_copy_bytes < string_demand(target, target.capacity(), length).copy_bytes || !effect.performed(1)? { return Ok(Progress::default()); }
    let start = target.len();
    let limit = start.saturating_add(grant.maximum_copy_bytes).min(length);
    let _ = write(&mut Window { target: Some(&mut *target), limit, position: 0 });
    Ok(Progress { copied_bytes: target.len() - start, ..item() })
}

/// 📏️ Quotes the next publication turn.
pub(super) fn demand(adjustments: &Adjustments, cursor: &Cursor, data: &GeometryOutputData, closing: bool, copy: usize) -> Result<RetirementDemand, ValueError> {
    if let Some(entry) = &data.entry {
        return if closing { entry.next_close_demands(copy) } else { entry.next_demands(copy) };
    }
    let (_, key, payload) = entry(adjustments, *cursor);
    let write = |out: &mut dyn Write| write_key(key, out);
    let size = length(&write);
    if data.notice_key.len() < size { return Ok(string_demand(&data.notice_key, data.notice_key.capacity(), size)); }
    if let Payload::Text(text) = payload {
        let write = |out: &mut dyn Write| write_value(adjustments, *cursor, text, &data.notice_unit, out);
        let size = length(&write);
        if data.notice_value.len() < size { return Ok(string_demand(&data.notice_value, data.notice_value.capacity(), size)); }
    }
    Ok(RetirementDemand { depth: 1, ..Default::default() })
}

/// ⏱️ Publishes one bounded part of the notices into the finished output; `true` once they are in it.
pub(super) fn step(adjustments: &Adjustments, cursor: &mut Cursor, data: &mut GeometryOutputData, closing: &mut bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, Progress), ValueError> {
    let grant = effect.grant();
    if let Some(builder) = data.entry.as_mut() {
        if *closing {
            return match builder.close_step(grant.maximum_copy_bytes, effect) {
                RetainedWorkPoll::Pending { .. } => Ok((false, builder.step_progress())),
                RetainedWorkPoll::Complete(outcome) => {
                    let step = outcome.result.map_err(|error| error.into_value_error())?;
                    let mut done = false;
                    if builder.terminal_is_empty() {
                        data.entry = None;
                        *closing = false;
                        done = advance(adjustments, cursor);
                    }
                    Ok((done, step.progress()))
                }
            };
        }
        let poll = builder.step(grant.maximum_copy_bytes, effect);
        let receipt = builder.step_progress();
        if let RetainedWorkPoll::Complete(outcome) = poll {
            if let Some(dictionary) = outcome.result.map_err(|error| error.into_value_error())? {
                match entry(adjustments, *cursor).0 {
                    Slot::Leaf => data.notice_leaf = Some(dictionary),
                    Slot::Body => data.notice_body = Some(dictionary),
                    Slot::List => data.notice_list = Some(dictionary),
                    Slot::Output => data.output = Some(dictionary),
                }
                *closing = true;
            }
        }
        return Ok((false, receipt));
    }
    let (into, key, payload) = entry(adjustments, *cursor);
    let write = |out: &mut dyn Write| write_key(key, out);
    let size = length(&write);
    if data.notice_key.len() < size {
        return write_string(&mut data.notice_key, size, &write, effect).map(|progress| (false, progress));
    }
    if let Payload::Text(text) = payload {
        let unit = &data.notice_unit;
        let write = |out: &mut dyn Write| write_value(adjustments, *cursor, text, unit, out);
        let size = length(&write);
        if data.notice_value.len() < size {
            return write_string(&mut data.notice_value, size, &write, effect).map(|progress| (false, progress));
        }
    }
    if !retained_clone_grant_admits(grant, RetirementDemand { depth: 1, ..Default::default() }) || !effect.performed(1)? { return Ok((false, Progress::default())); }
    let value = match payload {
        Payload::Text(_) => Value::Atom(Atom::String(take(&mut data.notice_value))),
        Payload::Dictionary(Slot::Leaf) => Value::Dictionary(data.notice_leaf.take().unwrap_or_default()),
        Payload::Dictionary(Slot::Body) => Value::Dictionary(data.notice_body.take().unwrap_or_default()),
        Payload::Dictionary(_) => Value::Dictionary(data.notice_list.take().unwrap_or_default()),
    };
    let base: Dictionary = match into {
        Slot::Leaf => data.notice_leaf.take(),
        Slot::Body => data.notice_body.take(),
        Slot::List => data.notice_list.take(),
        Slot::Output => data.output.take(),
    }.unwrap_or_default();
    data.entry = Some(BudgetedOwnedEntry::new(base, take(&mut data.notice_key), value));
    Ok((false, item()))
}
