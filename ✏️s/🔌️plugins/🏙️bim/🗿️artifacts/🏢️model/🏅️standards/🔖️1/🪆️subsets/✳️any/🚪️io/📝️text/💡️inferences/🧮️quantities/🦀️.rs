//! 📊️ Native JSON inference table projection.
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use crate::standards::v1::subsets::any::schema::inferences::quantities::{ElementQuantity, ModelQuantities, QuantityKind, summarise};

/// 🧾️ The table the third-party oracle reproduces: the elements whose measures follow in closed form from the authored values (walls, slabs, columns, beams, spaces), summed again without the other kinds; the finish areas of a space are audited by the finishes oracle, not here.
pub fn table_json(snapshot: &ModelSnapshot, quantities: &ModelQuantities) -> String {
    let closed_form = [QuantityKind::Wall, QuantityKind::Slab, QuantityKind::Column, QuantityKind::Beam, QuantityKind::Space];
    let elements = quantities.elements.iter().filter(|(_, element)| closed_form.contains(&element.kind)).map(|(id, element)| (id.clone(), ElementQuantity { finishes: Vec::new(), ..element.clone() })).collect();
    semio_framework_pack_json::to_json_string(&summarise(snapshot, elements))
}
