//! 🧵 Bounded tape-to-paged-text bridge; staged, not mounted.
use std::{marker::PhantomPinned, mem::size_of, pin::Pin};
use semio_framework_value::paged::{PagedUtf8, PagedUtf8AppendCursor};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};

const WINDOW: usize = 1024;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Fill, Validate, Append, Close, Done, Cancel }

/// 🧺 Pin this window and keep its destination at a stable address until cursor close.
pub struct TextOwner { bytes: [u8; WINDOW], len: usize, prefix: usize, scan: usize, next: usize, end: usize, source: u64, phase: Phase, cursor: PagedUtf8AppendCursor, _pin: PhantomPinned }
impl TextOwner {
 pub fn new(source: u64, start: usize, end: usize) -> Result<Self, ValueError> {
  if end < start { return Err(ValueError::invariant("clipboard text range reversed")); }
  Ok(Self { bytes: [0; WINDOW], len: 0, prefix: 0, scan: 0, next: start, end, source, phase: Phase::Fill, cursor: Default::default(), _pin: PhantomPinned })
 }
 fn paid(effect: &mut RetainedAllocationEffect<'_>, copy: usize, work: u64) -> Result<bool, ValueError> {
  let g = effect.grant();
  if g.maximum_items == 0 || g.maximum_copy_bytes < copy || g.maximum_depth < 1 || effect.remaining_work_units()? < work { return Ok(false); }
  effect.performed(work)
 }
 /// 📥 Accepts a funded prefix of the current tape event.
 pub fn feed(self: Pin<&mut Self>, source: u64, offset: usize, input: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(usize, RetainedCloneProgress), ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   let this = unsafe { self.get_unchecked_mut() };
   if this.phase != Phase::Fill || source != this.source || offset != this.next { return Err(ValueError::invariant("clipboard text source or position changed")); }
   let header = size_of::<(usize, usize)>();
   let count = input.len().min(WINDOW - this.len).min(this.end - this.next).min(effect.grant().maximum_copy_bytes.saturating_sub(header));
   if count == 0 || !Self::paid(effect, count + header, 1)? { return Ok((0, Default::default())); }
   this.bytes[this.len..this.len + count].copy_from_slice(&input[..count]); this.len += count; this.next += count;
   Ok((count, RetainedCloneProgress { copied_items: 1, copied_bytes: count + header, ..Default::default() }))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("text feed receipt") }
 }
 /// 🔎 Validates at most one Unicode scalar under one work unit.
 pub fn seal(self: Pin<&mut Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   let this = unsafe { self.get_unchecked_mut() };
   if !matches!(this.phase, Phase::Fill | Phase::Validate) || (this.len < WINDOW && this.next != this.end) { return Err(ValueError::invariant("clipboard text window is not ready")); }
   let copy = size_of::<(usize, usize, Phase)>();
   if !Self::paid(effect, copy, 1)? { return Ok(None); }
   if this.scan == this.len {
    this.prefix = this.scan; this.phase = if this.prefix == 0 { Phase::Done } else { Phase::Append };
   } else {
    let tail = &this.bytes[this.scan..this.len];
    let width = match tail[0] { 0x00..=0x7f => 1, 0xc2..=0xdf => 2, 0xe0..=0xef => 3, 0xf0..=0xf4 => 4, _ => return Err(ValueError::invariant("clipboard text is not UTF-8")) };
    if tail.len() < width {
     if std::str::from_utf8(tail).is_ok() || std::str::from_utf8(tail).unwrap_err().error_len().is_some() || this.next == this.end || this.scan == 0 { return Err(ValueError::invariant("clipboard text is not UTF-8")); }
     this.prefix = this.scan; this.phase = Phase::Append;
    } else {
     std::str::from_utf8(&tail[..width]).map_err(|_| ValueError::invariant("clipboard text is not UTF-8"))?;
     this.scan += width; this.phase = Phase::Validate;
    }
   }
   Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("text seal receipt") }
 }
 /// 🧷 Every byte in the prefix has been validated and remains immutable until append closes.
 fn sealed_text(&self) -> &str { unsafe { std::str::from_utf8_unchecked(&self.bytes[..self.prefix]) } }
 /// 📏 Quotes the current original append.
 pub fn append_demand<const N: usize>(self: Pin<&Self>, output: &PagedUtf8<N>, body: usize) -> Result<RetirementDemand, ValueError> {
  let this = self.get_ref(); if this.phase != Phase::Append { return Err(ValueError::invariant("clipboard text is not appending")); }
  this.cursor.next_advance_demand(this.sealed_text(), output, body)
 }
 /// 🧱 Copies into separately paid native pages.
 pub fn append<const N: usize>(self: Pin<&mut Self>, output: &mut PagedUtf8<N>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
  let this = unsafe { self.get_unchecked_mut() };
  if this.phase != Phase::Append { return RetainedWorkOutcome { result: Err(ValueError::invariant("clipboard text is not appending")), work: 0 }; }
  let text = unsafe { std::str::from_utf8_unchecked(&this.bytes[..this.prefix]) };
  this.cursor.advance_funded(text, output, body, effect)
 }
 /// 🏁 Starts cursor closure after a paid completed append.
 pub fn finish_append(self: Pin<&mut Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   let this = unsafe { self.get_unchecked_mut() };
   if this.phase != Phase::Append || !this.cursor.complete { return Err(ValueError::invariant("clipboard append is incomplete")); }
   let copy = size_of::<Phase>() + 2 * size_of::<bool>();
   if !Self::paid(effect, copy, 1)? { return Ok(None); }
   this.cursor.begin_close(); this.phase = Phase::Close;
   Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("text close receipt") }
 }
 /// ♻ Lends original cursor custody to the existing controlled retirement driver.
 pub fn cursor(self: Pin<&mut Self>) -> Option<&mut dyn ErasedSnapshotRetirement> {
  let this = unsafe { self.get_unchecked_mut() }; if matches!(this.phase, Phase::Close | Phase::Cancel) { Some(&mut this.cursor) } else { None }
 }
 /// 🛑 Begins exact cursor closure; separately retire the partially built output.
 pub fn cancel(self: Pin<&mut Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   let this = unsafe { self.get_unchecked_mut() };
   if matches!(this.phase, Phase::Cancel | Phase::Done) { return Err(ValueError::invariant("clipboard text is already terminal or cancelling")); }
   let copy = size_of::<Phase>() + 2 * size_of::<bool>();
   if !Self::paid(effect, copy, 1)? { return Ok(None); }
   this.cursor.begin_close(); this.phase = Phase::Cancel;
   Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("text cancel receipt") }
 }
 /// 🔁 Resets only after original cursor retirement is terminal.
 pub fn reset(self: Pin<&mut Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let boundary = effect.performed_boundary();
  let result = (|| {
   let this = unsafe { self.get_unchecked_mut() };
   if !matches!(this.phase, Phase::Close | Phase::Cancel) || !this.cursor.terminal_is_empty() { return Err(ValueError::invariant("clipboard append cursor is not closed")); }
   let remaining = this.len - this.prefix; let copy = remaining + size_of::<(usize, usize, usize, Phase, PagedUtf8AppendCursor)>();
   if !Self::paid(effect, copy, 1)? { return Ok(None); }
   this.bytes.copy_within(this.prefix..this.len, 0); this.len = remaining; this.prefix = 0; this.scan = 0;
   this.cursor = Default::default(); this.phase = if this.phase == Phase::Cancel || this.next == this.end && remaining == 0 { Phase::Done } else { Phase::Fill };
   Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
  })();
  RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("text reset receipt") }
 }
 pub fn done(self: Pin<&Self>) -> bool { self.get_ref().phase == Phase::Done }
}

