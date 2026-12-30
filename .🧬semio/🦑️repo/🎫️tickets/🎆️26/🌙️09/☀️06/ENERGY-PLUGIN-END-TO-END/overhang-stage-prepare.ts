import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {createTwoFilesPatch} from "diff";
import Parser from "web-tree-sitter";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const root = process.cwd(), policy = readLandPolicyV1();
const source = resolve(import.meta.dir, "🗑️generated/fin"), stage = resolve(import.meta.dir, "🗑️generated/overhang");
const digest = (text: string) => createHash("sha256").update(text).digest("hex");
const base = readPatchStageV1(root, source, policy);
const descriptor = JSON.parse(readFileSync(resolve(source, "patch-stage.json"), "utf8"));
assert.equal(descriptor.patchSha256, "6fe9dfd8ef9573d5a3cc13e5e088918b5ed83b00a8de9c58d3f9cd11b7097073");
const files = new Map([...base.changeset.bytes].map(([path, bytes]) => [path, {original: readFileSync(resolve(root, path), "utf8"), postimage: Buffer.from(bytes).toString("utf8")}]));
function edit(file: string, before: string, after: string) {
  const match = [...files].filter(([path]) => path.endsWith(file));
  assert.equal(match.length, 1, file);
  const image = match[0]![1];
  assert.equal(image.postimage.split(before).length, 2, before);
  image.postimage = image.postimage.replace(before, after);
}

const geometry = "📐️geometry/🦀️.rs";
edit(geometry,
  "pub fn rectangular_aperture_width(host: &[Vec3], corners: &[Vec3]) -> Option<f64> {",
  `pub fn rectangular_aperture_width(host: &[Vec3], corners: &[Vec3]) -> Option<f64> {
    rectangular_aperture_dimensions(host, corners, true).map(|(width, _)| width)
}

/// 📏️ Height of a planar host-aligned rectangular aperture in the host basis.
pub fn rectangular_aperture_height(host: &[Vec3], corners: &[Vec3]) -> Option<f64> {
    rectangular_aperture_dimensions(host, corners, false).map(|(_, height)| height)
}

fn rectangular_aperture_dimensions(host: &[Vec3], corners: &[Vec3], vertical: bool) -> Option<(f64, f64)> {`);
edit(geometry, "if !normal[2].is_finite() || normal[2].abs() > 1e-8 { return None; }",
  "if !normal.iter().all(|value| value.is_finite()) || (vertical && normal[2].abs() > 1e-8) || norm(cross([0.0, 0.0, 1.0], normal)) <= 1e-12 { return None; }");
edit(geometry, "    Some(width)\n}", "    Some((width, height))\n}");

const encoder = "🧬️encoder/🦀️.rs";
edit(encoder, `            if window.overhang_depth_m > 0.0 {
                overhangs.push(entry(
                    format!("{name} Overhang"),
                    [
                        field("window_or_door_name", name.clone()),
                        field("height_above_window_or_door", window.overhang_offset_m),
                        field("tilt_angle_from_window_door", 90.0),
                        field("left_extension_from_window_door_width", 0.0),
                        field("right_extension_from_window_door_width", 0.0),
                        field("depth_as_fraction_of_window_door_height", window.overhang_depth_m / if window.height_m > 0.0 { window.height_m } else { (window.area_m2 / APERTURE_ASPECT).sqrt() }),
                    ],
                ));
            }`,
  `            if window.overhang_depth_m != 0.0 {
                if let Some(height) = rectangular_aperture_height(&surface.vertices_m, &rectangle).filter(|height| window.overhang_depth_m.is_finite() && window.overhang_depth_m > 0.0 && window.overhang_offset_m.is_finite() && window.overhang_offset_m >= 0.0 && (window.overhang_depth_m / height).is_finite()) {
                    overhangs.push(entry(
                        format!("{name} Overhang"),
                        [
                            field("window_or_door_name", name.clone()),
                            field("height_above_window_or_door", window.overhang_offset_m),
                            field("tilt_angle_from_window_door", 90.0),
                            field("left_extension_from_window_door_width", 0.0),
                            field("right_extension_from_window_door_width", 0.0),
                            field("depth_as_fraction_of_window_door_height", window.overhang_depth_m / height),
                        ],
                    ));
                } else {
                    diagnostics.push(notice("epjson.shading.overhang-unsupported", "Shading:Overhang:Projection", &name, "a planar rectangular aperture and supported overhang parameters are required", "für den Überstand sind ein ebenes rechteckiges Fenster und unterstützte Parameter erforderlich"));
                }
            }`);

const decoder = "🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs";
edit(decoder, `fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
`, "");
edit(decoder,
  "let area = if corners.len() == 4 { distance(corners[0], corners[1]) * distance(corners[1], corners[2]) } else { crate::geometry::surface_area_m2(&corners) };",
  "let area = crate::geometry::surface_area_m2(&corners);");
