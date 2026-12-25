#!/usr/bin/env python3
"""🖇️ Applies the large-offset underlay edits to the private copy; every replacement must match exactly once."""
from pathlib import Path

A = Path.home() / ".frz/features1223-r1/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
U = A / "🚪️io/📥️import/🖇️underlay"
P = U / "📋️plan/🦀️.rs"
C = A / "✏️editor/🎮️commands/🖇️underlays/🦀️.rs"


def edit(path, old, new):
    text = path.read_text()
    assert text.count(old) == 1, f"{text.count(old)} matches in {path.relative_to(A)}: {old[:80]!r}"
    path.write_text(text.replace(old, new))


edit(P, "leaves::{create_underlay::CreateUnderlay,", "leaves::{set_site::SetSite, create_underlay::CreateUnderlay,")
edit(P, "values::{AnnotationHost, Point2, UnderlayContent};", """values::{AnnotationHost, Georeference, Point2, Point3, UnderlayContent, ViewKind};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Assigned;
use semio_s_artifact_bim_model_georeference::standards::v1::subsets::any::schema::inferences::georeference::{local_of, site_of, to_map, to_site, MapPoint};""")
edit(P, "snapshot::{ModelSnapshot, Underlay, ", "snapshot::{Building, ModelSnapshot, Site, Underlay, ")
edit(P, """pub const ORIGIN_REACH: f64 = 1000.0;
""", """pub const ORIGIN_REACH: f64 = 1000.0;
/// 📏️ The distance from its file origin from which a drawing stands in map coordinates, in metres.
pub const MAP_DISTANCE: f64 = 10_000.0;
/// 🏷️ The coordinate reference system of a georeference whose file names none.
pub const UNNAMED_CRS: &str = "unknown";

/// ✅️ Code, English and German text of the notices of a drawing that stands in map coordinates, then the same rows for a document that is getting full.
pub const PLACED_NOTICES: [(&str, &str, &str); 6] = [
    ("bim.underlay.imported-georeference-created", concat!(english!(placed), " ", english!(created)), concat!(german!(placed), " ", german!(created))),
    ("bim.underlay.imported-georeference-aligned", concat!(english!(placed), " ", english!(aligned)), concat!(german!(placed), " ", german!(aligned))),
    ("bim.underlay.imported-far", concat!(english!(placed), " ", english!(far)), concat!(german!(placed), " ", german!(far))),
    ("bim.underlay.imported-georeference-created-full", concat!(english!(placed), " ", english!(created), " ", english!(full)), concat!(german!(placed), " ", german!(created), " ", german!(full))),
    ("bim.underlay.imported-georeference-aligned-full", concat!(english!(placed), " ", english!(aligned), " ", english!(full)), concat!(german!(placed), " ", german!(aligned), " ", german!(full))),
    ("bim.underlay.imported-far-full", concat!(english!(placed), " ", english!(far), " ", english!(full)), concat!(german!(placed), " ", german!(far), " ", german!(full))),
];
""")
edit(P, """    (full) => { "The document is {percent} % full, its history included. Deleting an underlay does not change that." };
}""", """    (full) => { "The document is {percent} % full, its history included. Deleting an underlay does not change that." };
    (placed) => { "{kind} imported. Lines: {lines}. Left out: {left}." };
    (created) => { "The drawing is in map coordinates: the offset {eastings} m east, {northings} m north was stored in the georeference of the site. Name its coordinate system there." };
    (aligned) => { "The drawing was placed through the georeference of the site." };
    (far) => { "The drawing lies far from the model and was placed in the middle of the window; its own coordinates are kept in the file. If the scale is not in the file, calibrate." };
}""")
edit(P, """    (full) => { "Das Dokument ist zu {percent} % voll, der Verlauf mitgezählt. Das Löschen einer Unterlage ändert daran nichts." };
}""", """    (full) => { "Das Dokument ist zu {percent} % voll, der Verlauf mitgezählt. Das Löschen einer Unterlage ändert daran nichts." };
    (placed) => { "{kind} importiert. Linien: {lines}. Nicht übernommen: {left}." };
    (created) => { "Die Zeichnung liegt in Landeskoordinaten: der Versatz {eastings} m Ost, {northings} m Nord wurde in der Georeferenz des Grundstücks gespeichert. Benennen Sie dort das Koordinatensystem." };
    (aligned) => { "Die Zeichnung wurde über die Georeferenz des Grundstücks platziert." };
    (far) => { "Die Zeichnung liegt weit vom Modell entfernt und wurde in die Fenstermitte gesetzt; ihre eigenen Koordinaten bleiben in der Datei. Steht der Maßstab nicht in der Datei, bitte kalibrieren." };
}""")

