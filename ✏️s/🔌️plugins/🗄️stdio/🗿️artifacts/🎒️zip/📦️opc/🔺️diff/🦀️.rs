//! 🔺️ The sparse diff of an [`OpcPackage`] — shared by every OOXML artifact (`📜️docx`, `📽️pptx`, `📕️xlsx`) so that none of them re-derives it. Every keyed list of the
//! package is a positional list delta of the kernel (`protocol::list_delta`, wire shape from `stdio_list_delta!`): the `[Content_Types].xml` defaults and overrides, the parts,
//! and the relationship owners (each owner patch nesting the positional delta of its relationship list). A delta never carries an `order` key list; the comment is a
//! plain setter.
//!
//! The relationship owners are a sorted set, so an owner row's index is its sorted rank; a delta that would break the order is refused.

use super::{OpcContentTypes, OpcPackage, OpcPart, OpcRelationship, OpcRelationshipOwners, OpcTargetMode};
use semio_s_artifact_stdio_contract::kernel::list_delta::RowPatch;
use semio_s_artifact_stdio_contract::kernel::{ApplyCapability, MutationApplyError};
use semio_s_artifact_stdio_contract::list_delta::compose_optional;


//#region 🔖️Rows
/// 🏷️ One `[Content_Types].xml` entry as a list row: the extension (default) or part name (override) and its content type.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct OpcContentTypeRow {
    pub name: String,
    pub content_type: String,
}

/// 🗂️ One relationship owner as a list row: the owner part name (empty for the package root) and the relationships it owns.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct OpcOwnerRow {
    pub owner: String,
    pub relationships: Vec<OpcRelationship>,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn content_type_rows(entries: &[(String, String)]) -> Vec<OpcContentTypeRow> {
    entries.iter().map(|(name, content_type)| OpcContentTypeRow { name: name.clone(), content_type: content_type.clone() }).collect()
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn content_type_entries(rows: Vec<OpcContentTypeRow>) -> Vec<(String, String)> {
    rows.into_iter().map(|row| (row.name, row.content_type)).collect()
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn owner_rows(owners: &OpcRelationshipOwners) -> Vec<OpcOwnerRow> {
    owners.groups().map(|(owner, relationships)| OpcOwnerRow { owner: owner.clone(), relationships: relationships.clone() }).collect()
}
//#endregion 🔖️Rows

//#region 🔖️Patches
/// 🩹 The sparse patch of one `[Content_Types].xml` entry: the content type it is given.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct OpcContentTypePatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

/// 🩹 The sparse patch of one part: its content type and its bytes.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct OpcPartPatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<Vec<u8>>,
}

/// 🩹 The sparse patch of one relationship: its type, target and target mode.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct OpcRelationshipPatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub rel_type: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub target_mode: Option<OpcTargetMode>,
}

/// 🩹 The sparse patch of one relationship owner: the positional delta of its relationship list.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct OpcOwnerPatch {
    #[value(default)]
    pub relationships: OpcRelationshipsDelta,
}

