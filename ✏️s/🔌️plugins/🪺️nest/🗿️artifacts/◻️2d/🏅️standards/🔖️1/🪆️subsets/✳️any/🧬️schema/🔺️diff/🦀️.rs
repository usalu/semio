//! 🔺️ `Nest2dDiff` — a field-sparse, id-keyed delta over `Nest2dSnapshot`: the rules are an optional field patch,
//! every list carries removed identities, added rows at their canonical position and per-row field patches.

use crate::schema::snapshot::*;
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_kernel::list_delta::Keyed;
use std::collections::BTreeMap;

#[path = "🪡️anchor/🦀️.rs"]
pub mod contour_anchor;
pub use contour_anchor::{ContourAnchorEdit, ContourPointChange};

//#region 🔖️Optionals
/// 🔤️ An optional text field set to a value or cleared.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dOptionalText {
    pub value: Option<String>,
}

/// 🔢️ An optional number field set to a value or cleared.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dOptionalNumber {
    pub value: Option<f64>,
}

/// 🏅️ An optional grade field set to a value or cleared.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dOptionalGrade {
    pub value: Option<u32>,
}
//#endregion 🔖️Optionals

/// 🏁️ An absolute accepted result replacement or clear.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dOptionalLinearResult { pub value: Option<Nest2dStoredLinearResult> }

/// 📦️ An absolute staged result replacement or clear.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dOptionalLinearStage { pub value: Option<Nest2dLinearResultStage> }

/// ✂️ An ordered suffix replacement of one matching staged publication.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Nest2dLinearStageEdit {
    pub run_id: String,
    pub source: String,
    pub placement_offset: u32,
    pub unplaced_offset: u32,
    pub remove_placements: u32,
    pub remove_unplaced: u32,
    pub placements: Vec<Nest2dLinearPlacement>,
    pub unplaced: Vec<Nest2dInstanceKey>,
}

