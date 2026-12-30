"""🪟️ Build a detached, exact-e4 fin width correction for review."""
from pathlib import Path
import difflib

HERE = Path(__file__).parent
CUT = Path("/Users/ueli/.l/3f08/c/e4eedb829d55")
BASE = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io")
EXP = BASE / "📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any"
IMP = BASE / "📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs"
GEO = EXP / "📐️geometry/🦀️.rs"
ENC = EXP / "🧬️encoder/🦀️.rs"

helper = '''
/// 📐️ Width of a planar, upright, host-aligned rectangular aperture in the host basis.
pub fn rectangular_aperture_width(host: &[Vec3], corners: &[Vec3]) -> Option<f64> {
    if corners.len() != 4 || host.iter().chain(corners).flatten().any(|value| !value.is_finite()) { return None; }
    let normal = surface_normal(host)?;
    if norm(cross([0.0, 0.0, 1.0], normal)) <= 1e-12 { return None; }
    let (u, v) = surface_basis(normal);
    let origin = *host.first()?;
    let projected: [(f64, f64); 4] = std::array::from_fn(|index| {
        let p = sub(corners[index], origin);
        (dot(p, u), dot(p, v))
    });
    let tolerance = 1e-8;
    if corners.iter().any(|point| dot(sub(*point, origin), normal).abs() > tolerance) || projected.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) { return None; }
    let (xmin, xmax, ymin, ymax) = projected.iter().fold((f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY), |(xmin, xmax, ymin, ymax), (x, y)| (xmin.min(*x), xmax.max(*x), ymin.min(*y), ymax.max(*y)));
    let (width, height) = (xmax - xmin, ymax - ymin);
    if !width.is_finite() || !height.is_finite() || width <= tolerance || height <= tolerance { return None; }
    let mut labels = [0u8; 4];
    for (index, (x, y)) in projected.into_iter().enumerate() {
        let horizontal = if (x - xmin).abs() <= tolerance { 0u8 } else if (x - xmax).abs() <= tolerance { 1u8 } else { return None };
        let vertical = if (y - ymin).abs() <= tolerance { 0u8 } else if (y - ymax).abs() <= tolerance { 2u8 } else { return None };
        labels[index] = horizontal | vertical;
    }
    if (0..4).any(|i| (labels[i] ^ labels[(i + 1) % 4]).count_ones() != 1) || (0..4).any(|i| (i + 1..4).any(|j| labels[i] == labels[j])) { return None; }
    Some(width)
}
'''
def replace_once(text, old, new, name):
    if text.count(old) != 1:
        raise ValueError(f"{name} expected one exact anchor, got {text.count(old)}")
    return text.replace(old, new)

files = {}
geometry = (CUT / GEO).read_text()
files[GEO] = replace_once(geometry, "/// 🪟️ Declared convention #2", helper + "\n/// 🪟️ Declared convention #2", "geometry")
encoder = (CUT / ENC).read_text()
before = '''            if window.fin_depth_m > 0.0 {
                let height = if window.height_m > 0.0 { window.height_m } else { (window.area_m2 / APERTURE_ASPECT).sqrt() };'''
after = '''            if window.fin_depth_m != 0.0 {
                let Some(width) = rectangular_aperture_width(&surface.vertices_m, &rectangle).filter(|width| window.fin_depth_m.is_finite() && window.fin_depth_m > 0.0 && window.fin_offset_m.is_finite() && (window.fin_depth_m / width).is_finite()) else {
                    diagnostics.push(notice("epjson.shading.fin-unsupported", "Shading:Fin:Projection", &name, "a rectangular planar aperture is required for fin projection", "für die Projektion der Seitenlamellen ist ein rechteckiges ebenes Fenster erforderlich"));
                    continue;
                };'''
encoder = replace_once(encoder, before, after, "encoder preflight")
for side in ("left", "right"):
    encoder = replace_once(encoder, f'field("{side}_depth_as_fraction_of_window_door_width", window.fin_depth_m / height)', f'field("{side}_depth_as_fraction_of_window_door_width", window.fin_depth_m / width)', side)
