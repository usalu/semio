//! 🗂️ Keyed row sections of the ISO 16757 diff: the geometry objects, selection constraints and part number inputs rows and the script limits patch. See [`super`].

use super::*;

/// 🔑️ A `geometry.objects` entry: its map key and value.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct Iso16757GeometryObjectsEntry {
    pub key: String,
    pub value: semio_s_artifact_norm_iso16757_model::part_2::GeometryObject,
}

/// 🔺️ Keyed diff of the `geometry.objects` map: added entries, removed keys and modified entry patches.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757GeometryObjectsRows {
    pub added: Vec<Iso16757GeometryObjectsEntry>,
    pub removed: Vec<String>,
}

impl Iso16757GeometryObjectsRows {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty()
    }

    pub(super) fn apply_rows(&self, base: &semio_s_artifact_norm_iso16757_model::IdMap<semio_s_artifact_norm_iso16757_model::part_2::GeometryObject>) -> Result<semio_s_artifact_norm_iso16757_model::IdMap<semio_s_artifact_norm_iso16757_model::part_2::GeometryObject>, protocol::MutationApplyError> {
        let mut map = base.clone();
        for key in &self.removed {
            map.cold_remove(key).ok_or_else(|| missing_target(format!("removed entry \"{key}\"")).at([key.clone()]))?;
        }
        for entry in &self.added {
            if map.cold_insert(entry.key.clone(), entry.value.clone()).is_some() {
                return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-id", format!("entry \"{}\" already exists", entry.key)).at([entry.key.clone()]));
            }
        }
        Ok(map)
    }

    pub(super) fn absorb_rows(&mut self, other: Self) {
        for key in other.removed {
            if let Some(at) = self.added.iter().position(|entry| entry.key == key) {
                self.added.remove(at);
            } else {
                if !self.removed.contains(&key) {
                    self.removed.push(key);
                }
            }
        }
        self.added.extend(other.added);
    }

    pub(super) fn inverse_rows(&self, base: &semio_s_artifact_norm_iso16757_model::IdMap<semio_s_artifact_norm_iso16757_model::part_2::GeometryObject>) -> Self {
        Self {
            removed: self.added.iter().map(|entry| entry.key.clone()).collect(),
            added: self.removed.iter().filter_map(|key| base.get(key).map(|value| Iso16757GeometryObjectsEntry { key: key.clone(), value: value.clone() })).collect(),
        }
    }

}

/// 📌️ A `selection.constraints` row inserted at final position `index`.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct Iso16757SelectionConstraintsInserted {
    pub index: usize,
    pub row: semio_s_artifact_norm_iso16757_model::part_1::SelectionConstraint,
}

/// 🆔️ Binds a removal to the identity at its expected position.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "Self::admit", validate_controlled = "Self::admit_controlled")]
pub struct Iso16757SelectionConstraintsRemoved {
    pub index: usize,
    pub expected_id: String,
}

/// 🆔️ Refuses the empty identity the schema's `minLength` refuses.
pub fn admit_expected_id(id: &str) -> Result<(), semio_framework_value::ValueError> {
    if id.is_empty() { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "the expected identifier is empty")) } else { Ok(()) }
}

impl Iso16757SelectionConstraintsRemoved {
    fn admit(&self) -> Result<(), semio_framework_value::ValueError> { admit_expected_id(&self.expected_id) }

    fn admit_controlled(&self, control: &mut semio_framework_value::native_decoding::NativeDecodeControl<'_>) -> Result<(), semio_framework_value::ValueError> {
        control.step()?;
        self.admit()
    }
}

/// 🔁️ An insertion or a removal against the state left by previous steps.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct Iso16757SelectionConstraintsStep {
    pub inserted: Option<Iso16757SelectionConstraintsInserted>,
    pub removed: Option<Iso16757SelectionConstraintsRemoved>,
}

/// 📚️ Ordered selection edits retain their admission checks when composed.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757SelectionConstraintsRows {
    pub steps: Vec<Iso16757SelectionConstraintsStep>,
}

type SelectionRow = semio_s_artifact_norm_iso16757_model::part_1::SelectionConstraint;

impl Iso16757SelectionConstraintsStep {
    pub fn insert(index: usize, row: SelectionRow) -> Self {
        Self { inserted: Some(Iso16757SelectionConstraintsInserted { index, row }), removed: None }
    }

    pub fn remove(index: usize, expected_id: String) -> Self {
        Self { inserted: None, removed: Some(Iso16757SelectionConstraintsRemoved { index, expected_id }) }
    }

