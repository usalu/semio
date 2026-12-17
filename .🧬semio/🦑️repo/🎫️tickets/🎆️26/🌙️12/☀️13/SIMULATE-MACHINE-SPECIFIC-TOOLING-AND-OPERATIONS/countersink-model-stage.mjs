import { readFile, writeFile } from "node:fs/promises";

const base = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const catalog = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🦀️.rs";
const edits = new Map();
async function replace(path, before, after) {
  const text = edits.has(path) ? edits.get(path) : await readFile(path, "utf8");
  if (!text.includes(before) || text.indexOf(before) !== text.lastIndexOf(before)) throw Error(`anchor differs: ${path}`);
  edits.set(path, text.replace(before, after));
}

await replace(base + "🧬️schema/📸️snapshot/📐️document-records/🦀️.rs", "    Sphere {\n        #[dsl(unit = \"m\")]\n        radius: f64,\n    },", "    Frustum {\n        #[dsl(unit = \"m\")]\n        bottom_radius: f64,\n        #[dsl(unit = \"m\")]\n        top_radius: f64,\n        #[dsl(unit = \"m\")]\n        height: f64,\n    },\n    Sphere {\n        #[dsl(unit = \"m\")]\n        radius: f64,\n    },");
await replace(base + "🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs", "    /// ✂️ A rectangular slot cut tool", "    /// 🔻 A countersink with named bore diameter, cutter diameter, axial depth and included angle.\n    CountersinkCut { bore: String, cutter: String, depth: String, angle: String },\n    /// ✂️ A rectangular slot cut tool");
await replace(base + "🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs", "            Self::PocketCut { diameter, depth } | Self::RoutedPass { diameter, depth } => vec![(diameter, Length), (depth, Length)],", "            Self::PocketCut { diameter, depth } | Self::RoutedPass { diameter, depth } => vec![(diameter, Length), (depth, Length)],\n            Self::CountersinkCut { bore, cutter, depth, angle } => vec![(bore, Length), (cutter, Length), (depth, Length), (angle, Angle)],");
await replace(base + "🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs", "MeasureRecipe::PocketCut { .. } | MeasureRecipe::RoutedPass { .. }", "MeasureRecipe::PocketCut { .. } | MeasureRecipe::CountersinkCut { .. } | MeasureRecipe::RoutedPass { .. }");
await replace(base + "🧬️schema/💡️inferences/🦀️.rs", "        WorkingSolid::Cylinder { radius, height } => kernel.cylinder_prim(*radius, *height)?,", "        WorkingSolid::Cylinder { radius, height } => kernel.cylinder_prim(*radius, *height)?,\n        WorkingSolid::Frustum { bottom_radius, top_radius, height } => kernel.frustum_prim_sync(*bottom_radius, *top_radius, *height)?,");
await replace(base + "🧬️schema/💡️inferences/🦀️.rs", "        WorkingSolid::Sphere { .. } | WorkingSolid::ImportedSolid", "        WorkingSolid::Frustum { .. } | WorkingSolid::Sphere { .. } | WorkingSolid::ImportedSolid");
await replace(base + "🧬️schema/💡️inferences/🦀️.rs", "        WorkingSolid::Cylinder { radius, height } => std::f64::consts::PI * radius * radius * height,", "        WorkingSolid::Cylinder { radius, height } => std::f64::consts::PI * radius * radius * height,\n        WorkingSolid::Frustum { bottom_radius, top_radius, height } => std::f64::consts::PI * height * (bottom_radius * bottom_radius + bottom_radius * top_radius + top_radius * top_radius) / 3.0,");
await replace(base + "🧬️schema/💡️inferences/🦀️.rs", "        WorkingSolid::Cylinder { radius, height } => [*radius * 2.0, *radius * 2.0, *height],", "        WorkingSolid::Cylinder { radius, height } => [*radius * 2.0, *radius * 2.0, *height],\n        WorkingSolid::Frustum { bottom_radius, top_radius, height } => [2.0 * bottom_radius.max(*top_radius), 2.0 * bottom_radius.max(*top_radius), *height],");
await replace(base + "🧬️schema/📸️snapshot/🧱️brep-converters/🦀️.rs", "        WorkingSolid::Sphere { radius } => brep_snapshot_for_sphere(*radius),", "        WorkingSolid::Frustum { bottom_radius, top_radius, height } => {\n            let mut kernel = Brep::new();\n            match kernel.frustum_prim_sync(*bottom_radius, *top_radius, *height) {\n                Ok(_) => snapshot_from_body(kernel.tessellation_body()),\n                Err(_) => empty_brep_snapshot(),\n            }\n        }\n        WorkingSolid::Sphere { radius } => brep_snapshot_for_sphere(*radius),");
await replace(base + "✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs", "        WorkingSolid::Sphere { radius } if positive(radius) => {", `        WorkingSolid::Frustum { bottom_radius, top_radius, height } if positive(bottom_radius) && positive(top_radius) && positive(height) => {
            let ring = |index: u32, radius: f64, z: f64| {
                let (sin, cos) = (std::f64::consts::TAU * f64::from(index) / 12.0).sin_cos();
                [radius * cos, radius * sin, z]
            };
            let half = height / 2.0;
            for index in 0..12 {
                for (radius, z) in [(bottom_radius, -half), (top_radius, half)] {
                    segments.push((ring(index, radius, z), ring((index + 1) % 12, radius, z)));
                }
                if index % 3 == 0 { segments.push((ring(index, bottom_radius, -half), ring(index, top_radius, half))); }
            }
        }
        WorkingSolid::Sphere { radius } if positive(radius) => {`);
