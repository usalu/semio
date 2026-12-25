#!/usr/bin/env python3
"""📍️ Applies the ring-origin and IFC large-offset edits to the private copy; every replacement must match exactly once."""
from pathlib import Path

A = Path.home() / ".frz/features1223-r1/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
S = A / "🧬️schema"
I = S / "💡️inferences"
IO = A / "🚪️io"


def edit(path, old, new):
    text = path.read_text()
    assert text.count(old) == 1, f"{text.count(old)} matches in {path.relative_to(A)}: {old[:80]!r}"
    path.write_text(text.replace(old, new))


edit(S / "📸️snapshot/✅️validity/🦀️.rs", """    (0..count)
        .map(|index| {
            let (from, to) = (&outline[index], &outline[(index + 1) % count]);
            (from.point.x * to.point.y - to.point.x * from.point.y) / 2.0 + segment_area(from, to)
        })""", """    let Some(origin) = outline.first().map(|vertex| vertex.point) else { return 0.0 };
    (0..count)
        .map(|index| {
            let (from, to) = (&outline[index], &outline[(index + 1) % count]);
            side(origin, from.point, to.point) / 2.0 + segment_area(from, to)
        })""")

edit(S / "🧬️mutations/🗺️set-site/🔺️diff/🦀️.rs", """    let area: f64 = points.iter().zip(points.iter().cycle().skip(1)).map(|(from, to)| from.x * to.y - to.x * from.y).sum();
""", """    let Some(origin) = points.first() else { return false };
    let area: f64 = points.iter().zip(points.iter().cycle().skip(1)).map(|(from, to)| (from.x - origin.x) * (to.y - origin.y) - (to.x - origin.x) * (from.y - origin.y)).sum();
""")

for mutation in ("🛋️create-space", "🪑️set-space"):
    edit(S / f"🧬️mutations/{mutation}/🔺️diff/🦀️.rs", """    outline.iter().zip(outline.iter().cycle().skip(1)).map(|(from, to)| from.point.x * to.point.y - to.point.x * from.point.y).sum::<f64>() / 2.0
""", """    let Some(origin) = outline.first().map(|vertex| vertex.point) else { return 0.0 };
    outline.iter().zip(outline.iter().cycle().skip(1)).map(|(from, to)| (from.point.x - origin.x) * (to.point.y - origin.y) - (to.point.x - origin.x) * (from.point.y - origin.y)).sum::<f64>() / 2.0
""")

PAIRS = """    let Some(&o) = ring.first() else { return 0.0 };
    ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| (a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1])).sum::<f64>()"""
ABSOLUTE = "    ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>()"
edit(I / "☀️sun/🌑️shadows/🦀️.rs", ABSOLUTE + " / 2.0\n", PAIRS + " / 2.0\n")
edit(A / "✏️editor/🧵️gestures/📐️plane/🦀️.rs", ABSOLUTE + " / 2.0\n", PAIRS + " / 2.0\n")
edit(A / "✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs", ABSOLUTE + ".abs() / 2.0\n", PAIRS + ".abs() / 2.0\n")

edit(A / "✏️editor/🧵️gestures/📏️annotate/🖊️drafted/🦀️.rs", """    points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.0
""", """    let Some(&o) = points.first() else { return 0.0 };
    points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])).sum::<f64>() / 2.0
""")

edit(I / "🌡️energy-envelope/🦀️.rs", """    (0..ring.len()).map(|index| (ring[index][0] * ring[(index + 1) % ring.len()][1] - ring[(index + 1) % ring.len()][0] * ring[index][1]) / 2.0).sum()
""", """    let Some(&o) = ring.first() else { return 0.0 };
    (0..ring.len())
        .map(|index| {
            let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
            ((a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1])) / 2.0
        })
        .sum()
""")

edit(I / "🖼️view-linework/🪓️cut/🦀️.rs", """    let count = ring.len();
    (0..count).map(|index| ring[index][0] * ring[(index + 1) % count][1] - ring[(index + 1) % count][0] * ring[index][1]).sum::<f64>() / 2.0
""", """    let count = ring.len();
    let Some(&o) = ring.first() else { return 0.0 };
    (0..count)
        .map(|index| {
            let (a, b) = (ring[index], ring[(index + 1) % count]);
            (a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1])
        })
        .sum::<f64>()
        / 2.0
""")