files[ENC] = encoder
importer = (CUT / IMP).read_text()
importer = replace_once(importer, "glazing_material_name, surface_basis, surface_normal,", "glazing_material_name, rectangular_aperture_width, surface_basis, surface_normal,", "import")
before = '''        let fin = fins.iter().find(|(_, shade)| text(shade, "window_or_door_name") == Some(name));
        model.fenestrations.push(Fenestration {'''
after = '''        let mut matching_fins = fins.iter().filter(|(_, shade)| name_matches(name, text(shade, "window_or_door_name")));
        let fin_shape = matching_fins.next();
        let duplicate_fin = matching_fins.next().is_some();
        let fin_width = fin_shape.and_then(|_| rectangular_aperture_width(&host.vertices_m, &corners));
        let fin = fin_shape.filter(|(_, shade)| {
            let Some(left) = number(shade, "left_depth_as_fraction_of_window_door_width") else { return false };
            let Some(right) = number(shade, "right_depth_as_fraction_of_window_door_width") else { return false };
            let Some(left_offset) = number(shade, "left_extension_from_window_door") else { return false };
            let Some(right_offset) = number(shade, "right_extension_from_window_door") else { return false };
            let Some(above_left) = number(shade, "left_distance_above_top_of_window") else { return false };
            let Some(below_left) = number(shade, "left_distance_below_bottom_of_window") else { return false };
            let Some(above_right) = number(shade, "right_distance_above_top_of_window") else { return false };
            let Some(below_right) = number(shade, "right_distance_below_bottom_of_window") else { return false };
            let tilt = |key| match shade.get(key) { Some(value) => value.as_f64(), None => Some(90.0) };
            [left, right, left_offset, right_offset, above_left, below_left, above_right, below_right].iter().all(|value| value.is_finite())
                && left >= 0.0 && left == right && left_offset == right_offset && [above_left, below_left, above_right, below_right].iter().all(|value| *value == 0.0)
                && tilt("left_tilt_angle_from_window_door") == Some(90.0) && tilt("right_tilt_angle_from_window_door") == Some(90.0)
                && fin_width.is_some_and(|width| (left * width).is_finite()) && !duplicate_fin
        });
        if fin_shape.is_some() && fin.is_none() {
            diagnostics.push(notice("epjson.shading.fin-unsupported", "Shading:Fin:Projection", name, "fin projection skipped because its geometry or fields are unsupported", "Seitenlamellen wurden wegen nicht unterstützter Geometrie oder Felder übersprungen"));
        }
        model.fenestrations.push(Fenestration {'''
importer = replace_once(importer, before, after, "import preflight")
importer = replace_once(importer, 'fin.map_or(0.0, |(_, shade)| number_or(shade, "left_depth_as_fraction_of_window_door_width", 0.0) * height)', 'fin.zip(fin_width).map_or(0.0, |((_, shade), width)| number_or(shade, "left_depth_as_fraction_of_window_door_width", 0.0) * width)', "inverse")
importer = replace_once(importer, 'fin_offset_m: fin.map_or(0.0, |(_, shade)| number_or(shade, "left_extension_from_window_door", 0.0))', 'fin_offset_m: fin.filter(|_| fin_width.is_some()).map_or(0.0, |(_, shade)| number_or(shade, "left_extension_from_window_door", 0.0))', "offset")
importer = replace_once(importer, 'text(fields, "window_or_door_name") == Some(window.name.as_str())', 'name_matches(&window.name, text(fields, "window_or_door_name"))', "case-insensitive owner")
files[IMP] = importer
patch = []
for path, after in files.items():
    before = (CUT / path).read_text()
    patch.extend(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile="a/"+str(path), tofile="b/"+str(path)))
(HERE / "bestest-fin-detached.patch").write_text("".join(patch))
print("PASS generated three-file exact-e4 fin width patch")
