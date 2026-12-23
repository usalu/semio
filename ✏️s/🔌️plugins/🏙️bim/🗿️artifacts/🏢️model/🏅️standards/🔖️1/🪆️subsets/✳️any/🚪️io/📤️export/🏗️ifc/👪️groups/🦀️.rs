//! 👪️ Element groups as IfcGroup of object type `SemioGroup` with IfcRelAssignsToGroup, in IFC2x3 and IFC4. A group none of whose members is written is left out.

use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::{label, refs, rf, text, unset};
use semio_s_artifact_bim_model_wall_geometry::standards::v1::subsets::any::io::export::ifc::context::Export;

/// 🏷️ The object type that marks a group as an element group.
pub const OBJECT_TYPE: &str = "SemioGroup";

/// 👪️ Writes every element group with its membership.
pub fn emit(x: &mut Export<'_>) {
    let model = x.model;
    for (id, group) in &model.groups {
        let members: Vec<u64> = group.members.iter().filter_map(|member| x.links.elements.get(member).copied()).collect();
        if members.is_empty() {
            continue;
        }
        let entity = x.ifc.rooted("IFCGROUP", id, &group.name, "", vec![text(OBJECT_TYPE)]);
        x.links.authoring.push((entity, vec![("Id", label(id))]));
        x.ifc.rooted("IFCRELASSIGNSTOGROUP", &format!("{id}:members"), "", "", vec![refs(&members), unset(), rf(entity)]);
    }
}
