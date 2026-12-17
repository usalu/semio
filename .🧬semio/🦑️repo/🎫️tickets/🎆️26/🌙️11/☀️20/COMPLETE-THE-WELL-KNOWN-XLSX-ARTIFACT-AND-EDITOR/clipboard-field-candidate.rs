//! 🔎️ Candidate bounded classification of one source-owned UTF-8 field.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;
use super::clipboard_decimal_candidate::DecimalF64;

/// 🧭️ The exact field result references its original tape or carries its scalar.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub enum FieldKind { Empty, Text { start: usize, end: usize }, Formula { start: usize, end: usize }, Boolean(bool), Number(f64) }

/// 📋️ Tracks one field without copying its source or allocating a string.
#[derive(semio_framework_value::RetireOwned)]
pub struct FieldClassifier { source: u64, start: usize, next: usize, mode: u8, candidates: u8, number: bool, decimal: DecimalF64, finished: bool }

impl FieldClassifier {
 /// 🌱️ The caller places this fixed-size header under its construction grant.
 pub fn new(source: u64, start: usize, german: bool) -> Self { Self { source, start, next: start, mode: 0, candidates: if german { 15 } else { 3 }, number: true, decimal: DecimalF64::new(german), finished: false } }
 /// ⏱️ Quotes the fixed decimal buffer and classifier header initialization.
 pub const BIRTH_WORK: u64 = DecimalF64::BIRTH_WORK + 1;
 /// 📏️ Quotes the state update and its result, with no retained allocation.
 pub fn demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<(usize, u8, u8, bool)>() + DecimalF64::ACCEPT_COPY_BYTES, depth: 1, ..Default::default() } }
 /// ⏱️ The largest one-byte source update also pays the streaming decimal step.
 pub const STEP_WORK: u64 = 1 + DecimalF64::ACCEPT_WORK;
 fn validate(&self, source: u64, offset: usize) -> Result<(), ValueError> { if self.finished || source != self.source || offset != self.next { Err(ValueError::invariant("clipboard field source or position changed")) } else { Ok(()) } }
 fn grant(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { let g = effect.grant(); Ok(g.maximum_items > 0 && g.maximum_copy_bytes >= demand.copy_bytes && g.maximum_depth >= demand.depth && effect.remaining_work_units()? >= work) }
 fn pay(effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<(), ValueError> { if effect.performed(work)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard field classification exceeded its work grant")) } }
 /// 🪙️ Inspects one undecided byte or skips a whole chunk once its kind is certain.
 pub fn step(&mut self, source: u64, offset: usize, bytes: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(usize, RetainedCloneProgress), ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   self.validate(source, offset)?; let demand = Self::demand();
   if bytes.is_empty() || !Self::grant(effect, demand, Self::STEP_WORK)? { return Ok((0, Default::default())); }
   let count = if self.mode == 0 { 1 } else { bytes.len() };
   let next = self.next.checked_add(count).ok_or_else(|| ValueError::invariant("clipboard field extent overflow"))?;
   Self::pay(effect, Self::STEP_WORK)?;
   if self.mode == 0 {
    let byte = bytes[0]; let index = self.next - self.start;
    if index == 0 && byte == b'\'' { self.mode = 1; }
    else if index == 0 && byte == b'=' { self.mode = 2; }
    else {
     for (bit, word) in [(1, &b"true"[..]), (2, &b"false"[..]), (4, &b"wahr"[..]), (8, &b"falsch"[..])] {
      if word.get(index).copied() != Some(byte.to_ascii_lowercase()) { self.candidates &= !bit; }
     }
     if self.number { self.number = self.decimal.accept(byte); }
     if !self.number && self.candidates == 0 { self.mode = 3; }
    }
   }
   self.next = next;
   Ok((count, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard field classification receipt") }
 }
 /// 📏️ Quotes the result header and exact streaming decimal finalization.
 pub fn finish_demand(&self) -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<FieldKind>>() + size_of::<bool>() + if self.mode == 0 && self.number && self.next != self.start { self.decimal.finish_copy_demand() } else { 0 }, depth: 1, ..Default::default() } }
 /// ⏱️ Quotes exact numeric finalization or one nonnumeric publication.
 pub fn finish_work_demand(&self) -> u64 { if self.mode == 0 && self.number && self.next != self.start { self.decimal.finish_work_demand().saturating_add(1) } else { 1 } }
 /// 🏁️ Publishes the finite exact numeric result or the original text range.
 pub fn finish(&mut self, source: u64, end: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(FieldKind, RetainedCloneProgress)>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   self.validate(source, end)?; let demand = self.finish_demand(); let len = end - self.start;
   let work = self.finish_work_demand();
   if !Self::grant(effect, demand, work)? { return Ok(None); }
   Self::pay(effect, work)?;
   let kind = match self.mode {
    1 => FieldKind::Text { start: self.start + 1, end },
    2 => FieldKind::Formula { start: self.start + 1, end },
    3 => FieldKind::Text { start: self.start, end },
    _ if len == 0 => FieldKind::Empty,
    _ if (self.candidates & 1 != 0 && len == 4) || (self.candidates & 4 != 0 && len == 4) => FieldKind::Boolean(true),
    _ if (self.candidates & 2 != 0 && len == 5) || (self.candidates & 8 != 0 && len == 6) => FieldKind::Boolean(false),
    _ if self.number => self.decimal.finish().map_or(FieldKind::Text { start: self.start, end }, FieldKind::Number),
    _ => FieldKind::Text { start: self.start, end },
   };
   self.finished = true; Ok(Some((kind, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard field finish receipt") }
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

 #[test]
 fn fixture_classifies_one_byte_turns_and_skips_known_text() {
  let cases: serde_json::Value = serde_json::from_str(include_str!("clipboard-field-cases.json")).unwrap();
  let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 16384, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
  let mut wallet = AuthoringWallet::new(grant, 1 << 20);
  for case in cases.as_array().unwrap() {
   let text = case["input"].as_str().unwrap();
   for width in [1, 2, 4096] {
    let mut field = FieldClassifier::new(17, 0, case["locale"] == "de"); let mut at = 0;
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let turn = wallet.run(denied, 1, |effect| field.step(17, 0, text.as_bytes(), effect)).unwrap().unwrap().output;
    assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap().0, 0);
    while at < text.len() {
     let end = (at + width).min(text.len());
     let turn = wallet.run(grant, FieldClassifier::STEP_WORK, |effect| field.step(17, at, &text.as_bytes()[at..end], effect)).unwrap().unwrap().output;
     let (count, progress) = turn.result.unwrap(); assert!(count > 0 && progress.fits(grant)); at += count;
    }
    let turn = wallet.run(grant, field.finish_work_demand(), |effect| field.finish(17, at, effect)).unwrap().unwrap().output;
    let (kind, progress) = turn.result.unwrap().unwrap(); assert!(progress.fits(grant));
    let (label, value) = match kind {
     FieldKind::Empty => ("empty", ""), FieldKind::Text { start, end } => ("text", &text[start..end]),
     FieldKind::Formula { start, end } => ("formula", &text[start..end]), FieldKind::Boolean(true) => ("boolean:true", ""),
     FieldKind::Boolean(false) => ("boolean:false", ""), FieldKind::Number(number) => { assert_eq!(case["number"].as_f64(), Some(number)); ("number", "") },
    };
    assert_eq!(case["kind"], label); assert_eq!(case["value"], value);
   }
  }
 }

 #[test]
 fn identity_offset_and_work_are_checked_before_mutation() {
  let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 16384, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
  let mut wallet = AuthoringWallet::new(grant, 4096); let mut field = FieldClassifier::new(7, 5, false);
  let turn = wallet.run(grant, 1, |effect| field.step(8, 5, b"x", effect)).unwrap().unwrap().output; assert!(turn.result.is_err()); assert_eq!(turn.work, 0);
  let turn = wallet.run(grant, 1, |effect| field.step(7, 6, b"x", effect)).unwrap().unwrap().output; assert!(turn.result.is_err()); assert_eq!(turn.work, 0);
  let turn = wallet.run(grant, 0, |effect| field.step(7, 5, b"x", effect)).unwrap().unwrap().output; assert_eq!(turn.result.unwrap().0, 0);
  let turn = wallet.run(grant, FieldClassifier::STEP_WORK, |effect| field.step(7, 5, b"x", effect)).unwrap().unwrap().output; assert_eq!(turn.result.unwrap().0, 1);
  let turn = wallet.run(grant, 1, |effect| field.finish(7, 6, effect)).unwrap().unwrap().output; assert_eq!(turn.result.unwrap().unwrap().0, FieldKind::Text { start: 5, end: 6 });
 }
 #[test]
 fn numeric_work_denial_and_long_decimal_remain_resumable() {
  let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 16384, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
  let mut wallet = AuthoringWallet::new(grant, 1 << 20);
  for count in [3, 129] {
   let input = "1".repeat(count); let mut field = FieldClassifier::new(1, 0, false);
   for at in 0..count { wallet.run(grant, FieldClassifier::STEP_WORK, |effect| field.step(1, at, &input.as_bytes()[at..], effect)).unwrap().unwrap().output.result.unwrap(); }
   if count == 3 { let turn = wallet.run(grant, 1, |effect| field.finish(1, count, effect)).unwrap().unwrap().output; assert!(turn.result.unwrap().is_none()); assert_eq!(turn.work, 0); }
   let turn = wallet.run(grant, field.finish_work_demand(), |effect| field.finish(1, count, effect)).unwrap().unwrap().output;
   let kind = turn.result.unwrap().unwrap().0;
   assert_eq!(kind, FieldKind::Number(input.parse::<f64>().unwrap()));
  }
 }

}
