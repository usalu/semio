//! 🔺️ `Nest3dDiff`, a sparse id-keyed delta: removed keys, added rows at their canonical position and replaced rows.

use crate::schema::snapshot::{validate_waiting_reservations, Container3d, ContainerMetadata3d, Nest3dSnapshot, Obstacle, Part3d, PartMetadata3d, Placement3d, PlacementKey};
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_kernel::list_delta::{Keyed, RowPatch};

#[path = "⚙️rules/🦀️.rs"]
mod rules;
pub use rules::{Rules3dEdit, Rules3dPatch};

macro_rules! row_patch {
    ($($name:ident for $row:ty),*) => {$(
        /// 🩹 Replaces one row in place.
        #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
        #[value(rename_all = "camelCase", default)]
        pub struct $name {
            pub row: Option<$row>,
        }

        impl RowPatch<$row> for $name {
            fn commit_into(&self, row: &mut $row, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
                if let Some(value) = &self.row {
                    row.clone_from(value);
                }
                Ok(())
            }
            fn inverse(&self, row: &$row) -> Self {
                Self { row: self.row.as_ref().map(|_| row.clone()) }
            }
            fn absorb(&mut self, later: Self) {
                if later.row.is_some() {
                    self.row = later.row;
                }
            }
            fn is_empty(&self) -> bool {
                self.row.is_none()
            }
        }
    )*};
}

row_patch!(Nest3dPlacementPatch for Placement3d, Nest3dReservationPatch for PlacementKey);

/// 🔢️ Replaces part geometry, metadata or quantity independently.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest3dPartPatch {
    #[value(skip_serializing_if = "Option::is_none")]
    pub row: Option<Part3d>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub shape: Option<crate::schema::snapshot::Shape3d>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<PartMetadata3d>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<u32>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub preserve_quantity: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub preserve_metadata: Option<bool>,
}
impl RowPatch<Part3d> for Nest3dPartPatch {
    fn commit_into(&self, row: &mut Part3d, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        let quantity = row.quantity;
        let metadata = (self.row.is_some() && self.preserve_metadata == Some(true)).then(|| row.metadata());
        if let Some(value) = &self.row { row.clone_from(value); if self.preserve_quantity == Some(true) { row.quantity = quantity; } }
        if let Some(shape) = &self.shape { row.shape.clone_from(shape); }
        if let Some(metadata) = metadata.as_ref() { metadata.apply_to(row); }
        if let Some(metadata) = &self.metadata { metadata.apply_to(row); }
        if let Some(quantity) = self.quantity { row.quantity = quantity; }
        Ok(())
    }
    fn inverse(&self, row: &Part3d) -> Self {
        if self.row.is_some() { Self { row: Some(row.clone()), shape: None, metadata: None, quantity: None, preserve_quantity: (self.preserve_quantity == Some(true) && self.quantity.is_none()).then_some(true), preserve_metadata: (self.preserve_metadata == Some(true) && self.metadata.is_none()).then_some(true) } }
        else { Self { row: None, shape: self.shape.as_ref().map(|_| row.shape.clone()), metadata: self.metadata.as_ref().map(|_| row.metadata()), quantity: self.quantity.map(|_| row.quantity), preserve_quantity: None, preserve_metadata: None } }
    }
    fn absorb(&mut self, later: Self) {
        if let Some(row) = later.row {
            let quantity = if later.preserve_quantity == Some(true) { self.quantity.or_else(|| self.row.as_ref().filter(|_| self.preserve_quantity != Some(true)).map(|row| row.quantity)) } else { None };
            let metadata = if later.preserve_metadata == Some(true) { self.metadata.clone().or_else(|| self.row.as_ref().filter(|_| self.preserve_metadata != Some(true)).map(|row| row.metadata())) } else { None };
            self.row = Some(row); self.shape = None; self.quantity = quantity; self.metadata = metadata;
            self.preserve_quantity = later.preserve_quantity; self.preserve_metadata = later.preserve_metadata;
        }
        if later.shape.is_some() { self.shape = later.shape; }
        if later.metadata.is_some() { self.metadata = later.metadata; }
        if later.quantity.is_some() { self.quantity = later.quantity; }
    }
    fn is_empty(&self) -> bool { self.row.is_none() && self.shape.is_none() && self.metadata.is_none() && self.quantity.is_none() }
}

/// 🚧️ Adds, changes, or removes one obstacle without replacing its container.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Nest3dObstaclePatch {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub replacement: Option<Obstacle>,
}