impl RowPatch<OpcContentTypeRow> for OpcContentTypePatch {
    fn commit_into(&self, row: &mut OpcContentTypeRow, _capability: ApplyCapability) -> Result<(), MutationApplyError> {
        if let Some(content_type) = &self.content_type {
            row.content_type.clone_from(content_type);
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.content_type.is_some() {
            self.content_type = later.content_type;
        }
    }

    fn inverse(&self, row: &OpcContentTypeRow) -> Self {
        Self { content_type: self.content_type.as_ref().map(|_| row.content_type.clone()) }
    }

    fn is_empty(&self) -> bool {
        self.content_type.is_none()
    }
}

impl RowPatch<OpcPart> for OpcPartPatch {
    fn commit_into(&self, row: &mut OpcPart, _capability: ApplyCapability) -> Result<(), MutationApplyError> {
        if let Some(content_type) = &self.content_type {
            row.content_type.clone_from(content_type);
        }
        if let Some(bytes) = &self.bytes {
            row.bytes.clone_from(bytes);
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.content_type.is_some() {
            self.content_type = later.content_type;
        }
        if later.bytes.is_some() {
            self.bytes = later.bytes;
        }
    }

    fn inverse(&self, row: &OpcPart) -> Self {
        Self { content_type: self.content_type.as_ref().map(|_| row.content_type.clone()), bytes: self.bytes.as_ref().map(|_| row.bytes.clone()) }
    }

    fn is_empty(&self) -> bool {
        self.content_type.is_none() && self.bytes.is_none()
    }
}

impl RowPatch<OpcRelationship> for OpcRelationshipPatch {
    fn commit_into(&self, row: &mut OpcRelationship, _capability: ApplyCapability) -> Result<(), MutationApplyError> {
        if let Some(rel_type) = &self.rel_type {
            row.rel_type.clone_from(rel_type);
        }
        if let Some(target) = &self.target {
            row.target.clone_from(target);
        }
        if let Some(target_mode) = self.target_mode {
            row.target_mode = target_mode;
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.rel_type.is_some() {
            self.rel_type = later.rel_type;
        }
        if later.target.is_some() {
            self.target = later.target;
        }
        if later.target_mode.is_some() {
            self.target_mode = later.target_mode;
        }
    }

    fn inverse(&self, row: &OpcRelationship) -> Self {
        Self { rel_type: self.rel_type.as_ref().map(|_| row.rel_type.clone()), target: self.target.as_ref().map(|_| row.target.clone()), target_mode: self.target_mode.map(|_| row.target_mode) }
    }

    fn is_empty(&self) -> bool {
        self.rel_type.is_none() && self.target.is_none() && self.target_mode.is_none()
    }
}

impl RowPatch<OpcOwnerRow> for OpcOwnerPatch {
    fn commit_into(&self, row: &mut OpcOwnerRow, capability: ApplyCapability) -> Result<(), MutationApplyError> {
        row.relationships = self.relationships.commit_onto(&row.relationships, capability).map_err(|error| error.under(["relationships"]))?;
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        self.relationships.absorb(later.relationships);
    }

    fn inverse(&self, row: &OpcOwnerRow) -> Self {
        Self { relationships: self.relationships.inverse(&row.relationships) }
    }

    fn is_empty(&self) -> bool {
        self.relationships.is_empty()
    }
}
//#endregion 🔖️Patches

//#region 🔖️Deltas
semio_s_artifact_stdio_contract::stdio_list_delta! {
    /// 🪡️ The positional delta of a `[Content_Types].xml` entry list (defaults or overrides).
    pub OpcContentTypeEntriesDelta { removal: OpcContentTypeRemoval, insertion: OpcContentTypeInsertion, relocation: OpcContentTypeRelocation, modification: OpcContentTypeModification, row: OpcContentTypeRow, patch: OpcContentTypePatch, key: name }
}

semio_s_artifact_stdio_contract::stdio_list_delta! {
    /// 🪡️ The positional delta of the package's parts.
    pub OpcPartsDelta { removal: OpcPartRemoval, insertion: OpcPartInsertion, relocation: OpcPartRelocation, modification: OpcPartModification, row: OpcPart, patch: OpcPartPatch, key: path }
}

semio_s_artifact_stdio_contract::stdio_list_delta! {
    /// 🪡️ The positional delta of one owner's relationship list.
    pub OpcRelationshipsDelta { removal: OpcRelationshipRemoval, insertion: OpcRelationshipInsertion, relocation: OpcRelationshipRelocation, modification: OpcRelationshipModification, row: OpcRelationship, patch: OpcRelationshipPatch, key: id }
}

semio_s_artifact_stdio_contract::stdio_list_delta! {
    /// 🪡️ The positional delta of the relationship owners, in owner order.
    pub OpcOwnersDelta { removal: OpcOwnerRemoval, insertion: OpcOwnerInsertion, relocation: OpcOwnerRelocation, modification: OpcOwnerModification, row: OpcOwnerRow, patch: OpcOwnerPatch, key: owner }
}
//#endregion 🔖️Deltas

//#region 🔖️PackageDiff
/// 🔺️ The `[Content_Types].xml` part of an [`OpcDiff`]: the deltas of its two entry lists.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct OpcContentTypesDiff {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub defaults: Option<OpcContentTypeEntriesDelta>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub overrides: Option<OpcContentTypeEntriesDelta>,
}

/// 🔺️ The sparse diff of an [`OpcPackage`]: its archive comment, content types, parts and relationship owners.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct OpcDiff {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub content_types: Option<OpcContentTypesDiff>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub parts: Option<OpcPartsDelta>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub relationships: Option<OpcOwnersDelta>,
}

/// 📋 The content-type list targeted by a package edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpcContentTypeList {
    Defaults,
    Overrides,
}

