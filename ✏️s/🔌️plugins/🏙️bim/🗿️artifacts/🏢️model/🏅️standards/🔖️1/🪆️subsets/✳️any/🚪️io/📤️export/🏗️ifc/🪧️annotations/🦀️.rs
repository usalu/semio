//! 🪧️ Dimensions, tags, text notes and leaders as `IfcAnnotation` (IFC 2x3 `IfcProduct`, contained in its storey, or in its building when a section or elevation carries it). The representation is the drawing of the annotation, in the context of the plan or of the view that carries it, taken from the linework the inference derived
//! (never recomputed): the dimension, extension and leader lines and the end marks as `IfcPolyline` (a dot as `IfcCircle`), every text as `IfcTextLiteralWithExtent` placed by the middle of its baseline, all in the
//! `Annotation` representation of type `Annotation2D`. `Name` is the authored name else the id, `ObjectType` names the kind (`Dimension`, `Tag`, `TextNote`, `Leader`), `Description` the printed text, and `Semio_Authoring` carries the authored record so the
//! importer finds it again; the derived measured total of a dimension is the element quantity `Semio_DimensionValue`.
//! 📎 https://standards.buildingsmart.org/IFC/RELEASE/IFC2x3/TC1/HTML/ifcproductextension/lexical/ifcannotation.htm

use semio_s_artifact_bim_model_modify::standards::v1::subsets::any::io::export::ifc::data::number;
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::label;
use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::{derived, en, opt_text, real, refs, rf, text, unset, V};
use semio_s_artifact_bim_model_wall_geometry::standards::v1::subsets::any::io::export::ifc::context::{Export, Quantity};
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::{hosted, Inputs, StoreyAnnotations};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{AnnotationHost, ViewKind};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{resolved, View};
use std::collections::{BTreeMap, BTreeSet};
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::text_width;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanLinework, PlanVertex};

fn curve(x: &mut Export<'_>, vertices: &[PlanVertex], closed: bool) -> Option<u64> {
    if vertices.len() == 2 && closed && vertices.iter().all(|vertex| vertex.bulge != 0.0) {
        let centre = [(vertices[0].x + vertices[1].x) / 2.0, (vertices[0].y + vertices[1].y) / 2.0];
        let radius = (vertices[0].x - vertices[1].x).hypot(vertices[0].y - vertices[1].y) / 2.0;
        let position = x.ifc.axis2(centre, None);
        return Some(x.ifc.add("IFCCIRCLE", vec![rf(position), real(radius)]));
    }
    if vertices.iter().any(|vertex| vertex.bulge != 0.0) {
        return None;
    }
    let mut points: Vec<u64> = vertices.iter().map(|vertex| x.ifc.point2([vertex.x, vertex.y])).collect();
    if closed {
        points.extend(points.first().copied());
    }
    Some(x.ifc.add("IFCPOLYLINE", vec![refs(&points)]))
}

fn items(x: &mut Export<'_>, plan: &PlanLinework, id: &str) -> Vec<u64> {
    let mut found: Vec<u64> = plan.polylines.iter().filter(|line| line.kind.is_notation() && line.element == id).filter_map(|line| curve(x, &line.vertices, line.closed)).collect();
    for item in plan.texts.iter().filter(|item| item.kind.is_notation() && item.element == id) {
        let placement = x.ifc.axis2([item.x, item.y], Some([item.rotation.cos(), item.rotation.sin()]));
        let extent = x.ifc.add("IFCPLANAREXTENT", vec![real(text_width(&item.label, item.height)), real(item.height)]);
        found.push(x.ifc.add("IFCTEXTLITERALWITHEXTENT", vec![text(&item.label), rf(placement), en("LEFT"), rf(extent), text("bottom-middle")]));
    }
    found
}

struct Row<'a> {
    id: &'a str,
    on: &'a AnnotationHost,
    kind: &'static str,
    name: &'a str,
    style: &'a str,
    record: V,
    authoring: Vec<(&'static str, V)>,
}

/// 🖼️ Where one annotation stands: what contains it, its placement, the representation context of its drawing, the drawing itself and the layouts that print it.
struct Site<'a> {
    container: String,
    vertical: bool,
    placement: u64,
    context: u64,
    lines: Option<&'a PlanLinework>,
    layouts: Option<&'a StoreyAnnotations>,
}