#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkPoll};

 #[test]
 fn one_work_validation_and_bound_cursor_cancel() {
  let law: serde_json::Value = serde_json::from_str(include_str!("clipboard-text-window-law.json")).unwrap();
  assert_eq!(law["window"], WINDOW);
  let input = format!("{}🙂漢e\u{301}", "a".repeat(1023));
  let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
  let mut wallet = AuthoringWallet::new(grant, 1 << 20);
  let mut owner = Box::pin(TextOwner::new(7, 0, input.len()).unwrap());
  let feed = wallet.run(grant, 1, |e| owner.as_mut().feed(7, 0, input.as_bytes(), e)).unwrap().unwrap().output;
  assert_eq!(feed.result.unwrap().0, WINDOW);
  let denied = wallet.run(grant, 0, |e| owner.as_mut().seal(e)).unwrap().unwrap().output;
  assert!(denied.result.unwrap().is_none()); assert_eq!(denied.work, 0);
  for _ in 0..WINDOW {
   let step = wallet.run(grant, 1, |e| owner.as_mut().seal(e)).unwrap().unwrap().output;
   assert_eq!(step.work, 1); assert!(step.result.unwrap().is_some());
  }
  assert!(owner.phase == Phase::Append); assert_eq!(owner.prefix, 1023);
  assert_eq!(owner.sealed_text(), &input[..1023]);
  let mut output = PagedUtf8::<{usize::MAX}>::default();
  let step = wallet.run(grant, 1, |e| owner.as_mut().append(&mut output, 1024, e)).unwrap().unwrap().output;
  step.result.unwrap();
  let step = wallet.run(grant, 1, |e| owner.as_mut().cancel(e)).unwrap().unwrap().output;
  assert!(step.result.unwrap().is_some());
  let poll = wallet.run(grant, 1, |e| owner.as_mut().cursor().unwrap().close_step(1024, e)).unwrap().unwrap().output;
  match poll { RetainedWorkPoll::Complete(turn) => { turn.result.unwrap(); }, RetainedWorkPoll::Pending { .. } => panic!("cursor closure was pending") }
  let step = wallet.run(grant, 1, |e| owner.as_mut().reset(e)).unwrap().unwrap().output;
  assert!(step.result.unwrap().is_some()); assert!(owner.as_ref().done());
  assert_eq!(input.as_bytes()[1023..1027], *"🙂".as_bytes()); assert!(output.is_empty());
 }
}