/// 🪡 The original row of a single content-type list edit.
pub enum OpcContentTypeEdit<'a> {
    Insert(&'a OpcContentTypeInsertion),
    Remove(&'a OpcContentTypeRemoval),
    Move(&'a OpcContentTypeRelocation),
    Modify(&'a OpcContentTypeModification),
}

/// 🔁 A staged content-type list that can publish or restore its original storage.
pub struct OpcContentTypeChange {
    list: OpcContentTypeList,
    entries: Vec<(String, String)>,
}

impl OpcContentTypeChange {
    /// 🔄 Exchanges the selected list with its staged storage.
    pub fn swap(&mut self, types: &mut OpcContentTypes) {
        let entries = match self.list {
            OpcContentTypeList::Defaults => &mut types.defaults,
            OpcContentTypeList::Overrides => &mut types.overrides,
        };
        std::mem::swap(entries, &mut self.entries);
    }
}

impl OpcContentTypeEntriesDelta {
    fn single_edit(&self) -> Option<OpcContentTypeEdit<'_>> {
        Some(match (self.inserted.as_slice(), self.removed.as_slice(), self.moved.as_slice(), self.modified.as_slice()) {
            ([row], [], [], []) => OpcContentTypeEdit::Insert(row),
            ([], [row], [], []) => OpcContentTypeEdit::Remove(row),
            ([], [], [row], []) => OpcContentTypeEdit::Move(row),
            ([], [], [], [row]) if row.patch.content_type.is_some() => OpcContentTypeEdit::Modify(row),
            _ => return None,
        })
    }
}

impl OpcDiff {
    /// 🔎 Identifies a complete one-row content-type diff before validating it against a package.
    pub fn single_content_type_edit(&self) -> Option<(OpcContentTypeList, OpcContentTypeEdit<'_>)> {
        let (list, delta) = self.content_type_list()?;
        Some((list, delta.single_edit()?))
    }

    /// 📥 Stages one content-type list using the package's standard delta validation.
    pub fn stage_single_content_type_edit(&self, types: &OpcContentTypes, capability: ApplyCapability) -> Result<Option<OpcContentTypeChange>, MutationApplyError> {
        if self.single_content_type_edit().is_none() {
            return Ok(None);
        }
        let Some((list, delta)) = self.content_type_list() else { return Ok(None) };
        let (name, base) = match list {
            OpcContentTypeList::Defaults => ("defaults", &types.defaults),
            OpcContentTypeList::Overrides => ("overrides", &types.overrides),
        };
        let rows = delta.commit_onto(&content_type_rows(base), capability).map_err(|error| error.under(["contentTypes", name]))?;
        Ok(Some(OpcContentTypeChange { list, entries: content_type_entries(rows) }))
    }

    fn content_type_list(&self) -> Option<(OpcContentTypeList, &OpcContentTypeEntriesDelta)> {
        if self.comment.is_some() || self.parts.is_some() || self.relationships.is_some() {
            return None;
        }
        let types = self.content_types.as_ref()?;
        match (&types.defaults, &types.overrides) {
            (Some(delta), None) => Some((OpcContentTypeList::Defaults, delta)),
            (None, Some(delta)) => Some((OpcContentTypeList::Overrides, delta)),
            _ => None,
        }
    }
}

/// 🔗 One relationship-row edit inside an existing owner.
pub enum OpcRelationshipEdit<'a> {
    Insert(&'a OpcRelationshipInsertion),
    Remove(&'a OpcRelationshipRemoval),
    Move(&'a OpcRelationshipRelocation),
    Modify(&'a OpcRelationshipModification),
}

/// 🗂️ One structural edit to the package's sorted relationship owner list.
pub enum OpcRelationshipOwnerEdit<'a> {
    Insert(&'a OpcOwnerInsertion),
    Remove(&'a OpcOwnerRemoval),
}

/// 🧷 Holds both validated package lanes for one reversible swap.
pub struct OpcRelatedPartChange<'a> {
    content_type: OpcContentTypeChange,
    relationship: OpcRelationshipChange<'a>,
}

impl OpcRelatedPartChange<'_> {
    /// 🔃 Exchanges the relationship and override lists with their staged versions.
    pub fn swap(&mut self, package: &mut OpcPackage) -> Result<(), MutationApplyError> {
        self.relationship.swap(package)?;
        self.content_type.swap(&mut package.content_types);
        Ok(())
    }
}

/// 🔁 A validated relationship list and the owner's borrowed key for reversible publication.
pub struct OpcRelationshipChange<'a> {
    owner: &'a str,
    relationships: Vec<OpcRelationship>,
}

impl OpcRelationshipChange<'_> {
    /// 🔄 Exchanges only the selected owner's list with the staged list.
    pub fn swap(&mut self, package: &mut OpcPackage) -> Result<(), MutationApplyError> {
        let target = package.relationships.relationships_mut(self.owner).ok_or_else(|| {
            MutationApplyError::new("mutation.apply.missing-target", "relationship owner is missing at publication")
                .at(["relationships", "modified", "0"])
        })?;
        std::mem::swap(target, &mut self.relationships);
        Ok(())
    }
}

impl OpcRelationshipsDelta {
    fn single_edit(&self) -> Option<OpcRelationshipEdit<'_>> {
        Some(match (self.inserted.as_slice(), self.removed.as_slice(), self.moved.as_slice(), self.modified.as_slice()) {
            ([row], [], [], []) => OpcRelationshipEdit::Insert(row),
            ([], [row], [], []) => OpcRelationshipEdit::Remove(row),
            ([], [], [row], []) => OpcRelationshipEdit::Move(row),
            ([], [], [], [row]) if !row.patch.is_empty() => OpcRelationshipEdit::Modify(row),
            _ => return None,
        })
    }
}

impl OpcOwnersDelta {
    fn single_existing_owner(&self) -> Option<&OpcOwnerModification> {
        match (self.inserted.as_slice(), self.removed.as_slice(), self.moved.as_slice(), self.modified.as_slice()) {
            ([], [], [], [owner]) => Some(owner),
            _ => None,
        }
    }
}

impl OpcDiff {
    /// 🔎 Identifies a pure, single relationship-row edit in an existing owner.
    pub fn single_relationship_edit(&self) -> Option<(&str, OpcRelationshipEdit<'_>)> {
        let owner = self.existing_relationship_edit()?;
        Some((&owner.id, owner.patch.relationships.single_edit()?))
    }

    /// 📦 Borrows the two OPC insertions for a new related part with an override.
    pub fn related_part_insertions(&self) -> Option<(&str, &OpcRelationshipInsertion, &OpcContentTypeInsertion)> {
        let (owner, overrides) = self.related_part_lanes()?;
        let OpcContentTypeEdit::Insert(override_entry) = overrides.single_edit()? else { return None };
        let OpcRelationshipEdit::Insert(relationship) = owner.patch.relationships.single_edit()? else { return None };
        Some((owner.id.as_str(), relationship, override_entry))
    }

    /// 🧹 Identifies a related part's override and relationship removals.
    pub fn related_part_removals(&self) -> Option<(&str, &OpcRelationshipRemoval, &OpcContentTypeRemoval)> {
        let (owner, overrides) = self.related_part_lanes()?;
        let OpcContentTypeEdit::Remove(override_entry) = overrides.single_edit()? else { return None };
        let OpcRelationshipEdit::Remove(relationship) = owner.patch.relationships.single_edit()? else { return None };
        Some((owner.id.as_str(), relationship, override_entry))
    }

    fn related_part_lanes(&self) -> Option<(&OpcOwnerModification, &OpcContentTypeEntriesDelta)> {
        let OpcDiff { comment: None, parts: None, content_types: Some(types), relationships: Some(owners) } = self else { return None };
        let OpcContentTypesDiff { defaults: None, overrides: Some(overrides) } = types else { return None };
        Some((owners.single_existing_owner()?, overrides))
    }

    /// 🔍 Identifies a pure, single relationship owner insertion or removal.
    pub fn single_relationship_owner_edit(&self) -> Option<OpcRelationshipOwnerEdit<'_>> {
        let owners = self.relationship_owner_delta()?;
        match (&owners.inserted[..], &owners.removed[..], &owners.moved[..], &owners.modified[..]) {
            ([owner], [], [], []) => Some(OpcRelationshipOwnerEdit::Insert(owner)),
            ([], [owner], [], []) => Some(OpcRelationshipOwnerEdit::Remove(owner)),
            _ => None,
        }
    }

    /// 📥 Stages a pure existing-owner patch using the standard relationship delta validator.
    pub fn stage_existing_relationship_edit(&self, package: &OpcPackage, capability: ApplyCapability) -> Result<Option<OpcRelationshipChange<'_>>, MutationApplyError> {
        let Some(owner) = self.existing_relationship_edit() else { return Ok(None); };
        let Some(base) = package.relationships.relationships(&owner.id) else { return Ok(None); };
        let relationships = owner.patch.relationships.commit_onto(base, capability)
            .map_err(|error| error.under(["relationships", "modified", "0", "relationships"]))?;
        Ok(Some(OpcRelationshipChange { owner: &owner.id, relationships }))
    }

    /// 🧺 Stages a related part's override and existing-owner relationship together.
    pub fn stage_related_part_change(&self, package: &OpcPackage, capability: ApplyCapability) -> Result<Option<OpcRelatedPartChange<'_>>, MutationApplyError> {
        let Some((owner, overrides)) = self.related_part_lanes() else { return Ok(None); };
        let related = (overrides.single_edit(), owner.patch.relationships.single_edit());
        if !matches!(related,
            (Some(OpcContentTypeEdit::Insert(_)), Some(OpcRelationshipEdit::Insert(_)))
                | (Some(OpcContentTypeEdit::Remove(_)), Some(OpcRelationshipEdit::Remove(_)))
        ) {
            return Ok(None);
        }
        let Some(base_relationships) = package.relationships.relationships(&owner.id) else { return Ok(None); };
        let rows = overrides.commit_onto(&content_type_rows(&package.content_types.overrides), capability)
            .map_err(|error| error.under(["contentTypes", "overrides"]))?;
        let relationships = owner.patch.relationships.commit_onto(base_relationships, capability)
            .map_err(|error| error.under(["relationships", "modified", "0", "relationships"]))?;
        Ok(Some(OpcRelatedPartChange {
            content_type: OpcContentTypeChange { list: OpcContentTypeList::Overrides, entries: content_type_entries(rows) },
            relationship: OpcRelationshipChange { owner: &owner.id, relationships },
        }))
    }

    /// 🗂️ Stages an owners-list edit independently of the rest of the package.
    pub fn stage_relationship_owners(&self, package: &OpcPackage, capability: ApplyCapability) -> Result<Option<OpcRelationshipOwners>, MutationApplyError> {
        self.relationship_owner_delta().map(|delta| apply_relationship_owners(delta, &package.relationships, capability)).transpose()
    }

    fn relationship_owner_delta(&self) -> Option<&OpcOwnersDelta> {
        if self.comment.is_some() || self.content_types.is_some() || self.parts.is_some() { return None; }
        self.relationships.as_ref()
    }

    fn existing_relationship_edit(&self) -> Option<&OpcOwnerModification> {
        self.relationship_owner_delta()?.single_existing_owner()
    }
}

