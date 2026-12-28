//! 🧮️ The geometry commands on the selected features: buffer, simplify, convex hull, centroid, union, intersection and
//! difference. Each publishes once, so one undo step reverts it; new features take the attributes and style of the first
//! selected source, a combination of regions those of the first selected region.

use super::*;
use crate::editor::gis2d::geometry::operations::{Geometry, LonLat, Operation, Output, Refusal, Shape, Task};

/// 📏️ The buffer distance in metres when none is given.
pub const DEFAULT_BUFFER_METRES: f64 = 100.0;
/// 📏️ The simplification tolerance in metres when none is given.
pub const DEFAULT_SIMPLIFY_METRES: f64 = 10.0;

/// 🔔️ The refusals of the geometry commands: code, English and German text.
pub const REFUSALS: [(&str, &str, &str); 9] = [
    ("gis.map.geometry-selection", "Select something this command can use: any features for a buffer, hull or centroids, two or more regions to unite, intersect or subtract, routes or regions to simplify.", "Wähle etwas aus, das der Befehl verwenden kann: beliebige Objekte für Puffer, Hülle oder Schwerpunkte, mindestens zwei Regionen zum Vereinigen, Schneiden oder Abziehen, Routen oder Regionen zum Vereinfachen."),
    ("gis.map.geometry-vertices", "The selection has too many vertices. Select less, or simplify it first; a buffer takes up to 2000 segments.", "Die Auswahl hat zu viele Stützpunkte. Wähle weniger aus oder vereinfache sie zuerst; ein Puffer nimmt bis zu 2000 Abschnitte."),
    ("gis.map.geometry-complex", "The outlines cross too often to be computed. Simplify them first.", "Die Umrisse kreuzen sich zu oft, um sie zu berechnen. Vereinfache sie zuerst."),
    ("gis.map.geometry-parts", "The result would have more than 256 parts. Select less.", "Das Ergebnis hätte mehr als 256 Teile. Wähle weniger aus."),
    ("gis.map.geometry-distance", "Give a buffer from 1 to 1000000 metres, or a tolerance above 0 and up to 1000000 metres.", "Gib einen Puffer von 1 bis 1000000 Metern an oder eine Toleranz über 0 und bis 1000000 Meter."),
    ("gis.map.geometry-extent", "The selection spans more than half the globe or reaches a pole.", "Die Auswahl umspannt mehr als den halben Globus oder reicht an einen Pol."),
    ("gis.map.geometry-empty", "The result has no area: the regions do not overlap, or nothing remains.", "Das Ergebnis hat keine Fläche: Die Regionen überlappen nicht, oder es bleibt nichts übrig."),
    ("gis.map.geometry-unchanged", "No vertex is within the tolerance, so there is nothing to simplify.", "Kein Stützpunkt liegt innerhalb der Toleranz, es gibt nichts zu vereinfachen."),
    ("gis.map.geometry-flat", "A convex hull needs at least three points that do not lie on one line.", "Eine konvexe Hülle braucht mindestens drei Punkte, die nicht auf einer Linie liegen."),
];

fn geometry_refusal(refused: Refusal) -> Fault {
    let (code, english, _) = REFUSALS[match refused {
        Refusal::Selection => 0,
        Refusal::TooManyVertices => 1,
        Refusal::TooComplex => 2,
        Refusal::TooManyParts => 3,
        Refusal::Distance => 4,
        Refusal::Extent => 5,
        Refusal::Empty => 6,
        Refusal::Unchanged => 7,
        Refusal::Flat => 8,
    }];
    refusal(code, english)
}

/// 🧵️ The stored vertices with a place, a repeated closing vertex of a ring set aside.
fn stored(value: Option<&DslValue>, closed: bool) -> (Vec<DslValue>, Vec<LonLat>, bool) {
    let (mut values, mut places): (Vec<DslValue>, Vec<LonLat>) = value.and_then(DslValue::as_array).into_iter().flatten().filter_map(|vertex| lon_lat(vertex).filter(|[lon, lat]| on_globe(*lon, *lat)).map(|place| (vertex.clone(), place))).unzip();
    let repeated = closed && places.len() > 1 && places.first() == places.last();
    if repeated {
        values.pop();
        places.pop();
    }
    (values, places, repeated)
}

fn ring_key(data: &[(String, DslValue)]) -> &'static str {
    if entry_value(data, "ring").is_some() { "ring" } else { "points" }
}