await replace(base + "✏️editor/🗣️terminology/🦀️.rs", '        stock_kind_cylinder: native_en "Cylinder", native_de "Zylinder", reuse_en "Cylinder", reuse_de "Zylinder";', '        stock_kind_cylinder: native_en "Cylinder", native_de "Zylinder", reuse_en "Cylinder", reuse_de "Zylinder";\n        stock_kind_frustum: native_en "Conical Frustum", native_de "Kegelstumpf", reuse_en "Conical Frustum", reuse_de "Kegelstumpf";\n        field_bottom_radius: native_en "Bottom Radius", native_de "Unterer Radius", reuse_en "Bottom Radius", reuse_de "Unterer Radius";\n        field_top_radius: native_en "Top Radius", native_de "Oberer Radius", reuse_en "Top Radius", reuse_de "Oberer Radius";');
await replace(base + "✏️editor/📌️panels/🔍️inspection/🦀️.rs", "        WorkingSolid::Sphere { radius } => {", `        WorkingSolid::Frustum { bottom_radius, top_radius, height } => {
            push_field(fields, format!("{prefix}.kind"), labels.kind_field.as_str(), labels.stock_kind_frustum.as_str());
            push_field(fields, format!("{prefix}.bottomRadius"), labels.field_bottom_radius.as_str(), bottom_radius.to_string());
            push_field(fields, format!("{prefix}.topRadius"), labels.field_top_radius.as_str(), top_radius.to_string());
            push_field(fields, format!("{prefix}.height"), labels.field_height.as_str(), height.to_string());
        }
        WorkingSolid::Sphere { radius } => {`);
await replace(base + "✏️editor/📌️panels/👁️preview/🦀️.rs", '        WorkingSolid::Sphere { radius } => Some(format!("Ø {} mm", millimetres(radius * 2.0))),', '        WorkingSolid::Frustum { bottom_radius, top_radius, height } => Some(format!("Ø {}–{} × {} mm", millimetres(bottom_radius * 2.0), millimetres(top_radius * 2.0), millimetres(*height))),\n        WorkingSolid::Sphere { radius } => Some(format!("Ø {} mm", millimetres(radius * 2.0))),');
const envelope = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs";
await replace(envelope, "WorkingSolid::Box { .. } | WorkingSolid::Cylinder { .. } | WorkingSolid::Sphere { .. } => Ok(0),", "WorkingSolid::Box { .. } | WorkingSolid::Cylinder { .. } | WorkingSolid::Frustum { .. } | WorkingSolid::Sphere { .. } => Ok(0),");
await replace(envelope, "fn process3d_recipe_bytes(recipe: &MeasureRecipe) -> Result<usize, semio_framework_value::ValueError> {", `fn process3d_recipe_bytes(recipe: &MeasureRecipe) -> Result<usize, semio_framework_value::ValueError> {
    if let MeasureRecipe::CountersinkCut { bore, cutter, depth, angle } = recipe {
        return [bore, cutter, depth, angle].into_iter().try_fold(0usize, |bytes, part| Ok(bytes.saturating_add(process3d_text_bytes(part)?)));
    }`);
