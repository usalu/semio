//! 🧩️ Validated reusable component definitions and occurrences.

use super::{is_reserved_remodeling_mesh_child_id, RemodelingDurableArtifact, RemodelingDurableArtifactStore, RemodelingMeshChild};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::BTreeSet;

/// 🧱️ One reusable durable mesh definition.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingComponent {
    pub id: String,
    pub name: String,
    #[dsl(block)]
    pub mesh: RemodelingMeshChild,
}

/// 📍️ One named occurrence in reconstruction coordinates.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingComponentInstance {
    pub id: String,
    pub component_id: String,
    pub translation: [f64; 3],
    pub rotation_wxyz: [f64; 4],
    pub scale: [f64; 3],
}

/// 🏘️ Reusable mesh definitions and independently identified placements.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingComponentAssembly {
    pub schema: String,
    #[dsl(table)]
    pub components: Vec<RemodelingComponent>,
    #[dsl(table)]
    pub instances: Vec<RemodelingComponentInstance>,
}

/// 🧾️ Schema of the component assembly value.
pub const REMODELING_COMPONENT_ASSEMBLY_SCHEMA: &str = "remodeling.reusable-assembly.v1";

fn identifier(value: &str) -> bool { (1..=128).contains(&value.chars().take(129).count()) }

impl RemodelingComponent {
    fn mesh_artifact<'a>(&self, store: &'a RemodelingDurableArtifactStore) -> Result<&'a RemodelingDurableArtifact, &'static str> {
        let handle = &self.mesh;
        let dialect = &handle.target.dialect;
        let token = handle.target.artifact_id.strip_prefix("remodeling-mesh-content:").ok_or("mesh-handle")?;
        if token.len() > 20 || token.starts_with('0') || !token.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err("mesh-content");
        }
        let count = token.parse::<u64>().map_err(|_| "mesh-handle")?;
        let id = &handle.child_id;
        if !identifier(id) || is_reserved_remodeling_mesh_child_id(id) || count == 0 || dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != "mesh" {
            return Err("mesh-content");
        }
        store.get(id).filter(|artifact| artifact.kind == "mesh" && u64::try_from(artifact.chunks.len()).ok() == Some(count)).ok_or("mesh-content")
    }
}

impl RemodelingComponentInstance {
    fn validate_transform(&self) -> Result<(), &'static str> {
        if !self.translation.iter().chain(&self.rotation_wxyz).chain(&self.scale).all(|value| value.is_finite()) || self.scale.contains(&0.0) {
            return Err("transform");
        }
        let norm = self.rotation_wxyz.iter().map(|value| value * value).sum::<f64>();
        if (norm - 1.0).abs() > 1e-6 {
            return Err("rotation");
        }
        Ok(())
    }
}

impl RemodelingComponentAssembly {
    /// 🖱️ Resolves an occurrence pick in this bounded assembly.
    pub fn picked_occurrence(&self, picked: &str) -> Option<&str> {
        let id = picked.strip_prefix("remodeling-instance:")?;
        self.occurrence_name(id).map(|(id, _)| id)
    }

    /// 🏷️ Borrows a live occurrence and its component name.
    pub fn occurrence_name(&self, id: &str) -> Option<(&str, &str)> {
        if self.instances.len() > 256 || self.components.len() > 64 { return None; }
        let instance = self.instances.iter().find(|instance| instance.id == id)?;
        let component = self.components.iter().find(|component| component.id == instance.component_id)?;
        Some((&instance.id, &component.name))
    }

    /// 🧷️ Reports whether any reusable definition keeps this durable mesh content live.
    pub fn references_mesh_content(&self, content_id: &str) -> bool {
        self.components.iter().any(|component| component.mesh.child_id == content_id)
    }

    /// ✅️ Checks assembly identity, transforms and every encoded mesh.
    pub fn validate(&self, store: &RemodelingDurableArtifactStore) -> Result<(), &'static str> {
        self.validate_references(store)?;
        for component in &self.components {
            let artifact = component.mesh_artifact(store)?;
            if !super::mesh_handles::durable_mesh_is_valid(&artifact.chunks) { return Err("mesh-content"); }
        }
        Ok(())
    }

    /// 🧾️ Checks assembly identity, exact mesh references and transforms before callers decode the geometry.
    pub fn validate_references(&self, store: &RemodelingDurableArtifactStore) -> Result<(), &'static str> {
        if self.schema != REMODELING_COMPONENT_ASSEMBLY_SCHEMA { return Err("schema"); }
        let mut components = BTreeSet::new();
        for component in &self.components {
            if !identifier(&component.id) || !identifier(&component.name) || !components.insert(component.id.as_str()) { return Err("component-id"); }
            component.mesh_artifact(store)?;
        }
        let mut instances = BTreeSet::new();
        for instance in &self.instances {
            if !identifier(&instance.id) || !instances.insert(instance.id.as_str()) || !components.contains(instance.component_id.as_str()) { return Err("instance-id"); }
            instance.validate_transform()?;
        }
        Ok(())
    }
}

#[path = "🫴️validation/🦀️.rs"]
mod validation;
pub(crate) use validation::AssemblyValidation;