text = P.read_text()
start = text.index("/// 📍️ The file origin at 0,0 for a drawing in a known unit")
end = text.index("/// 🧱️ The chunk and file rows of `imported`")
P.write_text(text[:start] + '''/// 🗺️ How a new underlay relates to map coordinates.
#[derive(Clone, Debug, PartialEq)]
pub enum Map {
    Local,
    Far,
    Aligned,
    Created { site: String, reference: Georeference },
}

/// 🧭️ Where a new underlay goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    pub position: Point2,
    pub rotation: f64,
    pub scale: f64,
    pub map: Map,
}

/// 📐️ The offset and bounds of the content, in file units or pixels.
fn frame(content: &UnderlayContent) -> ([f64; 2], [f64; 2], [f64; 2]) {
    match content {
        UnderlayContent::Drawing { offset, bounds, .. } => ([offset.x, offset.y], [bounds.min.x, bounds.min.y], [bounds.max.x, bounds.max.y]),
        UnderlayContent::Picture { width, height, .. } => ([0.0, 0.0], [0.0, 0.0], [f64::from(*width), f64::from(*height)]),
    }
}

/// 📏️ Whether the middle of the content lies in map coordinates.
fn distant(scale: f64, min: [f64; 2], max: [f64; 2]) -> bool {
    (scale * (min[0] + max[0]) / 2.0).hypot(scale * (min[1] + max[1]) / 2.0) >= MAP_DISTANCE
}

/// 🏡️ The site, with its id, and the building a plan underlay on `target` stands in; none for a section or elevation.
fn ground<'a>(snapshot: &'a ModelSnapshot, target: &AnnotationHost) -> Option<(&'a str, &'a Site, &'a Building)> {
    let storey = match target {
        AnnotationHost::Storey { storey } => storey,
        AnnotationHost::View { view } => snapshot.views.get(view).filter(|row| matches!(row.kind, ViewKind::Plan | ViewKind::CeilingPlan))?.storey.as_ref()?,
    };
    let building = snapshot.buildings.get(&snapshot.storeys.get(storey)?.building)?;
    let (id, site) = snapshot.sites.iter().find(|(id, _)| **id == building.site)?;
    Some((id.as_str(), site, building))
}

/// 🌐️ The placement that puts the file coordinates, read as map coordinates in metres, through `reference` into the building.
fn through(reference: &Georeference, building: &Building, metres: f64, offset: [f64; 2], map: Map) -> Option<Placement> {
    let site = to_site(reference, MapPoint { easting: metres * offset[0], northing: metres * offset[1], height: reference.height })?;
    let local = local_of(building.origin, building.rotation, 0.0, site);
    Some(Placement { position: Point2 { x: local.x, y: local.y }, rotation: -(reference.rotation + building.rotation), scale: metres / reference.scale, map })
}

/// 📍️ Where `imported` goes on `target`: the file origin at 0,0 for a drawing in a known unit that lands near `centre`; else through the georeference of the site when that lands it near; else, for a drawing in map coordinates
/// on a site without a georeference, through a new one that puts its middle at `centre`; else the middle of the content at `centre`.
pub fn placement(snapshot: &ModelSnapshot, imported: &Imported, target: &AnnotationHost, centre: [f64; 2]) -> Placement {
    let scale = default_scale(imported);
    let (offset, min, max) = frame(&imported.content);
    let gap = |axis: usize| (scale * min[axis] - centre[axis]).max(centre[axis] - scale * max[axis]).max(0.0);
    let known = imported.kind == Kind::Dxf && imported.unit_metres.is_some();
    let own = known && gap(0).hypot(gap(1)) <= ORIGIN_REACH;
    if let Some((id, site, building)) = ground(snapshot, target).filter(|_| known && !own) {
        let point = site_of(building.origin, building.rotation, 0.0, Point3 { x: centre[0], y: centre[1], z: 0.0 });
        let found = match &site.georeference {
            Some(reference) => {
                let at = to_map(reference, point);
                let away = |axis: usize, at: f64| (scale * min[axis] - at).max(at - scale * max[axis]).max(0.0);
                through(reference, building, scale, offset, Map::Aligned).filter(|_| away(0, at.easting).hypot(away(1, at.northing)) <= ORIGIN_REACH * reference.scale)
            }
            None if distant(scale, min, max) => {
                let middle = |axis: usize| scale * (min[axis] + max[axis]) / 2.0;
                let reference = Georeference { crs: UNNAMED_CRS.to_string(), description: String::new(), geodetic_datum: String::new(), vertical_datum: String::new(), map_projection: String::new(), map_zone: String::new(), eastings: (middle(0) - point.x).round(), northings: (middle(1) - point.y).round(), height: 0.0, rotation: 0.0, scale: 1.0 };
                through(&reference, building, scale, offset, Map::Created { site: id.to_string(), reference: reference.clone() })
            }
            None => None,
        };
        if let Some(found) = found {
            return found;
        }
    }
    let at = |axis: usize| if own { scale * offset[axis] } else { centre[axis] - scale * ((min[axis] + max[axis]) / 2.0 - offset[axis]) };
    let map = if !own && matches!(imported.content, UnderlayContent::Drawing { .. }) && distant(scale, min, max) { Map::Far } else { Map::Local };
    Placement { position: Point2 { x: at(0), y: at(1) }, rotation: 0.0, scale, map }
}

/// 📣️ The notice of a drawing in map coordinates, none for one placed like any other.
pub fn placed_notice(imported: &Imported, map: &Map, percent: usize) -> Option<(&'static str, Vec<(&'static str, String)>)> {
    let mut values = vec![("kind", imported.kind.name().to_string()), ("lines", imported.segments.to_string()), ("left", (imported.skipped + imported.hidden + imported.layout).to_string())];
    let row = match map {
        Map::Local => return None,
        Map::Created { reference, .. } => {
            values.extend([("eastings", format!("{:.0}", reference.eastings)), ("northings", format!("{:.0}", reference.northings))]);
            0
        }
        Map::Aligned => 1,
        Map::Far => 2,
    };
    if percent < FULL_PERCENT {
        return Some((PLACED_NOTICES[row].0, values));
    }
    values.push(("percent", percent.to_string()));
    Some((PLACED_NOTICES[row + PLACED_NOTICES.len() / 2].0, values))
}

/// 🧷️ The position that keeps the file coordinates of a drawing in map coordinates where they are when a new version replaces it; else the position it has.
fn kept_position(snapshot: &ModelSnapshot, record: &Underlay, imported: &Imported) -> Point2 {
    let Some(UnderlayContent::Drawing { unit_metres: before, offset: old, bounds, .. }) = snapshot.underlay_files.get(&record.file).map(|file| &file.content) else { return record.position };
    let UnderlayContent::Drawing { unit_metres: after, offset: new, bounds: next, .. } = &imported.content else { return record.position };
    let metres = before.unwrap_or(1.0);
    if before != after || !distant(metres, [bounds.min.x, bounds.min.y], [bounds.max.x, bounds.max.y]) || !distant(metres, [next.min.x, next.min.y], [next.max.x, next.max.y]) {
        return record.position;
    }
    let ((sin, cos), x, y) = (record.rotation.sin_cos(), record.scale * (new.x - old.x), record.scale * (new.y - old.y));
    Point2 { x: record.position.x + cos * x - sin * y, y: record.position.y + sin * x + cos * y }
}

''' + text[end:])