await replace(envelope, '        MeasureRecipe::PocketCut { diameter, depth } | MeasureRecipe::RoutedPass { diameter, depth } => [diameter, depth, ""],', '        MeasureRecipe::PocketCut { diameter, depth } | MeasureRecipe::RoutedPass { diameter, depth } => [diameter, depth, ""],\n        MeasureRecipe::CountersinkCut { .. } => unreachable!(),');
await replace(base + "🧬️schema/💡️inferences/🦀️.rs", "        MeasureRecipe::SlotCut { width, length, depth } => ProcessMeasure::Cut", "        MeasureRecipe::CountersinkCut { bore, depth, angle, .. } => {\n            let bottom_radius = value(bore) / 2.0;\n            let height = value(depth);\n            let top_radius = bottom_radius + height * (value(angle) / 2.0).tan();\n            ProcessMeasure::Cut { tool: WorkingSolid::Frustum { bottom_radius, top_radius, height }, pose: Pose::default() }\n        },\n        MeasureRecipe::SlotCut { width, length, depth } => ProcessMeasure::Cut");
await replace(base + "🧬️schema/💡️inferences/🦀️.rs", "    binding_errors.chain(range_errors).collect()", `    let geometry_error = if let MeasureRecipe::CountersinkCut { bore, cutter, depth, angle } = &capability.recipe {
        match (parameter_value(capability, bore), parameter_value(capability, cutter), parameter_value(capability, depth), parameter_value(capability, angle)) {
            (Some(bore), Some(cutter), Some(depth), Some(angle)) if [bore, cutter, depth, angle].into_iter().all(f64::is_finite) => {
                let top = bore + 2.0 * depth * (angle / 2.0).tan();
                if bore <= 0.0 || cutter <= 0.0 || depth <= 0.0 || angle <= 0.0 || angle >= std::f64::consts::PI || !top.is_finite() || top > cutter {
                    Some(RuleOutcome { rule_id: "countersinkGeometry".into(), severity: RuleSeverity::Error, passed: false, has_comparison: false, actual: 0.0, required: 0.0, comparison: Comparison::AtLeast, unit: ParameterUnit::Length, message: CatalogText::new("Countersink geometry exceeds the cutter or has invalid dimensions", "Die Senkgeometrie überschreitet den Senker oder hat ungültige Abmessungen") })
                } else { None }
            }
            _ => None,
        }
    } else { None };
    binding_errors.chain(range_errors).chain(geometry_error).collect()`);
await replace(catalog, "MeasureRecipe::PocketCut { diameter: s(\"cutterDiameter\"), depth: s(\"chamferDepth\") },\n                vec![length(\"cutterDiameter\", (\"Cutter Diameter\", \"Senkerdurchmesser\"), 0.012, 0.004, 0.04, 0.001), length(\"chamferDepth\", (\"Chamfer Depth\", \"Fasentiefe\"), 0.001, 0.0005, 0.005, 0.0005)]", "MeasureRecipe::CountersinkCut { bore: s(\"holeDiameter\"), cutter: s(\"cutterDiameter\"), depth: s(\"chamferDepth\"), angle: s(\"includedAngle\") },\n                vec![length(\"holeDiameter\", (\"Hole Diameter\", \"Bohrungsdurchmesser\"), 0.006, 0.001, 0.03, 0.001), length(\"cutterDiameter\", (\"Cutter Diameter\", \"Senkerdurchmesser\"), 0.012, 0.004, 0.04, 0.001), length(\"chamferDepth\", (\"Chamfer Depth\", \"Fasentiefe\"), 0.001, 0.0005, 0.005, 0.0005), parameter(\"includedAngle\", (\"Included Angle\", \"Spitzenwinkel\"), std::f64::consts::FRAC_PI_2, 0.1, 3.0, 0.0087266)]");
for (const name of ["🔩️metal", "🧱️concrete", "🪵️wood", "🤖️robotic"]) {
  const path = `✏️s/🔌️plugins/🏭️process/🧩️extensions/${name}/🧪️tests/🔬️unit/🦀️.rs`;
  await replace(path, "        MeasureRecipe::SlotCut { width, length, depth } => vec![width, length, depth],", "        MeasureRecipe::CountersinkCut { bore, cutter, depth, angle } => vec![bore, cutter, depth, angle],\n        MeasureRecipe::SlotCut { width, length, depth } => vec![width, length, depth],");
}
const rulesTest = base + "🧬️schema/💡️inferences/🧪️tests/🔬️rules/🦀️.rs";
let rules = await readFile(rulesTest, "utf8");
if (rules.includes("fn countersink_cases_define_frustum_and_validation")) throw Error("countersink test already present");
rules += `
#[test]
fn countersink_cases_define_frustum_and_validation() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/countersink-geometry.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let value = |key| case[key].as_f64().unwrap();
        let mut angle = parameter("angle", value("includedAngle"));
        angle.unit = ParameterUnit::Angle;
        angle.max = std::f64::consts::PI;
        let mut cap = capability(vec![parameter("bore", value("holeDiameter")), parameter("cutter", value("cutterDiameter")), parameter("depth", value("depth")), angle], vec![]);
        cap.recipe = MeasureRecipe::CountersinkCut { bore: "bore".into(), cutter: "cutter".into(), depth: "depth".into(), angle: "angle".into() };
        let valid = case["valid"].as_bool().unwrap_or(true);
        assert_eq!(!blocks(&parameter_range_outcomes(&cap)), valid, "{}", case["id"]);
        if valid {
            let measure = measure_for_capability(&cap, None);
            let ProcessMeasure::Cut { tool: WorkingSolid::Frustum { bottom_radius, top_radius, height }, .. } = &measure else { panic!("expected a frustum") };
            near(*bottom_radius, value("bottomRadius"), "bottom radius");
            near(*top_radius, value("topRadius"), "top radius");
            near(*height, value("depth"), "height");
            near(tool_volume(&measure), value("removedVolume"), "volume");
        }
    }
}
`;
edits.set(rulesTest, rules);

for (const [path, text] of edits) await writeFile(path, text);