edit(decoder, "glazing_material_name, rectangular_aperture_width,", "glazing_material_name, rectangular_aperture_height, rectangular_aperture_width,");
edit(decoder,
  '        let overhang = overhangs.iter().find(|(_, shade)| name_matches(name, text(shade, "window_or_door_name")));',
  `        let mut associated_overhangs = overhangs.iter().filter(|(_, shade)| name_matches(name, text(shade, "window_or_door_name")));
        let first_overhang = associated_overhangs.next();
        let overhang = first_overhang.and_then(|(_, shade)| {
            let aperture_height = rectangular_aperture_height(&host.vertices_m, &corners)?;
            let depth = number(shade, "depth_as_fraction_of_window_door_height")? * aperture_height;
            let offset = number(shade, "height_above_window_or_door")?;
            let tilt = shade.get("tilt_angle_from_window_door").map_or(Some(90.0), Value::as_f64)?;
            (depth.is_finite() && depth > 0.0 && offset.is_finite() && offset >= 0.0 && tilt == 90.0
                && number(shade, "left_extension_from_window_door_width") == Some(0.0)
                && number(shade, "right_extension_from_window_door_width") == Some(0.0)
                && associated_overhangs.next().is_none()).then_some((depth, offset))
        });
        if first_overhang.is_some() && overhang.is_none() {
            diagnostics.push(notice("epjson.shading.overhang-unsupported", "Shading:Overhang:Projection", name, "overhang skipped because its geometry or fields are unsupported", "der Überstand wurde wegen nicht unterstützter Geometrie oder Felder übersprungen"));
        }`);
edit(decoder,
  `            overhang_depth_m: overhang.map_or(0.0, |(_, shade)| number_or(shade, "depth_as_fraction_of_window_door_height", 0.0) * height),
            overhang_offset_m: overhang.map_or(0.0, |(_, shade)| number_or(shade, "height_above_window_or_door", 0.0)),`,
  `            overhang_depth_m: overhang.map_or(0.0, |(depth, _)| depth),
            overhang_offset_m: overhang.map_or(0.0, |(_, offset)| offset),`);

edit("🚪️io/📥️import/🦀️.rs",
  '        let mut mixed = value.clone();',
  `        let mut skewed = value.clone();
        let opening = skewed.as_object_mut().unwrap().get_mut("FenestrationSurface:Detailed").unwrap().as_object_mut().unwrap().get_mut("East Window").unwrap().as_object_mut().unwrap();
        let ring = [[8.0,2.0,2.2],[8.0,1.0,0.2],[8.0,4.0,0.2],[8.0,3.0,2.2]];
        for (index, point) in ring.into_iter().enumerate() {
            for (axis, coordinate) in ["x", "y", "z"].into_iter().zip(point) {
                opening.insert(format!("vertex_{}_{axis}_coordinate", index + 1), Value::from(coordinate));
            }
        }
        let skewed = decode_model(&skewed).unwrap();
        assert!((skewed.model.fenestrations.iter().find(|w| w.name == "East Window").unwrap().area_m2 - 4.0).abs() < 1e-10);
        let mut resized = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let window = resized.as_object_mut().unwrap().get_mut("fenestrations").unwrap().as_array_mut().unwrap()[0].as_object_mut().unwrap();
        let ring = [[8.0,1.5,0.2],[8.0,4.5,0.2],[8.0,4.5,2.6],[8.0,1.5,2.6]];
        window.insert("vertices_m", Value::Array(ring.into_iter().map(|point| Value::Array(point.into_iter().map(Value::from).collect())).collect()));
        let resized = crate::export::epjson::epjson_from_model_json(&semio_framework_pack_json::to_string(&resized)).unwrap();
        let resized = semio_framework_pack_json::parse(&resized, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let fraction = resized.get("Shading:Overhang:Projection").unwrap().get("East Window Overhang").unwrap().get("depth_as_fraction_of_window_door_height").and_then(Value::as_f64).unwrap();
        assert!((fraction - 1.0 / 2.4).abs() < 1e-10);
        let rebuilt = decode_model(&resized).unwrap();
        assert!((rebuilt.model.fenestrations.iter().find(|w| w.name == "East Window").unwrap().overhang_depth_m - 1.0).abs() < 1e-10);
        for (field, invalid) in [("left_extension_from_window_door_width", 0.2), ("right_extension_from_window_door_width", 0.3), ("tilt_angle_from_window_door", 45.0), ("height_above_window_or_door", -0.2)] {
            let mut altered = value.clone();
            let shade = altered.as_object_mut().unwrap().get_mut("Shading:Overhang:Projection").unwrap().as_object_mut().unwrap().get_mut("East Window Overhang").unwrap().as_object_mut().unwrap();
            shade.insert(field, Value::from(invalid));
            let rejected = decode_model(&altered).unwrap();
            assert!(rejected.diagnostics.iter().any(|n| n.code.as_str() == "epjson.shading.overhang-unsupported"), "{field}");
            assert_eq!(rejected.model.fenestrations.iter().find(|w| w.name == "East Window").unwrap().overhang_depth_m, 0.0, "{field}");
        }
        let mut mixed = value.clone();`);

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
let patch = "";
const rows = [];
for (const [path, {original, postimage}] of files) {
  assert(!parser.parse(postimage).rootNode.hasError(), path);
  const imagePatch = createTwoFilesPatch("a/" + path, "b/" + path, original, postimage, "", "", {context: 3})
    .replace(/^={3,}\n/u, "diff --git a/" + path + " b/" + path + "\n")
    .replace(/^(--- a\/[^\n]*?)\t\n/gmu, "$1\n")
    .replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu, "$1\n");
  patch += imagePatch;
  rows.push({path, pre: digest(original), post: digest(postimage)});
}
base.verify();
mkdirSync(stage, {recursive: true});
writeFileSync(resolve(stage, "shades.patch"), patch);
writeFileSync(resolve(stage, "patch-stage.json"), JSON.stringify({version: 1, lane: "overhang", patch: "shades.patch", patchSha256: digest(patch), files: rows, inputs: descriptor.inputs}, null, 2) + "\n");
const built = readPatchStageV1(root, stage, policy);
for (const [path, {postimage}] of files) assert.equal(Buffer.from(built.changeset.bytes.get(path)!).toString("utf8"), postimage);
built.verify();
console.log("Parsed, verified detached fin and overhang stage", digest(patch), rows);
