//! 🏷️ Source-bound preflight for appending or removing one XML attribute without reordering others.
use semio_s_artifact_stdio_xml::schema::{diff::{XmlAttributesDiff, XmlNodeDiff}, snapshot::{XmlAttr, XmlNode}};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::{RetainedCloneRef, retained_clone_grant_admits},
};
use std::mem::size_of;

const NAME_STEP: usize = 32;

/// 📍 An authored append or removal relative to the original attribute vector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetainedXmlAttributeAction {
    Append(usize),
    Remove(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Shape,
    Append,
    Remove,
    Complete,
}

/// 🪪 Verifies the exact source identities and scans attribute names with bounded work.
pub struct RetainedXmlAttributeEdit {
    base: (u64, usize, usize, usize),
    diff: (u64, usize, usize, usize),
    name: &'static str,
    phase: Phase,
    original: usize,
    authored: usize,
    compared: usize,
    removal: Option<usize>,
    action: Option<RetainedXmlAttributeAction>,
}

impl RetainedXmlAttributeEdit {
    /// 📦 Quotes placement or retirement of the cursor.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📏 Quotes storage for one bounded comparison or one index transition.
    pub fn demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 🧷 Captures independently issued original-node and authored-diff references.
    pub fn receive(
        base: RetainedCloneRef<'_, XmlNode>,
        diff: RetainedCloneRef<'_, XmlNodeDiff>,
        name: &'static str,
        output: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() || name.is_empty() || name.len() > NAME_STEP {
                return Err(ValueError::invariant("invalid XML attribute edit receiver"));
            }
            let demand = Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
                return Ok(None);
            }
            *output = Some(Self {
                base: base.reference_identity(),
                diff: diff.reference_identity(),
                name,
                phase: Phase::Shape,
                original: 0,
                authored: 0,
                compared: 0,
                removal: None,
                action: None,
            });
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ⏭️ Spends one work unit on a shape, fixed-size name comparison, or index transition.
    pub fn step(
        &mut self,
        base: RetainedCloneRef<'_, XmlNode>,
        diff: RetainedCloneRef<'_, XmlNodeDiff>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::demand();
            if self.is_complete() || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
                return Ok(None);
            }
            if base.reference_identity() != self.base || diff.reference_identity() != self.diff {
                return Err(ValueError::invariant("XML attribute edit source changed"));
            }
            self.advance(base.get(), diff.get());
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🚦 Indicates whether the proof reached an accepted or refused shape.
    pub fn is_complete(&self) -> bool {
        self.phase == Phase::Complete
    }

    /// 🎟️ Returns the accepted operation after verification.
    pub fn action(&self) -> Option<RetainedXmlAttributeAction> {
        self.action
    }

    pub(super) fn anchor_action(
        &self, base: RetainedCloneRef<'_, XmlNode>, diff: RetainedCloneRef<'_, XmlNodeDiff>,
    ) -> Result<RetainedXmlAttributeAction, ValueError> {
        if self.name != "r" || base.reference_identity() != self.base || diff.reference_identity() != self.diff {
            return Err(ValueError::invariant("worksheet successor anchor source changed"));
        }
        self.action.ok_or_else(|| ValueError::invariant("worksheet successor anchor proof is unavailable"))
    }

