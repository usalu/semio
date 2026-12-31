//! 📥️ Nest 3D mesh imports use the file's own frame for parts and targets.

use super::mesh_formats::{CodecError, Locale, Mesh};
use crate::schema::snapshot::{mesh_source_id, Container3d, ContainerShape3d, Nest3dSnapshot, Part3d, Shape3d};

#[path = "🧩️deserializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs"]
pub mod stl;
#[path = "🧩️deserializers/🗿️artifacts/🗽️obj/🔖️3.0/✳️any/🦀️.rs"]
pub mod obj;

/// 🎛️ What a mesh file does not state: identity, quantity and millimetres per file unit.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportOptions {
    pub id: String,
    pub label: Option<String>,
    pub quantity: u32,
    pub scale: f64,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self { id: "part".into(), label: None, quantity: 1, scale: 1.0 }
    }
}

/// 🚨️ Why a mesh file did not become a part.
#[derive(Clone, Debug, PartialEq)]
pub enum ImportError {
    Codec(CodecError),
    Scale,
    Invalid(String),
    InvalidContainer(String),
}

impl ImportError {
    /// 💬️ Localised explanation.
    pub fn message(&self, locale: Locale) -> String {
        match (self, locale) {
            (Self::Codec(error), _) => error.message(locale),
            (Self::Scale, Locale::En) => "The unit scale must be a positive number.".into(),
            (Self::Scale, Locale::De) => "Der Einheitenfaktor muss eine positive Zahl sein.".into(),
            (Self::Invalid(id), Locale::En) => format!("The mesh does not form a valid part \"{id}\"."),
            (Self::Invalid(id), Locale::De) => format!("Das Netz ergibt kein gültiges Teil \"{id}\"."),
            (Self::InvalidContainer(id), Locale::En) => format!("Target \"{id}\" needs a closed, consistently oriented mesh with a finite, nonzero interior and a positive quantity."),
            (Self::InvalidContainer(id), Locale::De) => format!("Ziel \"{id}\" benötigt ein geschlossenes, einheitlich ausgerichtetes Netz mit endlichem, positivem Innenvolumen und eine positive Anzahl."),
        }
    }
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message(Locale::En))
    }
}

impl std::error::Error for ImportError {}

impl From<CodecError> for ImportError {
    fn from(error: CodecError) -> Self {
        Self::Codec(error)
    }
}

/// 🆔️ `stem`, or `stem-2`, `stem-3`, … so that no part of the document already has it.
pub fn free_part_id(document: &Nest3dSnapshot, stem: &str) -> String {
    let stem = if stem.is_empty() { "part" } else { stem };
    std::iter::once(stem.to_string()).chain((2u64..).map(|n| format!("{stem}-{n}"))).find(|id| document.part(id).is_none()).expect("an unused identifier")
}

/// 🆔️ `stem` or its first unused numeric suffix among containers.
pub fn free_container_id(document: &Nest3dSnapshot, stem: &str) -> String {
    let stem = if stem.is_empty() { "container" } else { stem };
    std::iter::once(stem.to_string()).chain((2u64..).map(|n| format!("{stem}-{n}"))).find(|id| document.container(id).is_none()).expect("an unused identifier")
}

/// 🧩️ Wraps a mesh as a part.
pub fn part_from_mesh(mesh: Mesh, options: &ImportOptions) -> Result<Part3d, ImportError> {
    if !(options.scale.is_finite() && options.scale > 0.0) {
        return Err(ImportError::Scale);
    }
    mesh.validate()?;
    let positions = mesh.positions.iter().map(|value| value * options.scale).collect();
    let part = Part3d { id: options.id.clone(), label: options.label.clone(), shape: Shape3d::Mesh { positions, indices: mesh.indices }, quantity: options.quantity, stackable: true, ..Default::default() };
    part.validate().map_err(|_| ImportError::Invalid(part.id.clone()))?;
    Ok(part)
}

/// 🎯️ Imports an enclosed target mesh while preserving its file-local frame.
pub fn container_from_mesh(mut mesh: Mesh, options: &ImportOptions) -> Result<Container3d, ImportError> {
    if !(options.scale.is_finite() && options.scale > 0.0) {
        return Err(ImportError::Scale);
    }
    mesh.validate()?;
    for coordinate in &mut mesh.positions {
        *coordinate *= options.scale;
    }
    let vertices: Vec<_> = mesh.positions.chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect();
    let triangles: Vec<_> = mesh.indices.chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect();
    semio_s_plugin_nest_spatial::problem::validate_container_mesh(&vertices, &triangles).map_err(|_| ImportError::InvalidContainer(options.id.clone()))?;
    let source_id = mesh_source_id(&mesh.positions, &mesh.indices);
    let container = Container3d {
        id: options.id.clone(),
        label: options.label.clone(),
        quantity: options.quantity,
        shape: ContainerShape3d::Mesh { positions: mesh.positions, indices: mesh.indices, source_id, scale: [1.0; 3] },
        ..Default::default()
    };
    container.validate().map_err(|_| ImportError::InvalidContainer(container.id.clone()))?;
    Ok(container)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