fn apply_relationship_owners(delta: &OpcOwnersDelta, base: &OpcRelationshipOwners, capability: ApplyCapability) -> Result<OpcRelationshipOwners, MutationApplyError> {
    let rows = delta.commit_onto(&owner_rows(base), capability).map_err(|error| error.under(["relationships"]))?;
    if rows.windows(2).any(|pair| pair[0].owner >= pair[1].owner) {
        return Err(MutationApplyError::new("mutation.apply.invalid-order", "relationship owners are not in ascending owner order").at(["relationships"]));
    }
    let mut owners = OpcRelationshipOwners::new();
    for row in rows { owners.replace_owner(row.owner, row.relationships); }
    Ok(owners)
}

impl OpcDiff {
    /// ✍️ Writes the diff into `package`; reached only from an artifact diff's own `apply`, under the central applier's capability.
    pub fn commit_into(&self, package: &mut OpcPackage, capability: ApplyCapability) -> Result<(), MutationApplyError> {
        if let Some(types) = &self.content_types {
            if let Some(delta) = &types.defaults {
                let rows = delta.commit_onto(&content_type_rows(&package.content_types.defaults), capability).map_err(|error| error.under(["contentTypes", "defaults"]))?;
                package.content_types.defaults = content_type_entries(rows);
            }
            if let Some(delta) = &types.overrides {
                let rows = delta.commit_onto(&content_type_rows(&package.content_types.overrides), capability).map_err(|error| error.under(["contentTypes", "overrides"]))?;
                package.content_types.overrides = content_type_entries(rows);
            }
        }
        if let Some(delta) = &self.parts {
            package.parts = delta.commit_onto(&package.parts, capability).map_err(|error| error.under(["parts"]))?;
        }
        if let Some(delta) = &self.relationships {
            package.relationships = apply_relationship_owners(delta, &package.relationships, capability)?;
        }
        if let Some(comment) = &self.comment {
            package.comment.clone_from(comment);
        }
        Ok(())
    }