    fn apply(&self, rows: &mut Vec<SelectionRow>) -> Result<Option<SelectionRow>, protocol::MutationApplyError> {
        match (&self.inserted, &self.removed) {
            (Some(inserted), None) => {
                if inserted.index > rows.len() {
                    return Err(protocol::MutationApplyError::new("mutation.apply.invalid-add-index", "Selection condition position is out of range.").at([inserted.index.to_string()]));
                }
                if inserted.row.id.is_empty() || rows.iter().any(|row| row.id == inserted.row.id) {
                    return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-id", "Selection condition requires a new nonempty identity.").at([inserted.row.id.clone()]));
                }
                rows.insert(inserted.index, inserted.row.clone());
                Ok(None)
            }
            (None, Some(removed)) => {
                if removed.expected_id.is_empty() || rows.get(removed.index).is_none_or(|row| row.id != removed.expected_id)
                    || rows.iter().filter(|row| row.id == removed.expected_id).take(2).count() != 1
                {
                    return Err(protocol::MutationApplyError::new("mutation.apply.stale-target", "Selection condition identity has changed.").at([removed.expected_id.clone()]));
                }
                Ok(Some(rows.remove(removed.index)))
            }
            _ => Err(protocol::MutationApplyError::new("mutation.apply.invalid-step", "A selection condition step requires exactly one edit.")),
        }
    }
}

impl Iso16757SelectionConstraintsRows {
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub(super) fn apply_rows(&self, base: &[SelectionRow]) -> Result<Vec<SelectionRow>, protocol::MutationApplyError> {
        let mut rows = base.to_vec();
        for step in &self.steps {
            step.apply(&mut rows)?;
        }
        Ok(rows)
    }

    pub(super) fn inverse_rows(&self, base: &[SelectionRow]) -> Self {
        let mut rows = base.to_vec();
        let mut steps = Vec::with_capacity(self.steps.len());
        for step in &self.steps {
            let Ok(removed_row) = step.apply(&mut rows) else { return self.clone(); };
            if let Some(inserted) = &step.inserted {
                steps.push(Iso16757SelectionConstraintsStep::remove(inserted.index, inserted.row.id.clone()));
            } else if let (Some(removed), Some(row)) = (&step.removed, removed_row) {
                steps.push(Iso16757SelectionConstraintsStep::insert(removed.index, row));
            }
        }
        steps.reverse();
        Self { steps }
    }

    pub(super) fn absorb_rows(&mut self, other: Self) {
        self.steps.extend(other.steps);
    }
}

/// 🔑️ A `part_number_inputs` entry: its map key and value.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct Iso16757PartNumberInputsEntry {
    pub key: String,
    pub value: semio_s_artifact_norm_iso16757_model::CatalogueValue,
}

/// 🔺️ Keyed diff of the `part_number_inputs` map: added entries, removed keys and modified values.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757PartNumberInputsRows {
    pub added: Vec<Iso16757PartNumberInputsEntry>,
    pub removed: Vec<String>,
    pub modified: Vec<Iso16757PartNumberInputsEntry>,
}

impl Iso16757PartNumberInputsRows {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.modified.is_empty()
    }

    pub(super) fn apply_rows(&self, base: &semio_s_artifact_norm_iso16757_model::IdMap<semio_s_artifact_norm_iso16757_model::CatalogueValue>) -> Result<semio_s_artifact_norm_iso16757_model::IdMap<semio_s_artifact_norm_iso16757_model::CatalogueValue>, protocol::MutationApplyError> {
        let mut map = base.clone();
        for key in &self.removed {
            map.cold_remove(key).ok_or_else(|| missing_target(format!("removed entry \"{key}\"")).at([key.clone()]))?;
        }
        for entry in &self.modified {
            let value = map.get_mut(&entry.key).ok_or_else(|| missing_target(format!("modified entry \"{}\"", entry.key)).at([entry.key.clone()]))?;
            *value = entry.value.clone();
        }
        for entry in &self.added {
            if map.cold_insert(entry.key.clone(), entry.value.clone()).is_some() {
                return Err(protocol::MutationApplyError::new("mutation.apply.duplicate-id", format!("entry \"{}\" already exists", entry.key)).at([entry.key.clone()]));
            }
        }
        Ok(map)
    }

    pub(super) fn absorb_rows(&mut self, other: Self) {
        for key in other.removed {
            if let Some(at) = self.added.iter().position(|entry| entry.key == key) {
                self.added.remove(at);
            } else {
                self.modified.retain(|entry| entry.key != key);
                if !self.removed.contains(&key) {
                    self.removed.push(key);
                }
            }
        }
        self.added.extend(other.added);
        for entry in other.modified {
            if let Some(at) = self.added.iter().position(|added| added.key == entry.key) {
                self.added[at].value = entry.value;
            } else if let Some(existing) = self.modified.iter_mut().find(|existing| existing.key == entry.key) {
                existing.value = entry.value;
            } else {
                self.modified.push(entry);
            }
        }
    }

    pub(super) fn inverse_rows(&self, base: &semio_s_artifact_norm_iso16757_model::IdMap<semio_s_artifact_norm_iso16757_model::CatalogueValue>) -> Self {
        Self {
            removed: self.added.iter().map(|entry| entry.key.clone()).collect(),
            added: self.removed.iter().filter_map(|key| base.get(key).map(|value| Iso16757PartNumberInputsEntry { key: key.clone(), value: value.clone() })).collect(),
            modified: self.modified.iter().filter_map(|entry| base.get(&entry.key).map(|value| Iso16757PartNumberInputsEntry { key: entry.key.clone(), value: value.clone() })).collect(),
        }
    }

}