/// 🧳️ What the views that carry annotations share: their representation contexts and their annotation layouts.
#[derive(Default)]
struct Views {
    contexts: BTreeMap<String, u64>,
    layouts: BTreeMap<String, StoreyAnnotations>,
}

/// 🎯️ The representation context of the drawing of `view`: an `IfcGeometricRepresentationSubContext` with the target view and the scale of the drawing, named after the view.
fn context_of(x: &mut Export<'_>, view: &View) -> u64 {
    let target = match view.kind {
        ViewKind::Section => "SECTION_VIEW",
        ViewKind::Elevation => "ELEVATION_VIEW",
        _ => "PLAN_VIEW",
    };
    let model = x.ifc.context;
    x.ifc.add("IFCGEOMETRICREPRESENTATIONSUBCONTEXT", vec![text("Annotation"), text("Model"), derived(), derived(), derived(), derived(), rf(model), real(1.0 / f64::from(view.scale.max(1))), en(target), text(&view.name)])
}

/// 🏷️ The kind code a note names an annotation of the schema kind `kind` by.
fn noun(kind: &str) -> &'static str {
    match kind {
        "Dimension" => "dimension",
        "Tag" => "tag",
        "TextNote" => "text-note",
        _ => "leader",
    }
}

fn site_of<'m: 'v, 'v>(x: &mut Export<'m>, on: &AnnotationHost, views: &'v Views) -> Result<Site<'v>, &'static str> {
    let inferred = x.inferred;
    let origin = x.ifc.origin;
    match on {
        AnnotationHost::Storey { storey } => {
            let row = x.storeys.get(storey).copied().ok_or("storey-not-written")?;
            let placement = x.ifc.place(Some(row.placement), origin);
            Ok(Site { container: storey.clone(), vertical: false, placement, context: x.ifc.footprint, lines: inferred.plan_linework.get(storey), layouts: inferred.annotations.get(storey) })
        }
        AnnotationHost::View { view } => {
            let authored = x.model.views.get(view).ok_or("view-missing")?;
            let shown = resolved(x.model, authored);
            let lines = inferred.view_linework.get(view).map(|drawing| &drawing.lines);
            let context = views.contexts.get(view).copied().ok_or("view-draws-nothing")?;
            let layouts = views.layouts.get(view);
            if shown.kind.is_vertical() {
                let building = x.buildings.get(&shown.building).copied().ok_or("building-not-written")?;
                let plane = shown.plane.ok_or("view-no-plane")?;
                let (dx, dy) = (plane.end.x - plane.start.x, plane.end.y - plane.start.y);
                let length = dx.hypot(dy).max(f64::MIN_POSITIVE);
                let frame = x.ifc.axis3([plane.start.x, plane.start.y, 0.0], Some([dy / length, -dx / length, 0.0]), Some([dx / length, dy / length, 0.0]));
                let placement = x.ifc.place(Some(building.placement), frame);
                Ok(Site { container: shown.building.clone(), vertical: true, placement, context, lines, layouts })
            } else {
                let storey = shown.storey.ok_or("view-cuts-no-storey")?;
                let row = x.storeys.get(&storey).copied().ok_or("storey-not-written")?;
                let placement = x.ifc.place(Some(row.placement), origin);
                Ok(Site { container: storey, vertical: false, placement, context, lines, layouts })
            }
        }
    }
}

