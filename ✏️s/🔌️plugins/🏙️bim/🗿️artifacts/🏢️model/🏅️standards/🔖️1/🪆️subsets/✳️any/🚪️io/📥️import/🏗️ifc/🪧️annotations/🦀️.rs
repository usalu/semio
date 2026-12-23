//! 🪧️ Annotations of an IFC file. An `IfcAnnotation` that carries the authored record in its `Semio_Authoring` set is restored with its style and, when a view carries it, with that view (and the parent of a detail view);
//! the storey of a storey annotation comes from the spatial structure. An annotation without that record, or one whose element, view or storey did not come with the file, is counted in a note.
//! 📎 <https://standards.buildingsmart.org/IFC/RELEASE/IFC2x3/TC1/HTML/ifcproductextension/lexical/ifcannotation.htm>

use crate::standards::v1::subsets::any::io::import::ifc::data::label;
use crate::standards::v1::subsets::any::io::import::ifc::spatial::authoring_of;
use crate::standards::v1::subsets::any::io::import::ifc::Import;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{AnnotationAnchor, AnnotationHost};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{AnnotationStyle, Dimension, Leader, Tag, TextNote, View};
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_s_artifact_stdio_contract::part21::Part21Value;
use std::collections::{BTreeMap, BTreeSet};

type Rows = BTreeMap<String, Part21Value>;

const NO_RECORD: &str = "it carries no valid authored record";
const NO_HOST: &str = "its storey or view did not come with the file";
const NO_TARGET: &str = "what it refers to did not come with the file";

fn record<T: semio_framework_value::FromValue>(rows: &Rows, name: &str) -> Option<T> {
    label(rows, name).and_then(|text| from_json_str::<T>(&text, JsonMemberPolicy::Reject).ok())
}

fn restore_view(i: &mut Import<'_>, rows: &Rows, id: &str, value: &str) {
    let (Some(id), Some(view)) = (label(rows, id), record::<View>(rows, value)) else { return };
    let placed = i.model.buildings.contains_key(&view.building) && view.storey.as_ref().is_none_or(|storey| i.model.storeys.contains_key(storey));
    if placed && !i.model.views.contains_key(&id) {
        i.model.views.cold_insert(id, view);
    }
}

fn host(i: &Import<'_>, ifc: u64, authored: AnnotationHost) -> Result<AnnotationHost, &'static str> {
    match authored {
        AnnotationHost::Storey { .. } => i.storey_of(ifc).map(|storey| AnnotationHost::Storey { storey }).ok_or(NO_HOST),
        AnnotationHost::View { view } => i.model.views.contains_key(&view).then(|| AnnotationHost::View { view }).ok_or(NO_HOST),
    }
}

fn anchored(i: &Import<'_>, anchor: &AnnotationAnchor) -> bool {
    match anchor {
        AnnotationAnchor::WallEnd { wall, .. } | AnnotationAnchor::WallFace { wall, .. } | AnnotationAnchor::WallAxis { wall } => i.model.walls.contains_key(wall),
        AnnotationAnchor::ColumnCentre { column } => i.model.columns.contains_key(column),
        AnnotationAnchor::OpeningCentre { opening } => i.model.openings.contains_key(opening),
        AnnotationAnchor::Grid { grid } => i.model.grids.contains_key(grid),
        AnnotationAnchor::Point { .. } => true,
    }
}

fn restore(i: &mut Import<'_>, ifc: u64, rows: &Rows, id: String, known: &BTreeSet<String>) -> Result<(), &'static str> {
    match label(rows, "Kind").as_deref() {
        Some("Dimension") => {
            let mut row: Dimension = record(rows, "Record").ok_or(NO_RECORD)?;
            row.on = host(i, ifc, row.on.clone())?;
            row.anchors.iter().all(|anchor| anchored(i, anchor)).then_some(()).ok_or(NO_TARGET)?;
            i.model.dimensions.cold_insert(id, row);
        }
        Some("Tag") => {
            let mut row: Tag = record(rows, "Record").ok_or(NO_RECORD)?;
            row.on = host(i, ifc, row.on.clone())?;
            known.contains(&row.element).then_some(()).ok_or(NO_TARGET)?;
            i.model.tags.cold_insert(id, row);
        }
        Some("TextNote") => {
            let mut row: TextNote = record(rows, "Record").ok_or(NO_RECORD)?;
            row.on = host(i, ifc, row.on.clone())?;
            i.model.text_notes.cold_insert(id, row);
        }
        Some("Leader") => {
            let mut row: Leader = record(rows, "Record").ok_or(NO_RECORD)?;
            row.on = host(i, ifc, row.on.clone())?;
            anchored(i, &row.anchor).then_some(()).ok_or(NO_TARGET)?;
            i.model.leaders.cold_insert(id, row);
        }
        _ => return Err(NO_RECORD),
    }
    Ok(())
}

/// 📥️ Restores the annotations of the file and counts the ones that cannot be, by reason.
pub fn read(i: &mut Import<'_>) {
    let known: BTreeSet<String> = i.ids.values().cloned().chain(i.model.grids.keys().cloned()).collect();
    let mut left: BTreeMap<&'static str, usize> = BTreeMap::new();
    for (instance, _) in i.doc.rows("IFCANNOTATION") {
        let rows = authoring_of(&i.doc, instance.id);
        let Some(id) = label(&rows, "Id") else {
            *left.entry(NO_RECORD).or_default() += 1;
            continue;
        };
        if let (Some(style), Some(row)) = (label(&rows, "Style"), record::<AnnotationStyle>(&rows, "StyleRecord")) {
            if !i.model.annotation_styles.contains_key(&style) {
                i.model.annotation_styles.cold_insert(style, row);
            }
        }
        restore_view(i, &rows, "ParentViewId", "ParentViewRecord");
        restore_view(i, &rows, "ViewId", "ViewRecord");
        i.ids.insert(instance.id, id.clone());
        if let Err(reason) = restore(i, instance.id, &rows, id, &known) {
            *left.entry(reason).or_default() += 1;
        }
    }
    for (reason, count) in left {
        i.notes.push(format!("IFCANNOTATION: {count} not imported: {reason}"));
    }
}