edit(I / "🪑️components/🦀️.rs", """    (0..count).map(|index| ring[index].x * ring[(index + 1) % count].y - ring[(index + 1) % count].x * ring[index].y).sum::<f64>() / 2.0
""", """    let Some(o) = ring.first() else { return 0.0 };
    (0..count)
        .map(|index| {
            let (a, b) = (&ring[index], &ring[(index + 1) % count]);
            (a.x - o.x) * (b.y - o.y) - (b.x - o.x) * (a.y - o.y)
        })
        .sum::<f64>()
        / 2.0
""")

edit(I / "🖊️detailing/🦀️.rs", """    let bulge = if edges().map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() < 0.0 { -SCALLOP } else { SCALLOP };
""", """    let o = ring.first().copied().unwrap_or_default();
    let bulge = if edges().map(|(a, b)| (a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1])).sum::<f64>() < 0.0 { -SCALLOP } else { SCALLOP };
""")

edit(I / "🧱️wall-layout/🔗️joins/🦀️.rs", """    (0..polygon.len()).map(|index| cross(polygon[index] - Point::new(0.0, 0.0), polygon[(index + 1) % polygon.len()] - Point::new(0.0, 0.0))).sum::<f64>() / 2.0
""", """    let Some(&origin) = polygon.first() else { return 0.0 };
    (0..polygon.len()).map(|index| cross(polygon[index] - origin, polygon[(index + 1) % polygon.len()] - origin)).sum::<f64>() / 2.0
""")

edit(I / "🧊️element-solids/🪜️stairs/🦀️.rs", """    (0..polygon.len()).map(|index| cross(polygon[index] - Point::ZERO, polygon[(index + 1) % polygon.len()] - Point::ZERO)).sum::<f64>() / 2.0
""", """    let Some(&origin) = polygon.first() else { return 0.0 };
    (0..polygon.len()).map(|index| cross(polygon[index] - origin, polygon[(index + 1) % polygon.len()] - origin)).sum::<f64>() / 2.0
""")

edit(I / "🧊️element-solids/🧱️walls/🦀️.rs", """        let (area, first) = (0..ring.len()).fold((0.0, 0.0), |(area, first), i| {
            let (a, b) = (ring[i].point, ring[(i + 1) % ring.len()].point);
            let cross = a.x * b.y - b.x * a.y;
            (area + cross / 2.0, first + (a.x + b.x) * cross / 6.0)
        });
""", """        let Some(o) = ring.first().map(|vertex| vertex.point) else { return (0.0, 0.0) };
        let (area, local) = (0..ring.len()).fold((0.0, 0.0), |(area, first), i| {
            let (a, b) = (ring[i].point - o, ring[(i + 1) % ring.len()].point - o);
            let cross = a.x * b.y - b.x * a.y;
            (area + cross / 2.0, first + (a.x + b.x) * cross / 6.0)
        });
        let first = local + o.x * area;
""")

edit(I / "🧊️element-solids/🧷️wall-sweeps/🦀️.rs", """    (0..polygon.len()).map(|k| polygon[k].x * polygon[(k + 1) % polygon.len()].y - polygon[(k + 1) % polygon.len()].x * polygon[k].y).sum()
""", """    let Some(o) = polygon.first() else { return 0.0 };
    (0..polygon.len())
        .map(|k| {
            let (a, b) = (&polygon[k], &polygon[(k + 1) % polygon.len()]);
            (a.x - o.x) * (b.y - o.y) - (b.x - o.x) * (a.y - o.y)
        })
        .sum()
""")

edit(IO / "📤️export/🎨️svg/✒️path/🦀️.rs", """    let twice: f64 = (0..points.len()).map(|index| points[index].0 * points[(index + 1) % points.len()].1 - points[(index + 1) % points.len()].0 * points[index].1).sum();
""", """    let Some(&o) = points.first() else { return 0.0 };
    let twice: f64 = points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| (a.0 - o.0) * (b.1 - o.1) - (b.0 - o.0) * (a.1 - o.1)).sum();
""")