//#region 🔖️Patches
macro_rules! nest_patch {
    ($(#[$doc:meta])* $name:ident for $row:ty { plain { $($field:ident : $ty:ty),* } optional { $($ofield:ident : $wrap:ident),* } }) => {
        $(#[$doc])*
        #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, protocol::__value_derive::RetireOwned)]
        #[value(rename_all = "camelCase", default)]
        pub struct $name {
            $(pub $field: Option<$ty>,)*
            $(pub $ofield: Option<$wrap>,)*
        }

        impl $name {
            /// 🩹 The patch that turns `before` into `after`, field by field.
            pub fn between(before: &$row, after: &$row) -> Self {
                Self {
                    $($field: (before.$field != after.$field).then(|| after.$field.clone()),)*
                    $($ofield: (before.$ofield != after.$ofield).then(|| $wrap { value: after.$ofield.clone() }),)*
                }
            }
        }

        impl protocol::list_delta::RowPatch<$row> for $name {
            fn commit_into(&self, row: &mut $row, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
                $(if let Some(value) = &self.$field { row.$field = value.clone(); })*
                $(if let Some(value) = &self.$ofield { row.$ofield = value.value.clone(); })*
                Ok(())
            }
            fn inverse(&self, row: &$row) -> Self {
                Self { $($field: self.$field.as_ref().map(|_| row.$field.clone()),)* $($ofield: self.$ofield.as_ref().map(|_| $wrap { value: row.$ofield.clone() }),)* }
            }
            fn absorb(&mut self, later: Self) {
                $(if later.$field.is_some() { self.$field = later.$field; })*
                $(if later.$ofield.is_some() { self.$ofield = later.$ofield; })*
            }
            fn is_empty(&self) -> bool {
                true $(&& self.$field.is_none())* $(&& self.$ofield.is_none())*
            }
        }
    };
}

/// 🔢️ An optional unsigned work limit.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dOptionalU64 { pub value: Option<u64> }

/// 📏️ An optional linear plan.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dOptionalLinear { pub value: Option<Nest2dLinearSnapshot> }

nest_patch!(/// ⚙️ Independent nesting rule fields.
    Nest2dRulesPatch for Nest2dRules { plain { spacing: f64, kerf: f64, objective: Nest2dObjective, part_in_hole: bool, common_line: bool, guillotine: bool, start_corner: Nest2dCorner, seed: u64 } optional { work_limit: Nest2dOptionalU64, search_lanes: Nest2dOptionalGrade, curve_tolerance: Nest2dOptionalNumber, linear: Nest2dOptionalLinear } });

nest_patch!(/// 🧩️ Field patch over a part.
    Nest2dPartPatch for Nest2dPart { plain { outline: Nest2dContour, holes: Vec<Nest2dContour>, quantity: u32, priority: i32, value: f64, orientation: Nest2dOrientation, mirrorable: bool, allowed_stock_ids: Vec<String> } optional { label: Nest2dOptionalText, grain_degrees: Nest2dOptionalNumber, material: Nest2dOptionalText, thickness: Nest2dOptionalNumber, spacing: Nest2dOptionalNumber, group: Nest2dOptionalText, minimum_grade: Nest2dOptionalGrade } });

nest_patch!(/// 📏️ Independent margin values on a stock outline.
    Nest2dMarginPatch for Nest2dMargin { plain { left: f64, right: f64, top: f64, bottom: f64 } optional { } });

/// 🟫️ Stock fields with ordered compact contour-anchor edits.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, protocol::__value_derive::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dStockPatch {
    pub outline: Option<Nest2dStockOutline>,
    pub contour_edits: Vec<ContourAnchorEdit>,
    pub holes: Option<Vec<Nest2dContour>>,
    pub zones: Option<Vec<Nest2dZone>>,
    pub quantity: Option<u32>,
    pub cost: Option<f64>,
    pub remnant: Option<bool>,
    pub margin: Option<Nest2dMarginPatch>,
    pub label: Option<Nest2dOptionalText>,
    pub material: Option<Nest2dOptionalText>,
    pub thickness: Option<Nest2dOptionalNumber>,
    pub grain_degrees: Option<Nest2dOptionalNumber>,
}

impl Nest2dStockPatch {
    /// 🩹 The absolute stock patch between two versions.
    pub fn between(before: &Nest2dStock, after: &Nest2dStock) -> Self {
        Self {
            outline: (before.outline != after.outline).then(|| after.outline.clone()),
            contour_edits: Vec::new(),
            holes: (before.holes != after.holes).then(|| after.holes.clone()),
            zones: (before.zones != after.zones).then(|| after.zones.clone()),
            quantity: (before.quantity != after.quantity).then(|| after.quantity.clone()),
            cost: (before.cost != after.cost).then(|| after.cost.clone()),
            remnant: (before.remnant != after.remnant).then(|| after.remnant.clone()),
            margin: (before.margin != after.margin).then(|| Nest2dMarginPatch::between(&before.margin, &after.margin)),
            label: (before.label != after.label).then(|| Nest2dOptionalText { value: after.label.clone() }),
            material: (before.material != after.material).then(|| Nest2dOptionalText { value: after.material.clone() }),
            thickness: (before.thickness != after.thickness).then(|| Nest2dOptionalNumber { value: after.thickness.clone() }),
            grain_degrees: (before.grain_degrees != after.grain_degrees).then(|| Nest2dOptionalNumber { value: after.grain_degrees.clone() }),
        }
    }
}

impl protocol::list_delta::RowPatch<Nest2dStock> for Nest2dStockPatch {
    fn commit_into(&self, row: &mut Nest2dStock, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.outline { row.outline = value.clone(); }
        if !self.contour_edits.is_empty() {
            let Nest2dStockOutline::Contour(contour) = &mut row.outline else { return Err(protocol::MutationApplyError::new("mutation.apply.order-mismatch", "stock outline is not a contour")); };
            for edit in &self.contour_edits {
                if !edit.apply(contour) { return Err(protocol::MutationApplyError::new("mutation.apply.order-mismatch", "contour anchor does not match")); }
            }
        }
        if let Some(value) = &self.holes { row.holes = value.clone(); }
        if let Some(value) = &self.zones { row.zones = value.clone(); }
        if let Some(value) = &self.quantity { row.quantity = value.clone(); }
        if let Some(value) = &self.cost { row.cost = value.clone(); }
        if let Some(value) = &self.remnant { row.remnant = value.clone(); }
        if let Some(value) = &self.margin { protocol::list_delta::RowPatch::commit_into(value, &mut row.margin, _capability)?; }
        if let Some(value) = &self.label { row.label = value.value.clone(); }
        if let Some(value) = &self.material { row.material = value.value.clone(); }
        if let Some(value) = &self.thickness { row.thickness = value.value.clone(); }
        if let Some(value) = &self.grain_degrees { row.grain_degrees = value.value.clone(); }
        Ok(())
    }
    fn inverse(&self, row: &Nest2dStock) -> Self {
        Self {
            outline: self.outline.as_ref().map(|_| row.outline.clone()),
            contour_edits: if self.outline.is_some() { Vec::new() } else { self.contour_edits.iter().rev().map(ContourAnchorEdit::inverse).collect() },
            holes: self.holes.as_ref().map(|_| row.holes.clone()),
            zones: self.zones.as_ref().map(|_| row.zones.clone()),
            quantity: self.quantity.as_ref().map(|_| row.quantity.clone()),
            cost: self.cost.as_ref().map(|_| row.cost.clone()),
            remnant: self.remnant.as_ref().map(|_| row.remnant.clone()),
            margin: self.margin.as_ref().map(|patch| protocol::list_delta::RowPatch::inverse(patch, &row.margin)),
            label: self.label.as_ref().map(|_| Nest2dOptionalText { value: row.label.clone() }),
            material: self.material.as_ref().map(|_| Nest2dOptionalText { value: row.material.clone() }),
            thickness: self.thickness.as_ref().map(|_| Nest2dOptionalNumber { value: row.thickness.clone() }),
            grain_degrees: self.grain_degrees.as_ref().map(|_| Nest2dOptionalNumber { value: row.grain_degrees.clone() }),
        }
    }
    fn absorb(&mut self, later: Self) {
        if later.outline.is_some() { self.outline = later.outline; self.contour_edits.clear(); }
        self.contour_edits.extend(later.contour_edits);
        if later.holes.is_some() { self.holes = later.holes; }
        if later.zones.is_some() { self.zones = later.zones; }
        if later.quantity.is_some() { self.quantity = later.quantity; }
        if later.cost.is_some() { self.cost = later.cost; }
        if later.remnant.is_some() { self.remnant = later.remnant; }
        match (&mut self.margin, later.margin) {
            (Some(current), Some(later)) => protocol::list_delta::RowPatch::<Nest2dMargin>::absorb(current, later),
            (current, Some(later)) => *current = Some(later),
            (_, None) => {}
        }
        if later.label.is_some() { self.label = later.label; }
        if later.material.is_some() { self.material = later.material; }
        if later.thickness.is_some() { self.thickness = later.thickness; }
        if later.grain_degrees.is_some() { self.grain_degrees = later.grain_degrees; }
    }
    fn is_empty(&self) -> bool {
        self.outline.is_none() && self.contour_edits.is_empty() && self.holes.is_none() && self.zones.is_none() && self.quantity.is_none() && self.cost.is_none() && self.remnant.is_none() && self.margin.is_none() && self.label.is_none() && self.material.is_none() && self.thickness.is_none() && self.grain_degrees.is_none()
    }
}

nest_patch!(/// 📌️ Field patch over a placement.
    Nest2dPlacementPatch for Nest2dPlacement { plain { stock_id: String, stock_copy: u32, pose: Nest2dPose, pinned: bool } optional {  } });
nest_patch!(/// 📌️ Identity-only patch over a waiting reservation.
    Nest2dReservationPatch for Nest2dInstanceKey { plain { part_id: String, copy: u32 } optional { } });
//#endregion 🔖️Patches

//#region 🔖️Deltas
protocol::list_delta! {
    /// 📂 Row delta over the parts.
    pub Nest2dPartsDelta { removal: Nest2dPartsRemoval, insertion: Nest2dPartsInsertion, relocation: Nest2dPartsRelocation, modification: Nest2dPartsModification, row: Nest2dPart, patch: Nest2dPartPatch, list: Vec<Nest2dPart>, key: String = keyed, values_only }
}

protocol::list_delta! {
    /// 📂 Row delta over the stock.
    pub Nest2dStockDelta { removal: Nest2dStockRemoval, insertion: Nest2dStockInsertion, relocation: Nest2dStockRelocation, modification: Nest2dStockModification, row: Nest2dStock, patch: Nest2dStockPatch, list: Vec<Nest2dStock>, key: String = keyed, values_only }
}

protocol::list_delta! {
    /// 📂 Row delta over the placements.
    pub Nest2dPlacementsDelta { removal: Nest2dPlacementsRemoval, insertion: Nest2dPlacementsInsertion, relocation: Nest2dPlacementsRelocation, modification: Nest2dPlacementsModification, row: Nest2dPlacement, patch: Nest2dPlacementPatch, list: Vec<Nest2dPlacement>, key: String = keyed, values_only }
}
protocol::list_delta! {
    /// 📌️ Row delta over waiting reservations.
    pub Nest2dReservationsDelta { removal: Nest2dReservationsRemoval, insertion: Nest2dReservationsInsertion, relocation: Nest2dReservationsRelocation, modification: Nest2dReservationsModification, row: Nest2dInstanceKey, patch: Nest2dReservationPatch, list: Vec<Nest2dInstanceKey>, key: String = keyed, values_only }
}
//#endregion 🔖️Deltas

//#region 🔖️Diff
/// 🔺️ The sparse delta of one or more mutations.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.nest.nest2d")]
pub struct Nest2dDiff {
    #[state(artifact)]
    pub rules: Option<Nest2dRulesPatch>,
    #[state(artifact)]
    pub parts: Nest2dPartsDelta,
    #[state(artifact)]
    pub stock: Nest2dStockDelta,
    #[state(artifact)]
    pub placements: Nest2dPlacementsDelta,
    #[state(artifact)]
    pub waiting_reservations: Nest2dReservationsDelta,
    #[state(artifact)]
    pub linear_result: Option<Nest2dOptionalLinearResult>,
    #[state(artifact)]
    pub linear_stage: Option<Nest2dOptionalLinearStage>,
    #[state(artifact)]
    pub linear_stage_edits: Vec<Nest2dLinearStageEdit>,
}

macro_rules! between {
    ($base:expr, $next:expr, $delta:ident, $removal:ident, $insertion:ident, $modification:ident, $patch:ident) => {{
        let before: BTreeMap<String, usize> = $base.iter().enumerate().map(|(index, row)| (Keyed::key(row), index)).collect();
        let after: BTreeMap<String, usize> = $next.iter().enumerate().map(|(index, row)| (Keyed::key(row), index)).collect();
        $delta {
            removed: $base.iter().enumerate().filter(|(_, row)| !after.contains_key(&Keyed::key(*row))).map(|(index, row)| $removal { id: Keyed::key(row), index }).collect(),
            inserted: $next.iter().enumerate().filter(|(_, row)| !before.contains_key(&Keyed::key(*row))).map(|(index, row)| $insertion { index, row: row.clone() }).collect(),
            moved: Vec::new(),
            modified: $next
                .iter()
                .filter_map(|row| before.get(&Keyed::key(row)).map(|&index| (&$base[index], row)))
                .filter(|(old, new)| old != new)
                .map(|(old, new)| $modification { id: Keyed::key(new), patch: $patch::between(old, new) })
                .collect(),
        }
    }};
}

impl Nest2dDiff {
    /// 🔺️ The sparse delta that turns `base` into `next`; both must be in canonical order.
    pub fn between(base: &Nest2dSnapshot, next: &Nest2dSnapshot) -> Self {
        Self {
            rules: (base.rules != next.rules).then(|| Nest2dRulesPatch::between(&base.rules, &next.rules)),
            linear_result: (base.linear_result != next.linear_result).then(|| Nest2dOptionalLinearResult { value: next.linear_result.clone() }),
            linear_stage: (base.linear_stage != next.linear_stage).then(|| Nest2dOptionalLinearStage { value: next.linear_stage.clone() }),
            linear_stage_edits: Vec::new(),
            parts: between!(base.parts, next.parts, Nest2dPartsDelta, Nest2dPartsRemoval, Nest2dPartsInsertion, Nest2dPartsModification, Nest2dPartPatch),
            stock: between!(base.stock, next.stock, Nest2dStockDelta, Nest2dStockRemoval, Nest2dStockInsertion, Nest2dStockModification, Nest2dStockPatch),
            ..Self::copy_states_between(base, &next.placements, &next.waiting_reservations)
        }
    }

    /// 🧷️ The copy-state delta leaves inventory, geometry, and solved plans out of the comparison.
    pub fn copy_states_between(base: &Nest2dSnapshot, placements: &[Nest2dPlacement], reservations: &[Nest2dInstanceKey]) -> Self {
        Self {
            placements: between!(base.placements, placements, Nest2dPlacementsDelta, Nest2dPlacementsRemoval, Nest2dPlacementsInsertion, Nest2dPlacementsModification, Nest2dPlacementPatch),
            waiting_reservations: between!(base.waiting_reservations, reservations, Nest2dReservationsDelta, Nest2dReservationsRemoval, Nest2dReservationsInsertion, Nest2dReservationsModification, Nest2dReservationPatch),
            ..Self::default()
        }
    }
}
//#endregion 🔖️Diff

//#region 🔖️Apply
impl protocol::MutationDiff<Nest2dSnapshot> for Nest2dDiff {}

impl protocol::ColdMutationDiff<Nest2dSnapshot> for Nest2dDiff {
    fn absorb(&mut self, later: Self) {
        match (&mut self.rules, later.rules) {
            (Some(current), Some(later)) => protocol::list_delta::RowPatch::<Nest2dRules>::absorb(current, later),
            (current, Some(later)) => *current = Some(later),
            (_, None) => {}
        }
        if later.linear_result.is_some() { self.linear_result = later.linear_result; }
        if later.linear_stage.is_some() { self.linear_stage = later.linear_stage; self.linear_stage_edits.clear(); }
        self.linear_stage_edits.extend(later.linear_stage_edits);
        self.parts.absorb(later.parts);
        self.stock.absorb(later.stock);
        self.placements.absorb(later.placements);
        self.waiting_reservations.absorb(later.waiting_reservations);
    }

    fn apply(&self, unpublished: &mut Nest2dSnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let stage = self.linear_stage.as_ref().map_or(base.linear_stage.as_ref(), |value| value.value.as_ref());
        let mut lengths = stage.map(|value| (value.result.placements.len(), value.result.unplaced.len()));
        for edit in &self.linear_stage_edits {
            let stage = stage.ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.missing-target", "linear stage is absent"))?;
            let (placements, unplaced) = lengths.expect("stage exists");
            if stage.run_id != edit.run_id || stage.source != edit.source || (edit.placement_offset as usize).checked_add(edit.remove_placements as usize) != Some(placements) || (edit.unplaced_offset as usize).checked_add(edit.remove_unplaced as usize) != Some(unplaced) {
                return Err(protocol::MutationApplyError::new("mutation.apply.order-mismatch", "linear stage suffix does not match"));
            }
            lengths = Some(((edit.placement_offset as usize).checked_add(edit.placements.len()).ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.index-range", "linear stage length overflow"))?, (edit.unplaced_offset as usize).checked_add(edit.unplaced.len()).ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.index-range", "linear stage length overflow"))?));
            if lengths.is_some_and(|(placements, unplaced)| placements > stage.placement_total as usize || unplaced > stage.unplaced_total as usize) { return Err(protocol::MutationApplyError::new("mutation.apply.index-range", "linear stage exceeds its declared totals")); }
        }
        let parts = if self.parts.is_empty() { None } else { Some(self.parts.commit_onto(&base.parts, capability).map_err(|error| error.under(["parts"]))?) };
        let stock = if self.stock.is_empty() { None } else { Some(self.stock.commit_onto(&base.stock, capability).map_err(|error| error.under(["stock"]))?) };
        let placements = if self.placements.is_empty() { None } else { Some(self.placements.commit_onto(&base.placements, capability).map_err(|error| error.under(["placements"]))?) };
        let waiting_reservations = if self.waiting_reservations.is_empty() { None } else { Some(self.waiting_reservations.commit_onto(&base.waiting_reservations, capability).map_err(|error| error.under(["waitingReservations"]))?) };
        if parts.is_some() || placements.is_some() || waiting_reservations.is_some() {
            validate_waiting_reservations_for(parts.as_deref().unwrap_or(&base.parts), placements.as_deref().unwrap_or(&base.placements), waiting_reservations.as_deref().unwrap_or(&base.waiting_reservations))
                .map_err(|error| protocol::MutationApplyError::new("mutation.apply.conflict", error.to_string()))?;
        }
        if let Some(value) = &self.rules { protocol::list_delta::RowPatch::commit_into(value, &mut unpublished.rules, capability)?; }
        if let Some(value) = &self.linear_result { unpublished.linear_result = value.value.clone(); }
        if let Some(value) = &self.linear_stage { unpublished.linear_stage = value.value.clone(); }
        for edit in &self.linear_stage_edits {
            let result = &mut unpublished.linear_stage.as_mut().expect("stage edits validated").result;
            result.placements.truncate(edit.placement_offset as usize);
            result.unplaced.truncate(edit.unplaced_offset as usize);
            result.placements.extend(edit.placements.iter().cloned());
            result.unplaced.extend(edit.unplaced.iter().cloned());
        }
        if let Some(value) = parts { unpublished.parts = value; }
        if let Some(value) = stock { unpublished.stock = value; }
        if let Some(value) = placements { unpublished.placements = value; }
        if let Some(value) = waiting_reservations { unpublished.waiting_reservations = value; }
        Ok(())
    }
}