impl Nest3dObstaclePatch {
    /// 🔨️ Applies the sparse edit to an ordered obstacle list.
    pub fn apply(&self, obstacles: &mut Vec<Obstacle>) -> Result<(), protocol::MutationApplyError> {
        if self.id.is_empty() || self.replacement.as_ref().is_some_and(|row| row.id != self.id || !row.is_valid()) {
            return Err(protocol::MutationApplyError::new("mutation.apply.obstacle-geometry", "obstacle geometry or identifier is invalid"));
        }
        let current = obstacles.iter().position(|row| row.id == self.id);
        match (current, &self.replacement, &self.before) {
            (Some(index), Some(row), None) => obstacles[index].clone_from(row),
            (Some(index), None, None) => { obstacles.remove(index); }
            (None, Some(row), None) => obstacles.push(row.clone()),
            (None, Some(row), Some(before)) => {
                let index = obstacles.iter().position(|existing| existing.id == *before)
                    .ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.obstacle-order", "obstacle insertion anchor is missing"))?;
                obstacles.insert(index, row.clone());
            }
            _ => return Err(protocol::MutationApplyError::new("mutation.apply.obstacle-state", "obstacle edit no longer matches")),
        }
        Ok(())
    }

    /// ↩️ Restores the previous obstacle and its insertion position.
    pub fn inverse(&self, obstacles: &[Obstacle]) -> Self {
        let mut rows = obstacles.iter();
        let replacement = rows.find(|row| row.id == self.id).cloned();
        let before = if self.replacement.is_none() && replacement.is_some() {
            rows.next().map(|row| row.id.clone())
        } else {
            None
        };
        Self { id: self.id.clone(), before, replacement }
    }
}

/// 📏️ Replaces container fields or changes its inline mesh scale and quantity.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest3dContainerPatch {
    #[value(skip_serializing_if = "Option::is_none")]
    pub row: Option<Container3d>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub shape: Option<crate::schema::snapshot::ContainerShape3d>,
    #[value(skip_serializing_if = "Vec::is_empty")]
    pub obstacles: Vec<Nest3dObstaclePatch>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<ContainerMetadata3d>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub mesh_scale: Option<[f64; 3]>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<u32>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub preserve_quantity: Option<bool>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub preserve_metadata: Option<bool>,
}
impl RowPatch<Container3d> for Nest3dContainerPatch {
    fn commit_into(&self, row: &mut Container3d, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        let shape = self.shape.as_ref().unwrap_or(&self.row.as_ref().unwrap_or(&*row).shape);
        if self.mesh_scale.is_some() && !matches!(shape, crate::schema::snapshot::ContainerShape3d::Mesh { .. } | crate::schema::snapshot::ContainerShape3d::MeshChild { .. }) {
            return Err(protocol::MutationApplyError::new("mutation.apply.shape-mismatch", "container is not a mesh"));
        }
        let quantity = row.quantity;
        let metadata = (self.row.is_some() && self.preserve_metadata == Some(true)).then(|| row.metadata());
        if let Some(value) = &self.row { row.clone_from(value); if self.preserve_quantity == Some(true) { row.quantity = quantity; } }
        if let Some(shape) = &self.shape { row.shape.clone_from(shape); }
        if let Some(metadata) = metadata.as_ref() { metadata.apply_to(row); }
        if let Some(metadata) = &self.metadata { metadata.apply_to(row); }
        if let (Some(scale), crate::schema::snapshot::ContainerShape3d::Mesh { scale: current, .. } | crate::schema::snapshot::ContainerShape3d::MeshChild { scale: current, .. }) = (self.mesh_scale, &mut row.shape) { *current = scale; }
        if let Some(quantity) = self.quantity { row.quantity = quantity; }
        for obstacle in &self.obstacles { obstacle.apply(&mut row.obstacles)?; }
        Ok(())
    }
    fn inverse(&self, row: &Container3d) -> Self {
        if self.row.is_some() { return Self { row: Some(row.clone()), shape: None, obstacles: Vec::new(), metadata: None, mesh_scale: None, quantity: None, preserve_quantity: (self.preserve_quantity == Some(true) && self.quantity.is_none()).then_some(true), preserve_metadata: (self.preserve_metadata == Some(true) && self.metadata.is_none()).then_some(true) }; }
        let mesh_scale = match (&row.shape, self.mesh_scale.filter(|_| self.shape.is_none())) { (crate::schema::snapshot::ContainerShape3d::Mesh { scale, .. } | crate::schema::snapshot::ContainerShape3d::MeshChild { scale, .. }, Some(_)) => Some(*scale), _ => None };
        let mut inverses = Vec::new();
        if !self.obstacles.is_empty() {
            let mut rows = row.obstacles.clone();
            for obstacle in &self.obstacles {
                let inverse = obstacle.inverse(&rows);
                if obstacle.apply(&mut rows).is_ok() { inverses.push(inverse); }
            }
            inverses.reverse();
        }
        Self { row: None, shape: self.shape.as_ref().map(|_| row.shape.clone()), obstacles: inverses, metadata: self.metadata.as_ref().map(|_| row.metadata()), mesh_scale, quantity: self.quantity.map(|_| row.quantity), preserve_quantity: None, preserve_metadata: None }
    }
    fn absorb(&mut self, later: Self) {
        if let Some(row) = later.row {
            let quantity = if later.preserve_quantity == Some(true) { self.quantity.or_else(|| self.row.as_ref().filter(|_| self.preserve_quantity != Some(true)).map(|row| row.quantity)) } else { None };
            let metadata = if later.preserve_metadata == Some(true) { self.metadata.clone().or_else(|| self.row.as_ref().filter(|_| self.preserve_metadata != Some(true)).map(|row| row.metadata())) } else { None };
            self.row = Some(row);
            self.obstacles.clear();
            self.quantity = quantity;
            self.metadata = metadata;
            self.preserve_quantity = later.preserve_quantity;
            self.preserve_metadata = later.preserve_metadata;
            self.shape = None;
            self.mesh_scale = None;
        }
        if later.shape.is_some() { self.shape = later.shape; self.mesh_scale = None; }
        self.obstacles.extend(later.obstacles);
        if later.metadata.is_some() { self.metadata = later.metadata; }
        if later.mesh_scale.is_some() { self.mesh_scale = later.mesh_scale; }
        if later.quantity.is_some() { self.quantity = later.quantity; }
    }
    fn is_empty(&self) -> bool { self.row.is_none() && self.shape.is_none() && self.obstacles.is_empty() && self.metadata.is_none() && self.mesh_scale.is_none() && self.quantity.is_none() }
}