G = IO / "📤️export/🌿️gbxml/📐️geometry/🦀️.rs"
edit(G, """        add_edge(&mut sum, *a, polygon[(index + 1) % polygon.len()]);
""", """        add_edge(&mut sum, sub(*a, polygon[0]), sub(polygon[(index + 1) % polygon.len()], polygon[0]));
""")
edit(G, "add_edge(&mut self.vector, point(self.next), point((self.next + 1) % self.len));", "add_edge(&mut self.vector, sub(point(self.next), point(0)), sub(point((self.next + 1) % self.len), point(0)));")

E = A / "🖌️render/🌡️envelope/🦀️.rs"
edit(E, """        let b = &polygon[(index + 1) % polygon.len()];
        sum[0] += (a.y - b.y) * (a.z + b.z);
        sum[1] += (a.z - b.z) * (a.x + b.x);
        sum[2] += (a.x - b.x) * (a.y + b.y);
""", """        let (a, b) = (from_first(polygon, a), from_first(polygon, &polygon[(index + 1) % polygon.len()]));
        sum[0] += (a[1] - b[1]) * (a[2] + b[2]);
        sum[1] += (a[2] - b[2]) * (a[0] + b[0]);
        sum[2] += (a[0] - b[0]) * (a[1] + b[1]);
""")
edit(E, """        let b = &polygon[(index + 1) % polygon.len()];
        sum[0] += a.y * b.z - a.z * b.y;
        sum[1] += a.z * b.x - a.x * b.z;
        sum[2] += a.x * b.y - a.y * b.x;
""", """        let (a, b) = (from_first(polygon, a), from_first(polygon, &polygon[(index + 1) % polygon.len()]));
        sum[0] += a[1] * b[2] - a[2] * b[1];
        sum[1] += a[2] * b[0] - a[0] * b[2];
        sum[2] += a[0] * b[1] - a[1] * b[0];
""")
edit(E, """/// 🧭️ The unit normal of a polygon by Newell's method""", """fn from_first(polygon: &[Vec3], corner: &Vec3) -> [f64; 3] {
    [corner.x - polygon[0].x, corner.y - polygon[0].y, corner.z - polygon[0].z]
}

/// 🧭️ The unit normal of a polygon by Newell's method""")

edit(I / "🧮️quantities/🦀️.rs", """    let mut volumes = vec![0.0; solid.groups.len()];
    for (triangle, group) in solid.face_groups.iter().enumerate() {
        let [a, b, c] = [vertex(solid.indices[3 * triangle]), vertex(solid.indices[3 * triangle + 1]), vertex(solid.indices[3 * triangle + 2])];
""", """    let mut volumes = vec![0.0; solid.groups.len()];
    let origin = solid.indices.first().map_or([0.0; 3], |&index| vertex(index));
    for (triangle, group) in solid.face_groups.iter().enumerate() {
        let [a, b, c] = [0, 1, 2].map(|corner| {
            let at = vertex(solid.indices[3 * triangle + corner]);
            [at[0] - origin[0], at[1] - origin[1], at[2] - origin[2]]
        });
""")

edit(I / "🧊️element-solids/🌀️mep/🦀️.rs", """    let volume: f64 = triangles.iter().map(|[a, b, c]| dot3(*a, cross3(*b, *c)) / 6.0).sum();
""", """    let origin = start[0];
    let volume: f64 = triangles
        .iter()
        .map(|triangle| {
            let [a, b, c] = triangle.map(|p| [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]]);
            dot3(a, cross3(b, c)) / 6.0
        })
        .sum();
""")

