//! 🎟️ Incremental validation of a represented mesh against the exact admitted base.

use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use super::mutation::ChangeObjectMesh;

#[derive(Clone, Copy, Default)]
enum Stage { #[default] Objects, Kinds, Rows, Url, Complete }

/// 🎟️ Incremental equality state. The caller must retain the same immutable snapshot and mutation across every step; the result alone grants no publication authority.
#[derive(Default)]
pub struct RepresentationValidation {
    stage: Stage,
    row: usize,
    byte: usize,
    candidate: Option<usize>,
    object: Option<usize>,
    kind: Option<usize>,
    representation: Option<usize>,
}

fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "Puzzle3D represented mesh does not match one unique catalog representation")
}

impl RepresentationValidation {
    fn compare(&mut self, left: &str, right: &str) -> Option<bool> {
        if left.len() != right.len() { self.byte = 0; return Some(false); }
        if self.byte == left.len() { self.byte = 0; return Some(true); }
        let same = left.as_bytes()[self.byte] == right.as_bytes()[self.byte];
        self.byte += 1;
        if !same || self.byte == left.len() { self.byte = 0; Some(same) } else { None }
    }

    fn record(&mut self, same: Option<bool>) -> Result<(), ValueError> {
        if let Some(same) = same {
            if same && self.candidate.replace(self.row).is_some() { return Err(invalid()); }
            self.row += 1;
        }
        Ok(())
    }

