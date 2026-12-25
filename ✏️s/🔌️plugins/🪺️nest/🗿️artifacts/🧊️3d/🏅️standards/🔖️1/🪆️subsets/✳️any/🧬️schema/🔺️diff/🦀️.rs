//! 🔺️ `Nest3dDiff`, a sparse id-keyed delta: removed keys, added rows at their canonical position and replaced rows.

use crate::schema::snapshot::{Container3d, Nest3dSnapshot, Part3d, Placement3d, Rules3d};
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_kernel::list_delta::{Keyed, RowPatch};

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

row_patch!(Nest3dPartPatch for Part3d, Nest3dContainerPatch for Container3d, Nest3dPlacementPatch for Placement3d);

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

/// 🔺️ The delta of one mutation.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.nest.nest3d")]
pub struct Nest3dDiff {
    #[state(artifact)]
    pub rules: Option<Rules3d>,
    #[state(artifact)]
    pub parts: Nest3dPartsDelta,
    #[state(artifact)]
    pub containers: Nest3dContainersDelta,
    #[state(artifact)]
    pub placements: Nest3dPlacementsDelta,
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
                        Some(old) if *old != row => delta.modified.push($modification { id: Keyed::key(row), patch: $patch { row: Some(row.clone()) } }),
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
    Nest3dPlacementsDelta, Nest3dPlacementsRemoval, Nest3dPlacementsInsertion, Nest3dPlacementsModification, Nest3dPlacementPatch, Placement3d
);

impl Nest3dDiff {
    /// ⚖️ The sparse delta turning `before` into `after`; both must be in canonical order.
    pub fn between(before: &Nest3dSnapshot, after: &Nest3dSnapshot) -> Self {
        Self {
            rules: (before.rules != after.rules).then(|| after.rules.clone()),
            parts: Nest3dPartsDelta::between(&before.parts, &after.parts),
            containers: Nest3dContainersDelta::between(&before.containers, &after.containers),
            placements: Nest3dPlacementsDelta::between(&before.placements, &after.placements),
        }
    }
}

impl protocol::MutationDiff<Nest3dSnapshot> for Nest3dDiff {}

impl protocol::ColdMutationDiff<Nest3dSnapshot> for Nest3dDiff {
    fn absorb(&mut self, later: Self) {
        if later.rules.is_some() {
            self.rules = later.rules;
        }
        self.parts.absorb(later.parts);
        self.containers.absorb(later.containers);
        self.placements.absorb(later.placements);
    }

    fn apply(&self, unpublished: &mut Nest3dSnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let parts = self.parts.commit_onto(&unpublished.parts, capability).map_err(|error| error.under(["parts"]))?;
        let containers = self.containers.commit_onto(&unpublished.containers, capability).map_err(|error| error.under(["containers"]))?;
        let placements = self.placements.commit_onto(&unpublished.placements, capability).map_err(|error| error.under(["placements"]))?;
        if let Some(rules) = &self.rules {
            unpublished.rules.clone_from(rules);
        }
        unpublished.parts = parts;
        unpublished.containers = containers;
        unpublished.placements = placements;
        Ok(())
    }
}

impl protocol::DiffAlgebra<Nest3dSnapshot> for Nest3dDiff {
    fn is_empty(&self) -> bool {
        self.rules.is_none() && self.parts.is_empty() && self.containers.is_empty() && self.placements.is_empty()
    }
}

impl protocol::ColdDiffAlgebra<Nest3dSnapshot> for Nest3dDiff {
    fn inverse(&self, base: &Nest3dSnapshot) -> Self {
        Self {
            rules: self.rules.as_ref().map(|_| base.rules.clone()),
            parts: self.parts.inverse(&base.parts),
            containers: self.containers.inverse(&base.containers),
            placements: self.placements.inverse(&base.placements),
        }
    }
}