F = IO / "📥️import/🏗️ifc/🏛️spatial/🦀️.rs"
edit(F, "values::{Georeference, Phase, Point2};", "values::{Georeference, Phase, Point2, Point3};")
edit(F, "inferences::georeference::rotation_of;", "inferences::georeference::{rotation_of, to_map};")
edit(F, """        i.model.buildings.cold_insert("bldg-1".into(), Building { site: first_site, name: String::new(), origin: Point2 { x: 0.0, y: 0.0 }, rotation: 0.0, elevation: 0.0 });
        i.building_world.insert("bldg-1".into(), semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid::IDENTITY);
""", """        let world = i.site_world.get(&first_site).copied().unwrap_or(semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid::IDENTITY);
        i.model.buildings.cold_insert("bldg-1".into(), Building { site: first_site, name: String::new(), origin: Point2 { x: 0.0, y: 0.0 }, rotation: 0.0, elevation: 0.0 });
        i.building_world.insert("bldg-1".into(), world);
""")
text = F.read_text()
start = text.index("/// 🌐️ The georeference: `IfcMapConversion`")
end = text.index("/// 🏛️ Reads project, sites, buildings and storeys into the model.")
F.write_text(text[:start] + '''/// 📏️ The horizontal distance in metres from which a site placement is a map position and not a local shift.
pub const MAP_DISTANCE: f64 = 10_000.0;

/// 🏷️ The coordinate reference system of a georeference whose file names none.
pub const UNNAMED_CRS: &str = "unknown";

type Stated = ([String; 6], [Option<f64>; 6]);

/// 🗺️ The `IfcMapConversion` of the file, which maps the world coordinates shared by all sites; its target names the system when it is projected.
fn map_conversion_of(doc: &Doc<'_>) -> Option<Stated> {
    let (_, args) = doc.rows("IFCMAPCONVERSION").into_iter().next()?;
    let names = doc.follow_args(&args[1], "IFCPROJECTEDCRS").map_or_else(Default::default, |crs| [0, 1, 2, 3, 4, 5].map(|at| text(crs, at)));
    Some((names, [2, 3, 4, 5, 6, 7].map(|at| real(args, at))))
}

/// 🗺️ The `ePSet_ProjectedCRS` and `ePSet_MapConversion` of one site.
fn map_sets_of(doc: &Doc<'_>, site: u64) -> Option<Stated> {
    let (crs, conversion) = (set_of(doc, site, "ePSet_ProjectedCRS"), set_of(doc, site, "ePSet_MapConversion"));
    let names = ["Name", "Description", "GeodeticDatum", "VerticalDatum", "MapProjection", "MapZone"].map(|name| label(&crs, name).unwrap_or_default());
    let numbers = ["Eastings", "Northings", "OrthogonalHeight", "XAxisAbscissa", "XAxisOrdinate", "Scale"].map(|name| conversion.get(name).and_then(number_of));
    (!names[0].is_empty() || numbers.iter().any(Option::is_some)).then_some((names, numbers))
}

fn reference_of(([crs, description, geodetic_datum, vertical_datum, map_projection, map_zone], [eastings, northings, height, abscissa, ordinate, scale]): Stated) -> Georeference {
    let rotation = semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::snap(rotation_of(abscissa.unwrap_or(1.0), ordinate.unwrap_or(0.0)));
    Georeference { crs, description, geodetic_datum, vertical_datum, map_projection, map_zone, eastings: eastings.unwrap_or(0.0), northings: northings.unwrap_or(0.0), height: height.unwrap_or(0.0), rotation, scale: scale.filter(|scale| *scale > 0.0).unwrap_or(1.0) }
}

/// 🌍️ The world coordinate system of the model context, in which all placements stand.
fn world_system(doc: &Doc<'_>) -> semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid {
    let context = doc.rows("IFCGEOMETRICREPRESENTATIONCONTEXT").into_iter().next();
    context.and_then(|(_, args)| args.get(4).map(|system| doc.axis_placement(system))).unwrap_or(semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid::IDENTITY)
}

/// 🌐️ The georeference of every site: the map conversion of the file (else the site's property sets) applied after the site's placement in the world, which the site coordinates of the model leave out.
/// A placement at least [`MAP_DISTANCE`] away makes a georeference of its own when the file states none; a nearer one without a georeference is reported as not kept.
fn georeference(i: &mut Import<'_>) {
    let world = world_system(&i.doc);
    let conversion = map_conversion_of(&i.doc);
    let instances: BTreeMap<String, u64> = i.doc.rows("IFCSITE").into_iter().filter_map(|(instance, _)| Some((i.ids.get(&instance.id)?.clone(), instance.id))).collect();
    let sites: Vec<String> = i.model.sites.keys().cloned().collect();
    for id in sites {
        let Some(mut row) = i.model.sites.get(&id).cloned() else { continue };
        let placed = i.site_world.get(&id).map_or(world, |site| site.transformed_by(&world));
        let ([x, y, z], turn) = (placed.origin, placed.heading());
        let (shifted, far) = (x.hypot(y) > 1e-6 || (z.abs() > 1e-6 && (z - row.elevation).abs() > 1e-6), x.hypot(y) >= MAP_DISTANCE);
        row.true_north = semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::snap(row.true_north - turn);
        let stated = conversion.clone().or_else(|| instances.get(&id).and_then(|site| map_sets_of(&i.doc, *site)));
        let note = |code: &str| semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::notes::Note::new(code).arg(id.clone());
        let metres = |value: f64| format!("{value:.3}");
        row.georeference = stated.map(reference_of).or_else(|| far.then(|| reference_of(Default::default()))).map(|mut reference| {
            let at = to_map(&reference, Point3 { x, y, z });
            (reference.eastings, reference.northings, reference.height) = (at.easting, at.northing, at.height);
            reference.rotation += turn;
            if reference.crs.trim().is_empty() {
                reference.crs = UNNAMED_CRS.to_string();
                i.notes.push(note("georeference-unnamed"));
            }
            reference
        });
        if far {
            i.notes.push(note("site-offset-georeferenced").arg(metres(x)).arg(metres(y)));
        } else if shifted && row.georeference.is_none() {
            i.notes.push(note("site-offset-dropped").arg(metres(x)).arg(metres(y)).arg(metres(z)));
        }
        i.model.sites.cold_insert(id, row);
    }
}

''' + text[end:])

