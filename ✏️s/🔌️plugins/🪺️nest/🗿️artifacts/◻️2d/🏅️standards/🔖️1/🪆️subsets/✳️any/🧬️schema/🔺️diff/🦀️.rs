//! 🔺️ `Nest2dDiff` — a field-sparse, id-keyed delta over `Nest2dSnapshot`: the rules are an optional absolute value,
//! every list carries removed identities, added rows at their canonical position and per-row field patches.

use crate::schema::snapshot::*;
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_kernel::list_delta::Keyed;
use std::collections::BTreeMap;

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

nest_patch!(/// 🧩️ Field patch over a part.
    Nest2dPartPatch for Nest2dPart { plain { outline: Nest2dContour, holes: Vec<Nest2dContour>, quantity: u32, priority: i32, value: f64, orientation: Nest2dOrientation, mirrorable: bool, allowed_stock_ids: Vec<String> } optional { label: Nest2dOptionalText, grain_degrees: Nest2dOptionalNumber, material: Nest2dOptionalText, thickness: Nest2dOptionalNumber, spacing: Nest2dOptionalNumber, group: Nest2dOptionalText, minimum_grade: Nest2dOptionalGrade } });

nest_patch!(/// 🟫️ Field patch over a stock piece.
    Nest2dStockPatch for Nest2dStock { plain { outline: Nest2dStockOutline, holes: Vec<Nest2dContour>, zones: Vec<Nest2dZone>, quantity: u32, cost: f64, remnant: bool, margin: Nest2dMargin } optional { label: Nest2dOptionalText, material: Nest2dOptionalText, thickness: Nest2dOptionalNumber, grain_degrees: Nest2dOptionalNumber } });

nest_patch!(/// 📌️ Field patch over a placement.
    Nest2dPlacementPatch for Nest2dPlacement { plain { stock_id: String, stock_copy: u32, pose: Nest2dPose, pinned: bool } optional {  } });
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
//#endregion 🔖️Deltas

//#region 🔖️Diff
/// 🔺️ The sparse delta of one or more mutations.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.nest.nest2d")]
pub struct Nest2dDiff {
    #[state(artifact)]
    pub rules: Option<Nest2dRules>,
    #[state(artifact)]
    pub parts: Nest2dPartsDelta,
    #[state(artifact)]
    pub stock: Nest2dStockDelta,
    #[state(artifact)]
    pub placements: Nest2dPlacementsDelta,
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
            rules: (base.rules != next.rules).then_some(next.rules),
            parts: between!(base.parts, next.parts, Nest2dPartsDelta, Nest2dPartsRemoval, Nest2dPartsInsertion, Nest2dPartsModification, Nest2dPartPatch),
            stock: between!(base.stock, next.stock, Nest2dStockDelta, Nest2dStockRemoval, Nest2dStockInsertion, Nest2dStockModification, Nest2dStockPatch),
            placements: between!(base.placements, next.placements, Nest2dPlacementsDelta, Nest2dPlacementsRemoval, Nest2dPlacementsInsertion, Nest2dPlacementsModification, Nest2dPlacementPatch),
        }
    }
}
//#endregion 🔖️Diff

//#region 🔖️Apply
impl protocol::MutationDiff<Nest2dSnapshot> for Nest2dDiff {}

impl protocol::ColdMutationDiff<Nest2dSnapshot> for Nest2dDiff {
    fn absorb(&mut self, later: Self) {
        if later.rules.is_some() {
            self.rules = later.rules;
        }
        self.parts.absorb(later.parts);
        self.stock.absorb(later.stock);
        self.placements.absorb(later.placements);
    }

    fn apply(&self, unpublished: &mut Nest2dSnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let next = Nest2dSnapshot {
            rules: self.rules.unwrap_or(base.rules),
            parts: self.parts.commit_onto(&base.parts, capability).map_err(|error| error.under(["parts"]))?,
            stock: self.stock.commit_onto(&base.stock, capability).map_err(|error| error.under(["stock"]))?,
            placements: self.placements.commit_onto(&base.placements, capability).map_err(|error| error.under(["placements"]))?,
        };
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<Nest2dSnapshot> for Nest2dDiff {
    fn is_empty(&self) -> bool {
        self.rules.is_none() && self.parts.is_empty() && self.stock.is_empty() && self.placements.is_empty()
    }
}

impl protocol::ColdDiffAlgebra<Nest2dSnapshot> for Nest2dDiff {
    fn inverse(&self, base: &Nest2dSnapshot) -> Self {
        Self {
            rules: self.rules.map(|_| base.rules),
            parts: self.parts.inverse(&base.parts),
            stock: self.stock.inverse(&base.stock),
            placements: self.placements.inverse(&base.placements),
        }
    }
}
//#endregion 🔖️Apply
