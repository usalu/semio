//! ⏱️ The table of a schedule while the quantities behind it are still being brought up to the model: which rows exist and every authored cell (names, numbers, usages, types, sizes, typed properties) come from the current
//! snapshot, computed cells keep the values of the last run and stay empty for an element no run has measured yet. When sorting, filtering or grouping reads a computed cell, the rows keep the order of the last table, so
//! that they do not jump about while someone is typing. A material take-off has several rows per element and no typed cells, so its
//! last values alone keep its order.

use crate::standards::v1::subsets::any::schema::inferences::effective_properties::{effective_of, type_of, EffectiveProperties};
use crate::standards::v1::subsets::any::schema::inferences::quantities::{ElementQuantity, QuantityKind};
use crate::standards::v1::subsets::any::schema::inferences::schedules::rows::{candidates, computed, property_keys, with_effective, AuthoredView};
use crate::standards::v1::subsets::any::schema::inferences::schedules::table::{table_over, Pending};
use crate::standards::v1::subsets::any::schema::inferences::schedules::{RowKind, ScheduleTable};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::authored::sizes::resolve_size;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Schedule};
use std::collections::BTreeMap;

fn kind_of(snapshot: &ModelSnapshot, id: &str) -> QuantityKind {
    if let Some(opening) = snapshot.openings.get(id) {
        return match opening.kind {
            OpeningKind::Window { .. } => QuantityKind::Window,
            OpeningKind::Door { .. } => QuantityKind::Door,
            OpeningKind::Void { .. } => QuantityKind::Void,
        };
    }
    [
        (snapshot.walls.contains_key(id), QuantityKind::Wall),
        (snapshot.curtain_walls.contains_key(id), QuantityKind::CurtainWall),
        (snapshot.slabs.contains_key(id), QuantityKind::Slab),
        (snapshot.roofs.contains_key(id), QuantityKind::Roof),
        (snapshot.columns.contains_key(id), QuantityKind::Column),
        (snapshot.beams.contains_key(id), QuantityKind::Beam),
        (snapshot.stairs.contains_key(id), QuantityKind::Stair),
        (snapshot.railings.contains_key(id), QuantityKind::Railing),
    ]
    .into_iter()
    .find_map(|(found, kind)| found.then_some(kind))
    .unwrap_or(QuantityKind::Space)
}

fn authored(snapshot: &ModelSnapshot, id: &str, last: Option<&ElementQuantity>) -> ElementQuantity {
    let mut quantity = last.cloned().unwrap_or_default();
    quantity.kind = kind_of(snapshot, id);
    quantity.count = 1;
    if let Some(opening) = snapshot.openings.get(id) {
        let size = resolve_size(snapshot, opening);
        (quantity.width, quantity.height) = (size.width, size.height);
    }
    if let Some(stair) = snapshot.stairs.get(id) {
        quantity.width = stair.width;
    }
    if let Some(railing) = snapshot.railings.get(id) {
        quantity.height = railing.height;
    }
    quantity
}

/// ⏱️ The table of `schedule` now, from the quantities `measured` of the last run and the table `last` it produced.
pub fn live(snapshot: &ModelSnapshot, schedule: &Schedule, measured: &BTreeMap<String, ElementQuantity>, last: Option<&ScheduleTable>) -> ScheduleTable {
    let ids = candidates(snapshot, schedule);
    let mut view = AuthoredView::of(snapshot, schedule, &ids);
    if !property_keys(schedule).is_empty() {
        let effective: BTreeMap<&str, EffectiveProperties> = ids.iter().map(|id| (id.as_str(), effective_of(snapshot, id, type_of(snapshot, id).map(|kind| effective_of(snapshot, &kind, None)).as_ref()))).collect();
        with_effective(&mut view, schedule, &effective.iter().map(|(id, found)| (*id, found)).collect());
    }
    let quantities: BTreeMap<&str, ElementQuantity> = ids.iter().map(|id| (id.as_str(), authored(snapshot, id, measured.get(id)))).collect();
    let ordered = schedule.sort.iter().map(|sort| &sort.key).chain(schedule.group.iter().map(|group| &group.key)).chain(schedule.filter.iter().map(|filter| &filter.key)).any(|key| computed(schedule.category, key));
    let pending = Pending {
        unmeasured: ids.iter().filter(|id| !measured.contains_key(*id)).cloned().collect(),
        rank: last.filter(|_| ordered && !schedule.category.is_material()).map(|table| {
            let mut rank = BTreeMap::new();
            for id in table.rows.iter().filter(|row| row.kind != RowKind::Total).flat_map(|row| &row.elements) {
                let next = rank.len();
                rank.entry(id.clone()).or_insert(next);
            }
            rank
        }),
    };
    table_over(schedule, &view, &quantities.iter().map(|(id, quantity)| (*id, quantity)).collect(), &pending)
}