edit(P, "/// 🖇️ One gesture that places a read file on `target` as underlay `id`, above the existing ones, in the middle of the window at `centre`.", "/// 🖇️ One gesture that places a read file on `target` as underlay `id`, above the existing ones, where [`placement`] says, with the georeference it needs.")
edit(P, """    let scale = default_scale(imported);
    let order""", """    let Placement { position, rotation, scale, map } = placement(snapshot, imported, &target, centre);
    let order""")
edit(P, "position: position(imported, scale, centre), rotation: 0.0, scale,", "position, rotation, scale,")
edit(P, """    let mut rows = content_rows(snapshot, imported, &BTreeSet::new())?;
    rows.push(ModelMutation::CreateUnderlay""", """    let mut rows = content_rows(snapshot, imported, &BTreeSet::new())?;
    if let Map::Created { site, reference } = map {
        rows.push(ModelMutation::SetSite(SetSite { id: site, name: None, latitude: None, longitude: None, elevation: None, true_north: None, boundary: None, georeference: Some(Assigned::new(Some(reference))) }));
    }
    rows.push(ModelMutation::CreateUnderlay""")
edit(P, """    let leaves = old != imported.key""", """    let position = kept_position(snapshot, record, imported);
    let leaves = old != imported.key""")
edit(P, "source: Some(source.to_string()), position: None,", "source: Some(source.to_string()), position: (position != record.position).then_some(position),")
edit(P, "underlay: Underlay { file: imported.key.clone(), source: source.to_string(), ..record.clone() }", "underlay: Underlay { file: imported.key.clone(), source: source.to_string(), position, ..record.clone() }")