    /// 🔁️ The diff that, written after `self`, restores `base`: every delta rewinds from the base rows, the comment from the base comment.
    pub fn rewind(&self, base: &OpcPackage) -> Self {
        Self {
            comment: self.comment.as_ref().map(|_| base.comment.clone()),
            content_types: self.content_types.as_ref().map(|types| OpcContentTypesDiff {
                defaults: types.defaults.as_ref().map(|delta| delta.inverse(&content_type_rows(&base.content_types.defaults))),
                overrides: types.overrides.as_ref().map(|delta| delta.inverse(&content_type_rows(&base.content_types.overrides))),
            }),
            parts: self.parts.as_ref().map(|delta| delta.inverse(&base.parts)),
            relationships: self.relationships.as_ref().map(|delta| delta.inverse(&owner_rows(&base.relationships))),
        }
    }

    /// ➕️ Composes `self` (base→mid) with `later` (mid→after) into base→after, in place.
    pub fn absorb(&mut self, later: Self) {
        if later.comment.is_some() {
            self.comment = later.comment;
        }
        self.content_types = match (self.content_types.take(), later.content_types) {
            (None, value) | (value, None) => value,
            (Some(left), Some(right)) => Some(OpcContentTypesDiff { defaults: compose_optional(left.defaults, right.defaults), overrides: compose_optional(left.overrides, right.overrides) }),
        };
        self.parts = compose_optional(self.parts.take(), later.parts);
        self.relationships = compose_optional(self.relationships.take(), later.relationships);
    }
}
//#endregion 🔖️PackageDiff

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
