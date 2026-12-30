//! 🪪 Proposed borrowed producer inside the private Name module; not wired or compiled.
use super::{selected_name, IfcSnapshot};
use semio_plugin::{ArtifactView, InteractionView};
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::{self, SemanticProjection};
use super::carrier_kernel::Carrier;

pub(super) fn selected_carrier<'a>(
    doc: &ArtifactView<'a, IfcSnapshot>, interaction: &InteractionView<'_>, projection: &SemanticProjection,
) -> Option<Carrier<'a, IfcSnapshot>> {
    let operation = doc.committed_render_operation()?;
    let selection = interaction.selection(semantics::DOMAIN);
    if selection.ids.len() != 1 { return None; }
    let id = semantics::parse_semantic_identity(selection.ids.first()?)?;
    if projection.id != id { return None; }
    let entity = doc.snapshot.entities.get(projection.row)?;
    let name = selected_name(entity, id)?;
    if name.len() > 1020 || projection.fields.iter().find(|field| field.descriptor.id == "name")?.value.as_deref()? != name { return None; }
    Carrier::capture(doc.snapshot, operation.canonical_base_revision, operation.app_instance_id, id)
}
