//! 🏛️ Spaces: the program's sites, buildings, floors and rooms as the spatial tree of the semio `model` hub.

use super::{blank_element, dropped_parts, warning};
use crate::standards::v1::subsets::any::schema::kernel::EntityId;
use crate::standards::v1::subsets::any::schema::registers::{ProgramElement, ProgramElementKind};
use crate::standards::v1::subsets::any::schema::snapshot::{empty_plugin, ProgramSnapshot};
use semio_framework::io_schema::{IoOutcome, IoResult};
use semio_framework_diagnostic::Diagnostic;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_model_snapshot::schema::snapshot::{SemioModelSnapshot, SpatialKind, SpatialNode};

fn spatial_kind(kind: &ProgramElementKind) -> Option<SpatialKind> {
    match kind {
        ProgramElementKind::Campus => Some(SpatialKind::Site),
        ProgramElementKind::Building => Some(SpatialKind::Building),
        ProgramElementKind::Floor => Some(SpatialKind::Storey),
        ProgramElementKind::Room | ProgramElementKind::Suite | ProgramElementKind::Circulation | ProgramElementKind::Support | ProgramElementKind::Outdoor => Some(SpatialKind::Space),
        ProgramElementKind::Zone | ProgramElementKind::Department | ProgramElementKind::System | ProgramElementKind::FurnitureGroup | ProgramElementKind::Other => None,
    }
}

fn exported_ancestor(program: &ProgramSnapshot, element: &ProgramElement) -> Option<String> {
    let mut parent = element.parent_id.as_ref();
    for _ in 0..program.elements.len() {
        let found = program.elements.iter().find(|candidate| Some(&candidate.header.id) == parent)?;
        if spatial_kind(&found.kind).is_some() {
            return Some(found.header.id.0.clone());
        }
        parent = found.parent_id.as_ref();
    }
    None
}

/// 📤️ The spatial tree; elements that are not places are skipped and their places move up to the nearest exported parent.
pub fn export(program: &ProgramSnapshot) -> (SemioModelSnapshot, Vec<Diagnostic>) {
    let mut model = SemioModelSnapshot::default();
    let mut diagnostics = dropped_parts(program, &["elements"], "architect.program.model.part-dropped");
    let mut reduced = 0usize;
    for element in &program.elements {
        let Some(kind) = spatial_kind(&element.kind) else {
            diagnostics.push(warning("architect.program.model.element-not-spatial", format!("element {} is not a place and is not carried", element.header.id.0)));
            continue;
        };
        let parent_id = exported_ancestor(program, element);
        let mut carried = blank_element(&element.header.id.0, &element.header.name, element_kind(&kind));
        carried.parent_id = parent_id.clone().map(EntityId);
        reduced += usize::from(carried != *element);
        model.spatial.push(SpatialNode { id: element.header.id.0.clone(), kind, name: element.header.name.clone(), parent_id, placement: SemioTransform::identity() });
    }
    if reduced > 0 {
        diagnostics.push(warning("architect.program.model.element-fields-dropped", format!("{reduced} elements hold areas or other fields a spatial node does not carry")));
    }
    diagnostics.push(warning("architect.program.model.placement-unknown", "the program holds no geometry; every place is written at the identity placement without elements"));
    (model, diagnostics)
}

fn element_kind(kind: &SpatialKind) -> ProgramElementKind {
    match kind {
        SpatialKind::Site => ProgramElementKind::Campus,
        SpatialKind::Building => ProgramElementKind::Building,
        SpatialKind::Storey => ProgramElementKind::Floor,
        SpatialKind::Space => ProgramElementKind::Room,
    }
}

/// 📥️ A new program holding one element per spatial node.
pub fn import(model: &SemioModelSnapshot) -> IoResult<ProgramSnapshot> {
    let mut program = empty_plugin();
    let mut diagnostics = Vec::new();
    let mut placed = 0usize;
    for node in &model.spatial {
        let mut element = blank_element(&node.id, &node.name, element_kind(&node.kind));
        element.parent_id = node.parent_id.clone().map(EntityId);
        placed += usize::from(node.placement != SemioTransform::identity());
        program.elements.push(element);
    }
    if placed > 0 {
        diagnostics.push(warning("architect.program.model.placement-dropped", format!("{placed} placements are not stored by the program")));
    }
    if !model.elements.is_empty() || !model.relations.is_empty() {
        diagnostics.push(warning("architect.program.model.elements-dropped", format!("{} building elements and {} relations are not rooms and are not carried", model.elements.len(), model.relations.len())));
    }
    diagnostics.push(warning("architect.program.model.areas-missing", "a spatial tree states no areas or requirements; they stay empty"));
    Ok(IoOutcome { value: program, diagnostics })
}
