//! ↩️ Inverse for `ChangeEdgeRelation` — restores the base fields (empty when the target is gone).

use crate::schema::snapshot::Wfc2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::change_edge_relation::change_edge_relation;

pub fn inverse<Op>(payload: &super::ChangeEdgeRelation, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_edge_relation::ChangeEdgeRelation>,
{
    Ok(match base.edges.iter().find(|edge| edge.id == payload.id) {
        Some(edge) => vec![change_edge_relation(payload.id.clone(), edge.relation.clone())],
        None => Vec::new(),
    })
}