edit(IO / "📤️export/🗒️notes/🦀️.rs", """    ("element-two-groups",""", """    ("site-offset-georeferenced", "site {0}: its placement lies {1} m east and {2} m north of the file origin; the offset was moved into the georeference", "Grundstück {0}: seine Platzierung liegt {1} m östlich und {2} m nördlich des Dateiursprungs; der Versatz wurde in die Georeferenz übernommen"),
    ("georeference-unnamed", "site {0}: the file names no coordinate reference system; the georeference says 'unknown' until it is set", "Grundstück {0}: die Datei nennt kein Koordinatenreferenzsystem; in der Georeferenz steht 'unknown', bis es gesetzt wird"),
    ("site-offset-dropped", "site {0}: its placement offset of {1} m east, {2} m north and {3} m up has no georeference and was not kept", "Grundstück {0}: sein Platzierungsversatz von {1} m nach Osten, {2} m nach Norden und {3} m nach oben hat keine Georeferenz und wurde nicht übernommen"),
    ("element-two-groups",""")

N = IO / "📄️natural-file/🦀️.rs"
edit(N, """    for note in notes {
        let counted""", """    for note in notes.iter().filter(|note| !is_information(note)) {
        let counted""")
edit(N, """fn report(model: &mut ModelSnapshot, notes: &[Note]) {""", """/// ℹ️ Whether a note tells what the import did instead of what it left out.
fn is_information(note: &Note) -> bool {
    matches!(note.code.as_str(), "site-offset-georeferenced" | "georeference-unnamed")
}

fn report(model: &mut ModelSnapshot, notes: &[Note]) {""")
edit(N, """            title: format!("IFC import: {total} not imported ({kinds}) / IFC-Import: {total} nicht übernommen ({kinds})"),""", """            title: if total == 0 { "IFC import: notes / IFC-Import: Hinweise".to_string() } else { format!("IFC import: {total} not imported ({kinds}) / IFC-Import: {total} nicht übernommen ({kinds})") },""")
print("applied")