    pub(super) fn checked_anchor_append<'a>(
        &self, base: RetainedCloneRef<'_, XmlNode>, diff: RetainedCloneRef<'a, XmlNodeDiff>,
    ) -> Result<Option<RetainedCloneRef<'a, XmlAttr>>, ValueError> {
        let action = self.anchor_action(base, diff)?;
        Ok(matches!(action, RetainedXmlAttributeAction::Append(_)).then(|| {
            diff.project(2, |value| {
                let XmlNodeDiff::Element(edit) = value else { unreachable!("proved XML element edit") };
                &edit.attributes.as_ref().expect("proved XML attribute edit").added[0]
            })
        }))
    }

    /// 📏 Quotes the exact original append payload as an XML attribute pair.
    pub fn appended_attribute_demand() -> RetirementDemand {
        RetainedCloneRef::<XmlNodeDiff>::projection_demand::<XmlAttr>()
    }

    /// ⛽ Quotes authenticating and issuing the original appended attribute.
    pub fn appended_attribute_work() -> Result<u64, ValueError> {
        RetainedCloneRef::<XmlNodeDiff>::projection_work_demand(1)?
            .checked_add(1)
            .ok_or_else(|| ValueError::invariant("XML appended attribute projection work overflow"))
    }

    /// 🎟️ Lends the authored attribute directly to the indexed collection committer.
    pub fn appended_attribute<'a>(
        &self,
        diff: RetainedCloneRef<'a, XmlNodeDiff>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlAttr>, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::appended_attribute_demand();
            let work = Self::appended_attribute_work()?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work {
                return Ok(None);
            }
            if !effect.performed(1)? {
                return Ok(None);
            }
            if diff.reference_identity() != self.diff || !matches!(self.action, Some(RetainedXmlAttributeAction::Append(_))) {
                return Err(ValueError::invariant("XML attribute append source or action changed"));
            }
            if !effect.performed(work - 1)? {
                return Ok(None);
            }
            let turn = diff.project_paid(2, 1, work - 1, effect.grant(), |value| {
                let result = match value {
                    XmlNodeDiff::Element(edit) => edit.attributes.as_ref().and_then(|attributes| attributes.added.first()),
                    _ => None,
                }.ok_or_else(|| ValueError::invariant("XML authored attribute append disappeared"));
                RetainedWorkOutcome { result, work: 1 }
            });
            if turn.work != u128::from(work - 1) {
                return Err(ValueError::invariant("XML appended attribute projection work changed"));
            }
            turn.result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ♻️ Returns the fixed cursor slot once the proof has been consumed or canceled.
    pub fn retire(
        output: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if output.is_none() || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
                return Ok(None);
            }
            *output = None;
            Ok(Some(Self::progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
    }

    fn advance(&mut self, base: &XmlNode, diff: &XmlNodeDiff) {
        let (XmlNode::Element { attrs, .. }, XmlNodeDiff::Element(edit)) = (base, diff) else {
            self.phase = Phase::Complete;
            return;
        };
        let Some(patch) = &edit.attributes else {
            self.phase = Phase::Complete;
            return;
        };
        if self.phase == Phase::Shape {
            self.phase = self.shape(attrs.len(), edit.name.is_some() || edit.children.is_some(), patch);
            return;
        }
        let Some(original) = attrs.get(self.original) else {
            self.action = match self.phase {
                Phase::Append if patch.order.get(self.authored).is_some_and(|name| name == self.name) => {
                    Some(RetainedXmlAttributeAction::Append(self.original))
                }
                Phase::Remove if self.authored == patch.order.len() => self.removal.map(RetainedXmlAttributeAction::Remove),
                _ => None,
            };
            self.phase = Phase::Complete;
            return;
        };
        if self.compared == 0 && original.name == self.name {
            if self.phase == Phase::Remove && self.removal.is_none() {
                self.removal = Some(self.original);
                self.original += 1;
            } else {
                self.phase = Phase::Complete;
            }
            return;
        }
        let source = original.name.as_bytes();
        let target = patch.order.get(self.authored).map(|name| name.as_bytes());
        let Some(target) = target.filter(|name| name.len() == source.len()) else {
            self.phase = Phase::Complete;
            return;
        };
        let end = self.compared.saturating_add(NAME_STEP).min(source.len());
        if source[self.compared..end] != target[self.compared..end] {
            self.phase = Phase::Complete;
        } else if end == source.len() {
            self.original += 1;
            self.authored += 1;
            self.compared = 0;
        } else {
            self.compared = end;
        }
    }

    fn shape(&self, len: usize, mixed: bool, patch: &XmlAttributesDiff) -> Phase {
        if mixed || !patch.modified.is_empty() {
            return Phase::Complete;
        }
        match (patch.added.as_slice(), patch.removed.as_slice()) {
            ([item], []) if item.name == self.name && len.checked_add(1) == Some(patch.order.len()) => Phase::Append,
            ([], [name]) if name == self.name && len.checked_sub(1) == Some(patch.order.len()) => Phase::Remove,
            _ => Phase::Complete,
        }
    }
}