fn holes(data: &[(String, DslValue)]) -> Vec<DslValue> {
    entry_value(data, "holes").and_then(DslValue::as_array).map(<[DslValue]>::to_vec).unwrap_or_default()
}

fn geometry(collection: &str, feature: &MapFeature) -> Option<Geometry> {
    let data = data_entries(feature);
    match collection {
        "positions" => {
            let (lon, lat) = (entry_value(&data, "lon")?.as_f64()?, entry_value(&data, "lat")?.as_f64()?);
            on_globe(lon, lat).then_some(Geometry::Point([lon, lat]))
        }
        "routes" => Some(stored(entry_value(&data, "points"), false).1).filter(|path| !path.is_empty()).map(Geometry::Line),
        _ => {
            let outer = stored(entry_value(&data, ring_key(&data)), true).1;
            let holes = holes(&data).iter().map(|hole| stored(Some(hole), true).1).filter(|hole| hole.len() > 2).collect();
            (outer.len() > 2).then_some(Geometry::Area(Shape { outer, holes }))
        }
    }
}

/// ⏳️ One geometry command in bounded steps over an unchanging document.
pub struct GeometryJob {
    sources: Vec<(&'static str, String)>,
    styled: usize,
    task: Task,
}

impl GeometryJob {
    /// 🚪️ Reads the selected features in selection order.
    pub fn prepare(document: &GisMapSnapshot, operation: Operation, selected: &[String]) -> Result<Self, Fault> {
        let mut sources = Vec::new();
        let mut input = Vec::new();
        for id in selected {
            let found = GIS_MAP_FEATURE_COLLECTIONS.iter().find_map(|(collection, _, _, _)| collection_features(document, collection)?.iter().find(|feature| &feature.id == id).map(|feature| (*collection, feature)));
            if let Some((collection, geometry)) = found.and_then(|(collection, feature)| geometry(collection, feature).map(|geometry| (collection, geometry))) {
                sources.push((collection, id.clone()));
                input.push(geometry);
            }
        }
        let combines = matches!(operation, Operation::Union | Operation::Intersection | Operation::Difference);
        let styled = sources.iter().position(|(collection, _)| combines && *collection == "regions").unwrap_or_default();
        let task = Task::new(operation, &input).map_err(geometry_refusal)?;
        Ok(Self { sources, styled, task })
    }

    /// 👣️ Advances by about `budget` edges; `Some` with the document edit once finished.
    pub fn step(&mut self, document: &GisMapSnapshot, budget: usize) -> Result<Option<Emit<GisMapMutation, NoConfigMutation>>, Fault> {
        let Some(output) = self.task.step(budget).map_err(geometry_refusal)? else { return Ok(None) };
        Ok(Some(Emit::mutations(self.operations(document, output))))
    }

    fn source<'a>(&self, document: &'a GisMapSnapshot, at: usize) -> Option<(&'static str, &'a MapFeature)> {
        let (collection, id) = self.sources.get(at)?;
        collection_features(document, collection)?.iter().find(|feature| &feature.id == id).map(|feature| (*collection, feature))
    }

    fn operations(&self, document: &GisMapSnapshot, output: Output) -> Vec<GisMapMutation> {
        let attributes = |at: usize| self.source(document, at).map(|(_, feature)| data_entries(feature)).unwrap_or_default().into_iter().filter(|(key, _)| !["id", "lon", "lat", "points", "ring", "holes"].contains(&key.as_str()));
        match output {
            Output::Regions(shapes) => {
                let ring = |ring: &[LonLat]| DslValue::from(&json!(ring));
                created(document, "regions", "region", shapes.iter().map(|shape| {
                    let mut geometry = vec![("ring".to_string(), ring(&shape.outer))];
                    if !shape.holes.is_empty() {
                        geometry.push(("holes".to_string(), DslValue::Array(shape.holes.iter().map(|hole| ring(hole)).collect())));
                    }
                    attributes(self.styled).chain(geometry).collect()
                }))
            }
            Output::Positions(places) => created(document, "positions", "position", places.into_iter().map(|(at, [lon, lat])| attributes(at).chain([("lon".to_string(), DslValue::float(lon)), ("lat".to_string(), DslValue::float(lat))]).collect())),
            Output::Retained(retained) => retained.into_iter().filter_map(|(at, kept)| self.source(document, at).map(|source| (source, kept))).flat_map(|((collection, feature), kept)| thinned(collection, feature, &kept)).collect(),
        }
    }
}