fn write(x: &mut Export<'_>, row: Row<'_>, views: &Views) {
    let model = x.model;
    let site = match site_of(x, row.on, views) {
        Ok(site) => site,
        Err(reason) => return x.skip(noun(row.kind), row.id, reason),
    };
    let dimension = site.layouts.and_then(|set| set.dimensions.get(row.id));
    let printed = match row.kind {
        "Dimension" => dimension.map(|layout| layout.total_text.clone()),
        "Tag" => site.layouts.and_then(|set| set.tags.get(row.id)).map(|layout| layout.text.clone()),
        "TextNote" => model.text_notes.get(row.id).map(|note| note.text.clone()),
        _ => model.leaders.get(row.id).map(|leader| leader.text.clone()),
    }
    .unwrap_or_default();
    let total = dimension.filter(|layout| layout.complete).map(|layout| layout.total);
    let drawn = site.lines.map(|lines| items(x, lines, row.id)).unwrap_or_default();
    if drawn.is_empty() {
        x.skip(noun(row.kind), row.id, "draws-nothing");
    }
    let shape = (!drawn.is_empty()).then(|| {
        let annotation = x.ifc.shape(site.context, "Annotation", "Annotation2D", &drawn);
        x.ifc.definition(&[annotation])
    });
    let mut attributes = vec![opt_text(row.kind), rf(site.placement), shape.map_or_else(unset, rf)];
    if x.schema() == semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema::Ifc4x3 {
        attributes.push(en("NOTDEFINED"));
    }
    let entity = x.ifc.rooted("IFCANNOTATION", row.id, &Export::label(row.name, row.id), &printed, attributes);
    if site.vertical {
        x.links.elements.insert(row.id.to_string(), entity);
        x.links.in_building.entry(site.container).or_default().push(entity);
    } else {
        x.contain(&site.container, row.id, entity);
    }
    let mut authoring = vec![("Id", label(row.id)), ("Kind", label(row.kind)), ("Record", row.record)];
    authoring.extend(row.authoring);
    authoring.extend(model.annotation_styles.get(row.style).map(|style| ("StyleRecord", json(style))));
    if let Some((id, view)) = row.on.view().and_then(|id| model.views.get(id).map(|view| (id, view))) {
        authoring.extend([("ViewId", label(id)), ("ViewRecord", json(view))]);
        if let Some((parent, record)) = view.detail_of.as_ref().and_then(|parent| model.views.get(parent).map(|record| (parent, record))) {
            authoring.extend([("ParentViewId", label(parent)), ("ParentViewRecord", json(record))]);
        }
    }
    x.links.authoring.push((entity, authoring));
    if let Some(total) = total {
        x.links.quantities.push((entity, "Semio_DimensionValue", vec![Quantity::Length("Total", total)]));
    }
}

fn json<T: semio_framework_value::ToValue>(value: &T) -> V {
    label(&semio_framework_pack_json::to_json_string(value))
}

/// 🪧️ Writes every dimension, tag, text note and leader, those of a storey with its plan and those of a view with the drawing of the view.
pub fn emit(x: &mut Export<'_>) {
    let model = x.model;
    let hosts: BTreeSet<&str> = model.dimensions.values().map(|row| &row.on).chain(model.tags.values().map(|row| &row.on)).chain(model.text_notes.values().map(|row| &row.on)).chain(model.leaders.values().map(|row| &row.on)).filter_map(AnnotationHost::view).collect();
    let mut views = Views::default();
    let inputs = Inputs { layouts: x.inferred.wall_layout.iter().map(|(id, layout)| (id.as_str(), layout)).collect() };
    for id in hosts {
        let Some(view) = model.views.get(id).map(|view| resolved(model, view)) else { continue };
        let context = context_of(x, &view);
        views.contexts.insert(id.to_string(), context);
        views.layouts.insert(id.to_string(), hosted(model, &AnnotationHost::View { view: id.to_string() }, view.scale, &inputs));
    }
    for (id, row) in &model.dimensions {
        let mut authoring = vec![("Style", label(&row.style)), ("Angle", number(row.angle)), ("Offset", number(row.offset)), ("Anchors", json(&row.anchors))];
        authoring.extend(row.lock.map(|lock| ("Lock", number(lock))));
        write(x, Row { id, on: &row.on, kind: "Dimension", name: &row.name, style: &row.style, record: json(row), authoring }, &views);
    }
    for (id, row) in &model.tags {
        let authoring = vec![("Style", label(&row.style)), ("Element", label(&row.element)), ("Category", label(&format!("{:?}", row.category))), ("Offset", json(&row.offset))];
        write(x, Row { id, on: &row.on, kind: "Tag", name: "", style: &row.style, record: json(row), authoring }, &views);
    }
    for (id, row) in &model.text_notes {
        let authoring = vec![("Style", label(&row.style)), ("Position", json(&row.position)), ("Rotation", number(row.rotation))];
        write(x, Row { id, on: &row.on, kind: "TextNote", name: "", style: &row.style, record: json(row), authoring }, &views);
    }
    for (id, row) in &model.leaders {
        let authoring = vec![("Style", label(&row.style)), ("Anchor", json(&row.anchor)), ("Offset", json(&row.offset))];
        write(x, Row { id, on: &row.on, kind: "Leader", name: "", style: &row.style, record: json(row), authoring }, &views);
    }
}
