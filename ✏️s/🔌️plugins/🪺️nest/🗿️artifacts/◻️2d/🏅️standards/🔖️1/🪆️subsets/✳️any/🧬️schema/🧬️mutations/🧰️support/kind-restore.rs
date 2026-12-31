//! ♻️ Validation and bounded publication of kind deletion and restoration.

use crate::diff::Nest2dDiff;
use crate::mutations::support::{check_placements, missing_part, missing_stock};
use crate::schema::snapshot::{inventory_row_source, part, stock, Nest2dPlacement, Nest2dRefusal, Nest2dSnapshot, NEST_2D_INVARIANT};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(crate) enum Owner<'a> {
    Part(&'a str),
    Stock(&'a str),
}

impl Owner<'_> {
    pub(crate) fn contains(self, row: &Nest2dPlacement) -> bool {
        match self { Self::Part(id) => row.part_id == id, Self::Stock(id) => row.stock_id == id }
    }

    pub(crate) fn rows(self, document: &Nest2dSnapshot) -> Vec<Nest2dPlacement> {
        document.placements.iter().filter(|row| self.contains(row)).cloned().collect()
    }

    pub(crate) fn counterpart_sources(self, document: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> Result<Vec<String>, Nest2dRefusal> {
        match self {
            Self::Part(_) => rows.iter().map(|row| row.stock_id.as_str()).collect::<BTreeSet<_>>().into_iter()
                .map(|id| stock(document, id).map(inventory_row_source).ok_or_else(|| missing_stock(id))).collect(),
            Self::Stock(_) => rows.iter().map(|row| row.part_id.as_str()).collect::<BTreeSet<_>>().into_iter()
                .map(|id| part(document, id).map(inventory_row_source).ok_or_else(|| missing_part(id))).collect(),
        }
    }
}

pub(crate) fn restore_rows(next: &mut Nest2dSnapshot, owner: Owner<'_>, rows: &[Nest2dPlacement], sources: &[String]) -> Result<(), Nest2dRefusal> {
    if rows.is_empty() && sources.is_empty() { return Ok(()); }
    let present: BTreeSet<_> = next.placements.iter().map(Nest2dPlacement::key).collect();
    if rows.iter().any(|row| !owner.contains(row) || present.contains(&row.key())) {
        return Err(Nest2dRefusal::new(NEST_2D_INVARIANT, "Restored copies must belong to this kind and be unplaced.", "Wiederhergestellte Stücke müssen zu diesem Typ gehören und unplatziert sein.", "placements"));
    }
    if owner.counterpart_sources(next, rows)? != sources {
        return Err(Nest2dRefusal::new(NEST_2D_INVARIANT, "A referenced stock or part has changed.", "Ein referenziertes Material oder Teil hat sich geändert.", "placements"));
    }
    check_placements(next, rows)?;
    next.placements.extend_from_slice(rows);
    next.placements.sort_by_key(Nest2dPlacement::key);
    Ok(())
}

pub(crate) fn check_delete<T: PartialEq>(current: &T, expected: Option<&T>, expected_rows: Option<&[Nest2dPlacement]>, base: &Nest2dSnapshot, owner: Owner<'_>, id: &str) -> Result<(), Nest2dRefusal> {
    match (expected, expected_rows) {
        (None, None) => Ok(()),
        (Some(expected), Some(rows)) if current == expected => {
            let mut rows: Vec<_> = rows.iter().collect();
            rows.sort_by_key(|row| row.key());
            if rows.into_iter().eq(base.placements.iter().filter(|row| owner.contains(row))) { return Ok(()); }
            Err(changed(id))
        }
        _ => Err(changed(id)),
    }
}

fn changed(id: &str) -> Nest2dRefusal {
    Nest2dRefusal::new(NEST_2D_INVARIANT, "The kind or its placements changed.", "Der Typ oder seine Platzierungen haben sich geändert.", id)
}

pub(crate) fn admit<M: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary>(forward: M, inverse: M) -> Result<(), Nest2dRefusal> {
    semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest2dSnapshot, M>([forward, inverse].iter()).map(|_| ()).map_err(|error| Nest2dRefusal::new(
        NEST_2D_INVARIANT,
        format!("This inventory change cannot be stored with its undo: {error}"),
        format!("Diese Bestandsänderung kann nicht mit ihrer Rücknahme gespeichert werden: {error}"),
        "placements",
    ))
}