impl protocol::DiffAlgebra<Nest2dSnapshot> for Nest2dDiff {
    fn is_empty(&self) -> bool {
        self.rules.is_none() && self.linear_result.is_none() && self.linear_stage.is_none() && self.linear_stage_edits.is_empty() && self.parts.is_empty() && self.stock.is_empty() && self.placements.is_empty() && self.waiting_reservations.is_empty()
    }
}

impl protocol::ColdDiffAlgebra<Nest2dSnapshot> for Nest2dDiff {
    fn inverse(&self, base: &Nest2dSnapshot) -> Self {
        Self {
            rules: self.rules.as_ref().map(|patch| protocol::list_delta::RowPatch::inverse(patch, &base.rules)),
            linear_result: self.linear_result.as_ref().map(|_| Nest2dOptionalLinearResult { value: base.linear_result.clone() }),
            linear_stage: self.linear_stage.as_ref().map(|_| Nest2dOptionalLinearStage { value: base.linear_stage.clone() }),
            linear_stage_edits: if self.linear_stage.is_some() || self.linear_stage_edits.is_empty() { Vec::new() } else if let [edit] = self.linear_stage_edits.as_slice() {
                base.linear_stage.as_ref().and_then(|stage| {
                    let placements = stage.result.placements.get(edit.placement_offset as usize..)?;
                    let unplaced = stage.result.unplaced.get(edit.unplaced_offset as usize..)?;
                    Some(vec![Nest2dLinearStageEdit { run_id: edit.run_id.clone(), source: edit.source.clone(), placement_offset: edit.placement_offset, unplaced_offset: edit.unplaced_offset, remove_placements: edit.placements.len() as u32, remove_unplaced: edit.unplaced.len() as u32, placements: placements.to_vec(), unplaced: unplaced.to_vec() }])
                }).unwrap_or_default()
            } else {
                let mut stage = base.linear_stage.clone();
                let mut inverse = Vec::new();
                for edit in &self.linear_stage_edits {
                    let Some(stage) = stage.as_mut() else { break };
                    let result = &mut stage.result;
                    let placement_offset = edit.placement_offset as usize;
                    let unplaced_offset = edit.unplaced_offset as usize;
                    if placement_offset > result.placements.len() || unplaced_offset > result.unplaced.len() { break; }
                    inverse.push(Nest2dLinearStageEdit { run_id: edit.run_id.clone(), source: edit.source.clone(), placement_offset: edit.placement_offset, unplaced_offset: edit.unplaced_offset, remove_placements: edit.placements.len() as u32, remove_unplaced: edit.unplaced.len() as u32, placements: result.placements[placement_offset..].to_vec(), unplaced: result.unplaced[unplaced_offset..].to_vec() });
                    result.placements.truncate(placement_offset);
                    result.unplaced.truncate(unplaced_offset);
                    result.placements.extend(edit.placements.iter().cloned());
                    result.unplaced.extend(edit.unplaced.iter().cloned());
                }
                inverse.reverse(); inverse
            },
            parts: self.parts.inverse(&base.parts),
            stock: self.stock.inverse(&base.stock),
            placements: self.placements.inverse(&base.placements),
            waiting_reservations: self.waiting_reservations.inverse(&base.waiting_reservations),
        }
    }
}
//#endregion 🔖️Apply
