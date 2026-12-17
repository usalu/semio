//! 🪡️ Paid single-member numeric XML patch authorship from exact retained sources.
use super::clipboard_numeric_proof_adapter::NumericBatch;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{OriginalSourceTurnIssuerIdentity, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_numeric_batch::lexeme::NumericLexemeSource;
use semio_s_artifact_stdio_xlsx_base_numeric_semantic::{coordinate::{NumericCoordinateSource, NumericWorksheetSources}, numeric_value::OriginalNumericValue};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::is_finite_numeric_lexeme;
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildModified, XmlChildrenDiff, XmlDiff, XmlElementDiff, XmlNodeDiff}, snapshot::XmlNode};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Copy, Leaf, Reserve, Wrap, Ready, Noop, Failed, Closing, Done }
/// 🧳️ A single actual document patch or an exact unchanged result.
#[derive(semio_framework_value::RetireOwned)]
pub enum AuthoredNumeric { Unchanged, Patch(XmlDiff) }
/// ♻️ Returns each unconsumed owner to the caller's controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
pub enum AuthorResidue { Text(String), Siblings(Vec<XmlChildModified>), Node(XmlNodeDiff) }
/// 🪢️ Retains source identities, one bounded temporary and at most one nested patch frontier.
pub struct SingleNumericAuthor { issuer: OriginalSourceTurnIssuerIdentity, mutation: Identity, snapshot: Identity, root: Identity, authority: usize, index: usize, path: [usize; 5], length: usize, depth: usize, phase: Phase, text: Option<String>, siblings: Option<Vec<XmlChildModified>>, node: Option<XmlNodeDiff> }
impl Drop for SingleNumericAuthor { fn drop(&mut self) { assert!(std::thread::panicking() || self.phase == Phase::Done && self.text.is_none() && self.siblings.is_none() && self.node.is_none(), "numeric patch author requires paid output or residue handback"); } }
impl SingleNumericAuthor {
 /// 📏️ Quotes the original numeric proof and the result header for one authored leaf.
 pub fn birth_demand() -> Result<RetirementDemand, ValueError> { let mut d = OriginalNumericValue::inspect_demand(); d.copy_bytes = d.copy_bytes.checked_add(size_of::<Option<Self>>() + size_of::<Option<(usize, [usize; 5], &str)>>()).ok_or_else(|| ValueError::invariant("numeric patch birth quote overflow"))?; Ok(d) }
 /// ⛽️ Bounds one original-value check and two finite numeric lexeme inspections.
 pub fn birth_work() -> u64 { OriginalNumericValue::INSPECT_WORK + semio_s_artifact_stdio_xlsx_base_numeric_semantic::patch_coverage::OriginalNumericPatchCoverage::OBSERVE_WORK + 2 }
 /// 🎟️ Binds one exact numeric mutation member and its proven original physical value.
 pub fn receive(sources: &NumericWorksheetSources<'_, NumericBatch>, proof: &OriginalNumericValue, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| {
   if output.is_some() { return Err(ValueError::invariant("numeric patch author recipient occupied")); } let d = Self::birth_demand()?; let g = effect.grant();
   if g.maximum_items < 2 || !retained_clone_grant_admits(g, d) || effect.remaining_work_units()? < Self::birth_work() { return Ok(None); }
   let issuer = effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric patch author requires original Source"))?.issuer();
   let inspect = OriginalNumericValue::inspect_demand(); let child_grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: inspect.copy_bytes, maximum_capacity_bytes: inspect.capacity_bytes, maximum_release_bytes: inspect.release_bytes, maximum_depth: inspect.depth };
   let mut child = effect.reborrow(child_grant, OriginalNumericValue::INSPECT_WORK)?; let mut found = None; let turn = proof.inspect(sources, &mut found, &mut child); let Some(mut progress) = turn.result? else { return Ok(None); }; drop(child);
   let own_work = Self::birth_work() - OriginalNumericValue::INSPECT_WORK; if !effect.performed(own_work)? { return Err(ValueError::invariant("numeric patch validation exceeded Work").with_retained_progress(progress)); }
   let (index, path, old) = found.ok_or_else(|| ValueError::invariant("numeric original value proof absent").with_retained_progress(progress))?;
   let source = sources.mutation.get(); let text = source.numeric_lexeme(index).ok_or_else(|| ValueError::invariant("numeric authored lexeme absent").with_retained_progress(progress))?;
   if index >= source.coordinate_count() || !is_finite_numeric_lexeme(text) { return Err(ValueError::invariant("numeric patch author requires a finite native member").with_retained_progress(progress)); }
   let phase = if old == text { Phase::Noop } else { Phase::Copy };
   *output = Some(Self { issuer, mutation: sources.mutation.reference_identity(), snapshot: sources.snapshot.reference_identity(), root: sources.root.reference_identity(), authority: std::ptr::from_ref(sources.authority) as usize, index, path, length: text.len(), depth: 5, phase, text: None, siblings: None, node: None });
   progress.copied_items += 1; progress.copied_bytes = d.copy_bytes; Ok(Some(progress))
  })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 fn validate(&self, sources: &NumericWorksheetSources<'_, NumericBatch>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
  if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.mutation != sources.mutation.reference_identity() || self.snapshot != sources.snapshot.reference_identity() || self.root != sources.root.reference_identity() || self.authority != std::ptr::from_ref(sources.authority) as usize || sources.mutation.get().numeric_lexeme(self.index).is_none_or(|text| text.len() != self.length) { return Err(ValueError::invariant("numeric patch author original source changed")); } Ok(())
 }
 /// 📏️ Quotes one bounded allocation, scalar transition or final patch transfer.
 pub fn demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
  let fixed = |copy_bytes| RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
  Ok(match self.phase {
   Phase::Copy => (RetirementDemand { capacity_bytes: self.length, ..fixed(size_of::<Option<String>>() + size_of::<Phase>() + self.length) }, self.length as u64 + 2),
   Phase::Leaf => (fixed(size_of::<Option<String>>() + 2 * size_of::<Option<XmlNodeDiff>>() + size_of::<XmlNode>() + size_of::<Phase>()), 2),
   Phase::Reserve => (RetirementDemand { capacity_bytes: size_of::<XmlChildModified>(), ..fixed(size_of::<Option<Vec<XmlChildModified>>>() + size_of::<Phase>()) }, 2),
   Phase::Wrap => (fixed(size_of::<Option<Vec<XmlChildModified>>>() + 2 * size_of::<Option<XmlNodeDiff>>() + size_of::<XmlChildModified>() + size_of::<XmlChildrenDiff>() + size_of::<XmlElementDiff>() + size_of::<usize>() + size_of::<Phase>()), 2),
   Phase::Ready | Phase::Noop => (fixed(size_of::<Option<XmlNodeDiff>>() + size_of::<XmlDiff>() + size_of::<AuthoredNumeric>() + size_of::<Option<AuthoredNumeric>>() + size_of::<Phase>()), 2),
   _ => return Err(ValueError::invariant("numeric patch author has no forward turn")),
  })
 }
 /// 🪙️ Advances exactly one allocation, nesting action or paid output placement.
 pub fn advance(&mut self, sources: &NumericWorksheetSources<'_, NumericBatch>, output: &mut Option<AuthoredNumeric>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| {
   let (d, work) = self.demand()?; if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work { return Ok(None); }
   if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "numeric patch author exceeded Work")); }
   self.validate(sources, effect)?; if output.is_some() { return Err(ValueError::invariant("numeric patch output occupied")); }
   match self.phase {
    Phase::Copy => {
     if effect.actual().is_some() || self.text.is_some() { return Err(ValueError::invariant("numeric patch text allocation unavailable")); }
     self.text = Some(String::new()); *effect.actual() = Some(0);
     let text = self.text.as_mut().expect("resident numeric text"); let result = text.try_reserve_exact(self.length); let actual = text.capacity(); *effect.actual() = Some(actual);
     let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
     if result.is_err() || actual < self.length || actual > effect.grant().maximum_capacity_bytes || actual > 4096 { self.phase = Phase::Failed; let posted = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<String>>() + size_of::<Phase>(), retained_capacity_bytes: actual, ..Default::default() }; return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "numeric patch text allocation refused").with_retained_progress(posted)); }
     text.push_str(sources.mutation.get().numeric_lexeme(self.index).expect("bound numeric lexeme")); self.phase = Phase::Leaf; return Ok(Some(progress));
    },
    Phase::Leaf => { let text = self.text.take().ok_or_else(|| ValueError::invariant("numeric patch text absent"))?; self.node = Some(XmlNodeDiff::Replace { node: Some(XmlNode::Text { text }) }); self.phase = Phase::Reserve; },
    Phase::Reserve => {
     if effect.actual().is_some() || self.siblings.is_some() { return Err(ValueError::invariant("numeric patch sibling allocation unavailable")); }
     self.siblings = Some(Vec::new()); *effect.actual() = Some(0); let siblings = self.siblings.as_mut().expect("resident siblings"); let result = siblings.try_reserve_exact(1); let actual = siblings.capacity().checked_mul(size_of::<XmlChildModified>()).ok_or_else(|| ValueError::invariant("numeric patch capacity overflow"))?; *effect.actual() = Some(actual);
     let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
     if result.is_err() || actual < size_of::<XmlChildModified>() || actual > effect.grant().maximum_capacity_bytes { self.phase = Phase::Failed; return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "numeric patch sibling allocation refused").with_retained_progress(progress)); }
     self.phase = Phase::Wrap; return Ok(Some(progress));
    },
    Phase::Wrap => {
     let mut siblings = self.siblings.take().ok_or_else(|| ValueError::invariant("numeric patch siblings absent"))?; let node = self.node.take().ok_or_else(|| ValueError::invariant("numeric patch child absent"))?;
     self.depth -= 1; siblings.push(XmlChildModified { index: self.path[self.depth], diff: node });
     self.node = Some(XmlNodeDiff::Element(XmlElementDiff { children: Some(XmlChildrenDiff { modified: siblings, ..Default::default() }), ..Default::default() }));
     self.phase = if self.depth == 0 { Phase::Ready } else { Phase::Reserve };
    },
    Phase::Ready => { *output = Some(AuthoredNumeric::Patch(XmlDiff { root: self.node.take(), ..Default::default() })); self.phase = Phase::Done; },
    Phase::Noop => { *output = Some(AuthoredNumeric::Unchanged); self.phase = Phase::Done; },
    _ => unreachable!("quoted numeric author phase"),
   }
   Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }))
  })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 /// 🛑️ Seals the author without dropping any partially assembled patch.
 pub fn begin_close(&mut self, sources: &NumericWorksheetSources<'_, NumericBatch>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| { if matches!(self.phase, Phase::Closing | Phase::Done) { return Err(ValueError::invariant("numeric patch close phase changed")); } let d = RetirementDemand { copy_bytes: size_of::<Phase>(), depth: 1, ..Default::default() }; if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 2 { return Ok(None); } if !effect.performed(2)? { return Err(ValueError::invariant("numeric patch close exceeded Work")); } self.validate(sources, effect)?; self.phase = Phase::Closing; Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 /// 📤️ Returns one owned residue per funded turn for the caller's controlled retirement.
 pub fn close_step(&mut self, sources: &NumericWorksheetSources<'_, NumericBatch>, residue: &mut Option<AuthorResidue>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| { if self.phase != Phase::Closing || residue.is_some() { return Err(ValueError::invariant("numeric patch residue recipient unavailable")); } let d = RetirementDemand { copy_bytes: size_of::<Option<AuthorResidue>>() + size_of::<Option<XmlNodeDiff>>() + size_of::<Option<Vec<XmlChildModified>>>() + size_of::<Option<String>>() + size_of::<Phase>(), depth: 1, ..Default::default() }; if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 2 { return Ok(None); } if !effect.performed(2)? { return Err(ValueError::invariant("numeric patch residue exceeded Work")); } self.validate(sources, effect)?; if let Some(text) = self.text.take() { *residue = Some(AuthorResidue::Text(text)); } else if let Some(siblings) = self.siblings.take() { *residue = Some(AuthorResidue::Siblings(siblings)); } else if let Some(node) = self.node.take() { *residue = Some(AuthorResidue::Node(node)); } else { self.phase = Phase::Done; } Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })) })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Done && self.text.is_none() && self.siblings.is_none() && self.node.is_none() }
}