/// 🩹️ Sparse per-field patch of the `script_limits` section.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757ScriptLimitsPatch {
    pub max_steps: Option<u32>,
    pub max_recursion: Option<u32>,
    pub timeout_ms: Option<u64>,
}

impl Iso16757ScriptLimitsPatch {
    pub(super) fn apply_to_row(&self, row: &mut semio_s_artifact_norm_iso16757_model::part_5::ScriptLimits) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.max_steps {
            row.max_steps = value.clone();
        }
        if let Some(value) = &self.max_recursion {
            row.max_recursion = value.clone();
        }
        if let Some(value) = &self.timeout_ms {
            row.timeout_ms = value.clone();
        }
        Ok(())
    }

    pub(super) fn merge(&mut self, other: Self) {
        if other.max_steps.is_some() {
            self.max_steps = other.max_steps;
        }
        if other.max_recursion.is_some() {
            self.max_recursion = other.max_recursion;
        }
        if other.timeout_ms.is_some() {
            self.timeout_ms = other.timeout_ms;
        }
    }

    pub(super) fn inverse_from_row(&self, row: &semio_s_artifact_norm_iso16757_model::part_5::ScriptLimits) -> Self {
        Self {
            max_steps: self.max_steps.as_ref().map(|_| row.max_steps.clone()),
            max_recursion: self.max_recursion.as_ref().map(|_| row.max_recursion.clone()),
            timeout_ms: self.timeout_ms.as_ref().map(|_| row.timeout_ms.clone()),
        }
    }
}

#[cfg(test)]
mod selection_id_tests {
    use super::*;
    use semio_s_artifact_norm_iso16757_model::{CatalogueValue, part_1::{ConstraintOperator, SelectionConstraint}};

    fn row(id: &str) -> SelectionConstraint {
        SelectionConstraint { id: id.into(), property_id: "prop-dn".into(), operator: ConstraintOperator::Equal, value: CatalogueValue::Decimal { value: 1.0 } }
    }

    #[test]
    fn selection_edit_sequence_agrees_with_neutral_cases_and_restores_accepted_bases() {
        #[derive(serde::Deserialize)]
        struct Vector {
            name: String,
            base: Vec<String>,
            steps: Vec<Iso16757SelectionConstraintsStep>,
            expected: Option<Vec<String>>,
        }
        let vectors: Vec<Vector> = serde_json::from_str(include_str!("../🧪️tests/🔬️unit/selection-sequence.json")).unwrap();
        for vector in vectors {
            let base: Vec<_> = vector.base.iter().map(|id| row(id)).collect();
            let delta = Iso16757SelectionConstraintsRows { steps: vector.steps };
            let result = delta.apply_rows(&base);
            assert_eq!(result.as_ref().ok().map(|rows| rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>()), vector.expected, "{}", vector.name);
            if let Ok(applied) = result {
                assert_eq!(delta.inverse_rows(&base).apply_rows(&applied).unwrap(), base, "{}", vector.name);
            }
            let mut composed = Iso16757SelectionConstraintsRows::default();
            for step in &delta.steps {
                composed.absorb_rows(Iso16757SelectionConstraintsRows { steps: vec![step.clone()] });
            }
            assert_eq!(composed, delta, "{}", vector.name);
        }
    }
}