    /// 🧮️ Advances at most one byte comparison or one metadata transition against the caller's retained inputs.
    pub fn step(&mut self, snapshot: &Puzzle3dSnapshot, mutation: &ChangeObjectMesh) -> Result<bool, ValueError> {
        let Some(requested) = mutation.new_representation_id.as_deref() else { return Ok(true) };
        if requested.is_empty() || mutation.id.is_empty() || mutation.new_mesh_url.as_deref().is_none_or(str::is_empty) { return Err(invalid()); }
        match self.stage {
            Stage::Objects => {
                let Some(object) = snapshot.objects.get(self.row) else {
                    self.object = Some(self.candidate.take().ok_or_else(invalid)?);
                    self.row = 0; self.stage = Stage::Kinds; return Ok(false);
                };
                let same = self.compare(&object.id, &mutation.id);
                self.record(same)?;
            }
            Stage::Kinds => {
                let object = snapshot.objects.get(self.object.ok_or_else(invalid)?).ok_or_else(invalid)?;
                let wanted = object.object_kind.as_deref().filter(|value| !value.is_empty()).ok_or_else(invalid)?;
                let catalogs = snapshot.meta.kind_catalogs.as_ref().ok_or_else(invalid)?;
                let Some(kind) = catalogs.objects.get(self.row) else {
                    self.kind = Some(self.candidate.take().ok_or_else(invalid)?);
                    self.row = 0; self.stage = Stage::Rows; return Ok(false);
                };
                let same = self.compare(&kind.id, wanted);
                self.record(same)?;
            }
            Stage::Rows => {
                let catalogs = snapshot.meta.kind_catalogs.as_ref().ok_or_else(invalid)?;
                let kind = catalogs.objects.get(self.kind.ok_or_else(invalid)?).ok_or_else(invalid)?;
                let Some(representation) = kind.representations.get(self.row) else {
                    self.representation = Some(self.candidate.take().ok_or_else(invalid)?);
                    self.row = 0; self.stage = Stage::Url; return Ok(false);
                };
                let same = self.compare(&representation.id, requested);
                self.record(same)?;
            }
            Stage::Url => {
                let catalogs = snapshot.meta.kind_catalogs.as_ref().ok_or_else(invalid)?;
                let kind = catalogs.objects.get(self.kind.ok_or_else(invalid)?).ok_or_else(invalid)?;
                let representation = kind.representations.get(self.representation.ok_or_else(invalid)?).ok_or_else(invalid)?;
                let wanted = mutation.new_mesh_url.as_deref().ok_or_else(invalid)?;
                match self.compare(&representation.url, wanted) {
                    Some(true) => { self.stage = Stage::Complete; return Ok(true); }
                    Some(false) => return Err(invalid()),
                    None => {}
                }
            }
            Stage::Complete => return Ok(true),
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_puzzle_3d_model::{Puzzle3dCatalogObjectKind, Puzzle3dKindCatalogs, Puzzle3dObject, Puzzle3dRepresentation};

    fn snapshot() -> Puzzle3dSnapshot {
        let mut document = Puzzle3dSnapshot::default();
        document.objects.push(Puzzle3dObject { id: "placed".into(), label: None, object_kind: Some("beam".into()), anchor: Default::default(), origin: [0.0; 3], orientation: None, scale: None, mesh_url: None, representation_id: None, vortices: Vec::new(), hidden: false, locked: false });
        let kind = Puzzle3dCatalogObjectKind { id: "beam".into(), name: String::new(), label: String::new(), description: String::new(), icon: String::new(), image: String::new(), unit: String::new(), variant: None, is_abstract: false, base_kinds: Vec::new(), representations: vec![Puzzle3dRepresentation { id: "wire".into(), url: "bytes://wire".into(), ..Default::default() }, Puzzle3dRepresentation { id: "wire-alt".into(), url: "bytes://wire".into(), ..Default::default() }], vortices: Vec::new(), attributes: Vec::new(), authors: Vec::new() };
        document.meta.kind_catalogs = Some(Puzzle3dKindCatalogs { objects: vec![kind], ..Default::default() });
        document
    }

    fn admits(document: &Puzzle3dSnapshot, mutation: &ChangeObjectMesh) -> bool {
        let mut cursor = RepresentationValidation::default();
        for _ in 0..4096 { match cursor.step(document, mutation) { Ok(true) => return true, Ok(false) => {}, Err(_) => return false } }
        panic!("representation validation did not finish")
    }

    #[test]
    fn exact_id_and_url_are_checked_with_duplicates_and_overrides() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/representation-choice.json")).unwrap();
        let mut document = snapshot();
        let mut mutation = ChangeObjectMesh { id: "placed".into(), new_mesh_url: Some(fixture["persistence"]["choose"]["meshUrl"].as_str().unwrap().into()), new_representation_id: Some(fixture["persistence"]["choose"]["representationId"].as_str().unwrap().into()) };
        assert!(admits(&document, &mutation));
        mutation.new_mesh_url = Some("bytes://wrong".into()); assert!(!admits(&document, &mutation));
        mutation.new_mesh_url = Some("bytes://wire".into()); mutation.id = "stale".into(); assert!(!admits(&document, &mutation));
        mutation.id = "placed".into();
        let row = document.meta.kind_catalogs.as_ref().unwrap().objects[0].representations[1].clone();
        document.meta.kind_catalogs.as_mut().unwrap().objects[0].representations.push(row); assert!(!admits(&document, &mutation));
        mutation.new_representation_id = None; mutation.new_mesh_url = Some("mesh://independent".into()); assert!(admits(&document, &mutation));
    }
    #[test]
    fn neutral_admission_cases_match_incremental_validation() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/representation-choice.json")).unwrap();
        for case in fixture["admissionCases"].as_array().unwrap() {
            let mut document = snapshot();
            match case["duplicate"].as_str() {
                Some("object") => { let object = document.objects[0].clone(); document.objects.push(object); }
                Some("kind") => { let catalogs = document.meta.kind_catalogs.as_mut().unwrap(); let kind = catalogs.objects[0].clone(); catalogs.objects.push(kind); }
                Some("representation") => { let rows = &mut document.meta.kind_catalogs.as_mut().unwrap().objects[0].representations; let row = rows.iter().find(|row| Some(row.id.as_str()) == case["id"].as_str()).unwrap().clone(); rows.push(row); }
                _ => {}
            }
            let mutation = ChangeObjectMesh { id: case["object"].as_str().unwrap().into(), new_mesh_url: Some(case["url"].as_str().unwrap().into()), new_representation_id: case["id"].as_str().map(str::to_owned) };
            assert_eq!(admits(&document, &mutation), case["expected"].as_bool().unwrap(), "{case}");
        }
    }

    #[test]
    fn long_identity_advances_incrementally_and_cancellation_keeps_inputs() {
        let mut document = snapshot();
        let long = "x".repeat(257);
        document.objects[0].id = long.clone();
        let mutation = ChangeObjectMesh { id: long, new_mesh_url: Some("bytes://wire".into()), new_representation_id: Some("wire".into()) };
        let original = document.clone();
        let original_mutation = mutation.clone();
        let mut cursor = RepresentationValidation::default();
        for _ in 0..64 { assert!(!cursor.step(&document, &mutation).unwrap()); }
        drop(cursor);
        assert_eq!(document, original);
        assert_eq!(mutation, original_mutation);
        assert!(admits(&document, &mutation));
    }

}