/// 🆕️ One `create-<noun>` per payload, appended under fresh ids.
fn created(document: &GisMapSnapshot, collection: &str, prefix: &str, payloads: impl Iterator<Item = Vec<(String, DslValue)>>) -> Vec<GisMapMutation> {
    let existing = collection_features(document, collection).unwrap_or_default();
    let mut taken = taken_ids(document);
    let mut ordinal = 0;
    payloads
        .enumerate()
        .filter_map(|(at, payload)| {
            let id = fresh_id(&mut taken, prefix, &mut ordinal);
            let data = DslValue::Object(std::iter::once(("id".to_string(), DslValue::String(id.clone()))).chain(payload).collect());
            create_operation(collection, existing.len() + at, MapFeature { id, data })
        })
        .collect()
}

/// ✂️ The property edits keeping the retained vertices of a route, or of a region's outer ring and holes.
fn thinned(collection: &str, feature: &MapFeature, kept: &[Vec<usize>]) -> Vec<GisMapMutation> {
    let data = data_entries(feature);
    let closed = collection == "regions";
    let key = if closed { ring_key(&data) } else { "points" };
    let keep = |value: Option<&DslValue>, indices: &[usize]| {
        let (values, _, repeated) = stored(value, closed);
        let mut vertices: Vec<DslValue> = indices.iter().filter_map(|&index| values.get(index).cloned()).collect();
        if repeated {
            vertices.extend(vertices.first().cloned());
        }
        DslValue::Array(vertices)
    };
    let mut operations = Vec::new();
    operations.extend(kept.first().and_then(|indices| changed_property_operation(collection, feature, &data, key, keep(entry_value(&data, key), indices))));
    if kept.len() > 1 {
        let holes = holes(&data).into_iter().filter(|hole| stored(Some(hole), true).1.len() > 2).zip(&kept[1..]).map(|(hole, indices)| keep(Some(&hole), indices)).collect();
        operations.extend(changed_property_operation(collection, feature, &data, "holes", DslValue::Array(holes)));
    }
    operations
}

/// 🏁️ The whole document edit of one geometry command.
pub fn apply(document: &GisMapSnapshot, operation: Operation, selected: &[String]) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
    let mut job = GeometryJob::prepare(document, operation, selected)?;
    loop {
        if let Some(emit) = job.step(document, usize::MAX - 1)? {
            return Ok(emit);
        }
    }
}

//#region 🔖️Commands
pub mod buffer_selection {
    use super::*;

    /// 🛟️ Buffers the selected features by `distance` metres. Like `deleteSelection`, the dispatchers that hold the selection pass it to [`super::apply`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "buffer-selection")]
    pub struct BufferSelection {
        pub distance: f64,
    }

    pub fn handle(_payload: &BufferSelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}

pub mod simplify_selection {
    use super::*;

    /// ✂️ Thins the selected routes and regions within `tolerance` metres. Like `deleteSelection`, the dispatchers that hold the selection pass it to [`super::apply`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "simplify-selection")]
    pub struct SimplifySelection {
        pub tolerance: f64,
    }

    pub fn handle(_payload: &SimplifySelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}

pub mod hull_selection {
    use super::*;

    /// 📐️ Adds the convex hull of the selection as a region. Like `deleteSelection`, the dispatchers that hold the selection pass it to [`super::apply`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "hull-selection")]
    pub struct HullSelection {}

    pub fn handle(_payload: &HullSelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}

pub mod centroid_selection {
    use super::*;

    /// ⚖️ Adds the centroids of the selection as positions. Like `deleteSelection`, the dispatchers that hold the selection pass it to [`super::apply`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "centroid-selection")]
    pub struct CentroidSelection {}

    pub fn handle(_payload: &CentroidSelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}

pub mod unite_selection {
    use super::*;

    /// 🔗️ Adds the union of the selected regions. Like `deleteSelection`, the dispatchers that hold the selection pass it to [`super::apply`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "unite-selection")]
    pub struct UniteSelection {}

    pub fn handle(_payload: &UniteSelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}

pub mod intersect_selection {
    use super::*;

    /// ✖️ Adds what all selected regions share. Like `deleteSelection`, the dispatchers that hold the selection pass it to [`super::apply`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "intersect-selection")]
    pub struct IntersectSelection {}

    pub fn handle(_payload: &IntersectSelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}

pub mod subtract_selection {
    use super::*;

    /// ➖️ Adds the first selected region without the others. Like `deleteSelection`, the dispatchers that hold the selection pass it to [`super::apply`].
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "subtract-selection")]
    pub struct SubtractSelection {}

    pub fn handle(_payload: &SubtractSelection, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️Commands