protocol::list_delta! {
    /// 📂 Row delta over the parts.
    pub Nest3dPartsDelta { removal: Nest3dPartsRemoval, insertion: Nest3dPartsInsertion, relocation: Nest3dPartsRelocation, modification: Nest3dPartsModification, row: Part3d, patch: Nest3dPartPatch, list: Vec<Part3d>, key: String = keyed, values_only }
}

protocol::list_delta! {
    /// 📂 Row delta over the containers.
    pub Nest3dContainersDelta { removal: Nest3dContainersRemoval, insertion: Nest3dContainersInsertion, relocation: Nest3dContainersRelocation, modification: Nest3dContainersModification, row: Container3d, patch: Nest3dContainerPatch, list: Vec<Container3d>, key: String = keyed, values_only }
}

protocol::list_delta! {
    /// 📂 Row delta over the placements.
    pub Nest3dPlacementsDelta { removal: Nest3dPlacementsRemoval, insertion: Nest3dPlacementsInsertion, relocation: Nest3dPlacementsRelocation, modification: Nest3dPlacementsModification, row: Placement3d, patch: Nest3dPlacementPatch, list: Vec<Placement3d>, key: String = keyed, values_only }
}

protocol::list_delta! {
    /// 📌️ Row delta over waiting reservations.
    pub Nest3dReservationsDelta { removal: Nest3dReservationsRemoval, insertion: Nest3dReservationsInsertion, relocation: Nest3dReservationsRelocation, modification: Nest3dReservationsModification, row: PlacementKey, patch: Nest3dReservationPatch, list: Vec<PlacementKey>, key: String = keyed, values_only }
}

/// 🔺️ The delta of one mutation.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.nest.nest3d")]
pub struct Nest3dDiff {
    #[state(artifact)]
    pub rules: Option<Rules3dPatch>,
    #[state(artifact)]
    pub parts: Nest3dPartsDelta,
    #[state(artifact)]
    pub containers: Nest3dContainersDelta,
    #[state(artifact)]
    pub placements: Nest3dPlacementsDelta,
    #[state(artifact)]
    pub waiting_reservations: Nest3dReservationsDelta,
}

macro_rules! between_lists {
    ($($delta:ident, $removal:ident, $insertion:ident, $modification:ident, $patch:ident, $row:ty);*) => {$(
        impl $delta {
            /// ⚖️ The sparse delta turning `before` into `after`; both must be in canonical order.
            pub fn between(before: &[$row], after: &[$row]) -> Self {
                let kept: std::collections::HashMap<_, _> = before.iter().map(|row| (Keyed::key(row), row)).collect();
                let present: std::collections::HashSet<_> = after.iter().map(Keyed::key).collect();
                let mut delta = Self::default();
                for (index, row) in before.iter().enumerate() {
                    if !present.contains(&Keyed::key(row)) {
                        delta.removed.push($removal { id: Keyed::key(row), index });
                    }
                }
                for (index, row) in after.iter().enumerate() {
                    match kept.get(&Keyed::key(row)) {
                        None => delta.inserted.push($insertion { index, row: row.clone() }),
                        Some(old) if *old != row => delta.modified.push($modification { id: Keyed::key(row), patch: $patch { row: Some(row.clone()), ..Default::default() } }),
                        Some(_) => {}
                    }
                }
                delta.modified.sort_by(|a, b| a.id.cmp(&b.id));
                delta
            }
        }
    )*};
}