edit(C, "import::underlay::{gesture, import_room, notice,", "import::underlay::{gesture, import_room, notice, placed_notice, placement,")
edit(C, """        let source = imported.kind.name();
        let rows""", """        let source = imported.kind.name();
        let mut map = None;
        let rows""")
edit(C, """            gesture(snapshot, imported, &id, on, &self.target.name, source, [self.target.x, self.target.y])""", """            map = Some(placement(snapshot, imported, &on, [self.target.x, self.target.y]).map);
            gesture(snapshot, imported, &id, on, &self.target.name, source, [self.target.x, self.target.y])""")
edit(C, """        let (code, values) = notice(imported, percent);""", """        let (code, values) = map.and_then(|map| placed_notice(imported, &map, percent)).unwrap_or_else(|| notice(imported, percent));""")

N = A / "✏️editor/🎮️commands/🖇️underlays/📢️notices/🦀️.rs"
rows = "".join(
    f'        ("bim.underlay.imported-{code}{suffix}", placed(|labels| labels.fault_underlay_{label}, {full})),\n'
    for suffix, full in (("", "false"), ("-full", "true"))
    for code, label in (("georeference-created", "placed_created"), ("georeference-aligned", "placed_aligned"), ("far", "placed_far"))
)
edit(N, """        ("bim.underlay.too-large-to-record",""", rows + """        ("bim.underlay.too-large-to-record",""")
edit(N, """/// 📣️ The notice of every code""", """/// 🌐️ The success text of a drawing in map coordinates, what became of its coordinates and, for a document that is getting full, how full.
fn placed(outcome: fn(&BimLabels) -> LabelText, full: bool) -> LocalizedLabel {
    let sentences = |labels: &BimLabels| {
        let text = format!("{} {}", labels.fault_underlay_placed.as_str(), outcome(labels).as_str());
        if full { format!("{text} {}", labels.fault_underlay_left_full.as_str()) } else { text }
    };
    LocalizedLabel::native(&sentences(&BimLabels::NATIVE_EN), &sentences(&BimLabels::NATIVE_DE))
}

/// 📣️ The notice of every code""")

import re
L = A / "✏️editor/🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs"
source = P.read_text()
macros = {language: source[source.index(f"macro_rules! {language} {{"):].split("\n}\n")[0] for language in ("english", "german")}
labels = ""
for name, key in (("placed", "placed"), ("placed_created", "created"), ("placed_aligned", "aligned"), ("placed_far", "far")):
    english, german = (re.search(rf'\({key}\) => \{{ "(.*)" \}};', macros[language]).group(1) for language in ("english", "german"))
    labels += f'    fault_underlay_{name}: "{english}", "{german}";\n'
line = next(row for row in L.read_text().splitlines(True) if row.startswith("    fault_underlay_left_full:"))
edit(L, line, line + labels)

T = A / "✏️editor/🧪️tests/🖇️underlays/🦀️.rs"
edit(T, "importer::NOTICES.iter());", "importer::NOTICES.iter()).chain(importer::PLACED_NOTICES.iter());")

M = A / "👁️viewer/📦️packages/🦀️rust/Cargo.toml"
line = 'semio-s-artifact-bim-model-authored = { path = "../../../🧬️schema/📏️authored/📦️packages/🦀️rust" }\n'
edit(M, line, line + 'semio-s-artifact-bim-model-georeference = { path = "../../../🧬️schema/💡️inferences/🌐️georeference/📦️packages/🦀️rust" }\n')
print("applied")
