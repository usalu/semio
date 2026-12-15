//! ↩️ Inverse for `ChangeEdge` — restores the edge's BASE endpoints and relation (missing id ⇒ empty).

use crate::standards::v1::subsets::any::schema::mutations::change_edge::change_edge;
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn inverse<Op>(payload: &super::ChangeEdge, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_edge::ChangeEdge>,
{
    let Some(edge) = base.edges.iter().find(|edge| edge.id == payload.id) else {
        return Ok(Vec::new());
    };
    Ok(vec![change_edge(edge.id.clone(), edge.from_slot_id.clone(), edge.to_slot_id.clone(), edge.relation.clone())])
}