between_lists!(
    Nest3dPartsDelta, Nest3dPartsRemoval, Nest3dPartsInsertion, Nest3dPartsModification, Nest3dPartPatch, Part3d;
    Nest3dContainersDelta, Nest3dContainersRemoval, Nest3dContainersInsertion, Nest3dContainersModification, Nest3dContainerPatch, Container3d;
    Nest3dPlacementsDelta, Nest3dPlacementsRemoval, Nest3dPlacementsInsertion, Nest3dPlacementsModification, Nest3dPlacementPatch, Placement3d;
    Nest3dReservationsDelta, Nest3dReservationsRemoval, Nest3dReservationsInsertion, Nest3dReservationsModification, Nest3dReservationPatch, PlacementKey
);

impl Nest3dDiff {
    /// ⚖️ The sparse delta turning `before` into `after`; both must be in canonical order.
    pub fn between(before: &Nest3dSnapshot, after: &Nest3dSnapshot) -> Self {
        Self {
            rules: Rules3dPatch::between(&before.rules, &after.rules),
            parts: Nest3dPartsDelta::between(&before.parts, &after.parts),
            containers: Nest3dContainersDelta::between(&before.containers, &after.containers),
            placements: Nest3dPlacementsDelta::between(&before.placements, &after.placements),
            waiting_reservations: Nest3dReservationsDelta::between(&before.waiting_reservations, &after.waiting_reservations),
        }
    }
}

impl protocol::MutationDiff<Nest3dSnapshot> for Nest3dDiff {}

impl protocol::ColdMutationDiff<Nest3dSnapshot> for Nest3dDiff {
    fn absorb(&mut self, later: Self) {
        match (&mut self.rules, later.rules) {
            (Some(current), Some(later)) => current.edits.extend(later.edits),
            (current, Some(later)) => *current = Some(later),
            (_, None) => {}
        }
        self.parts.absorb(later.parts);
        self.containers.absorb(later.containers);
        self.placements.absorb(later.placements);
        self.waiting_reservations.absorb(later.waiting_reservations);
    }

    fn apply(&self, unpublished: &mut Nest3dSnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let rules = self.rules.as_ref().map(|patch| patch.apply(&unpublished.rules)).transpose().map_err(|error| error.under(["rules"]))?;
        let parts = (!self.parts.is_empty()).then(|| self.parts.commit_onto(&unpublished.parts, capability)).transpose().map_err(|error| error.under(["parts"]))?;
        let containers = (!self.containers.is_empty()).then(|| self.containers.commit_onto(&unpublished.containers, capability)).transpose().map_err(|error| error.under(["containers"]))?;
        let placements = (!self.placements.is_empty()).then(|| self.placements.commit_onto(&unpublished.placements, capability)).transpose().map_err(|error| error.under(["placements"]))?;
        let waiting_reservations = (!self.waiting_reservations.is_empty()).then(|| self.waiting_reservations.commit_onto(&unpublished.waiting_reservations, capability)).transpose().map_err(|error| error.under(["waitingReservations"]))?;
        if parts.is_some() || placements.is_some() || waiting_reservations.is_some() {
            validate_waiting_reservations(
                parts.as_deref().unwrap_or(&unpublished.parts),
                placements.as_deref().unwrap_or(&unpublished.placements),
                waiting_reservations.as_deref().unwrap_or(&unpublished.waiting_reservations),
            ).map_err(|error| protocol::MutationApplyError::new("mutation.apply.copy-state-conflict", error).under(["waitingReservations"]))?;
        }
        if let Some(rules) = rules { unpublished.rules = rules; }
        if let Some(parts) = parts { unpublished.parts = parts; }
        if let Some(containers) = containers { unpublished.containers = containers; }
        if let Some(placements) = placements { unpublished.placements = placements; }
        if let Some(waiting_reservations) = waiting_reservations { unpublished.waiting_reservations = waiting_reservations; }
        Ok(())
    }
}

impl protocol::DiffAlgebra<Nest3dSnapshot> for Nest3dDiff {
    fn is_empty(&self) -> bool {
        self.rules.is_none() && self.parts.is_empty() && self.containers.is_empty() && self.placements.is_empty() && self.waiting_reservations.is_empty()
    }
}

impl protocol::ColdDiffAlgebra<Nest3dSnapshot> for Nest3dDiff {
    fn inverse(&self, base: &Nest3dSnapshot) -> Self {
        Self {
            rules: self.rules.as_ref().map(Rules3dPatch::inverse),
            parts: self.parts.inverse(&base.parts),
            containers: self.containers.inverse(&base.containers),
            placements: self.placements.inverse(&base.placements),
            waiting_reservations: self.waiting_reservations.inverse(&base.waiting_reservations),
        }
    }
}
