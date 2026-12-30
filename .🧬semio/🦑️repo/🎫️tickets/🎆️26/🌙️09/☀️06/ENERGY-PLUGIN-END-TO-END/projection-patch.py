from pathlib import Path
from difflib import unified_diff
from hashlib import sha256

root = Path("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute")
ticket = Path(__file__).parent
builder = root / "🏗️precompute-builder/🦀️.rs"
geometry = root / "🔺️geometry-and-enclosure-factors/🦀️.rs"
tests = root / "🧪️tests/🔬️unit/🦀️.rs"
fixture = root / "🧪️tests/🧫️fixtures/projection.json"
schema = root / "🧪️tests/🧫️fixtures/projection.schema.json"
original = {p: p.read_text() for p in (builder, geometry, tests)}
def replace_once(text, old, new):
    assert text.count(old) == 1, old[:100]
    return text.replace(old, new)

g = original[geometry]
old = """    let horizontal = if normal[2].abs() > 0.99 {
        [1.0, 0.0, 0.0]
    } else {
        let h = [-normal[1], normal[0], 0.0];
        let length = (h[0] * h[0] + h[1] * h[1]).sqrt();
        [h[0] / length, h[1] / length, 0.0]
    };
    let upward = [normal[1] * horizontal[2] - normal[2] * horizontal[1], normal[2] * horizontal[0] - normal[0] * horizontal[2], normal[0] * horizontal[1] - normal[1] * horizontal[0]];
"""
axes = """/// 🧭️ Host-local horizontal and upward axes for scalar aperture placement.
pub fn aperture_axes(normal: [f64; 3]) -> ([f64; 3], [f64; 3]) {
""" + old + """    (horizontal, upward)
}

"""
g = replace_once(g, old, "    let (horizontal, upward) = aperture_axes(normal);\n")
g = replace_once(g, "/// 🪟️ Rectangle of a window", axes + "/// 🪟️ Rectangle of a window")
b = original[builder]
b = replace_once(b, "    projection_cursor: u8,\n", "    projection_cursor: u8,\n    projection_vertex_cursor: usize,\n    projection_extrema: [f64; 4],\n")
b = replace_once(b, "            projection_cursor: 0,\n", "            projection_cursor: 0,\n            projection_vertex_cursor: 0,\n            projection_extrema: [0.0; 4],\n")
b = replace_once(b, "            self.projection_cursor as u64,", "            (self.projection_cursor as u64).wrapping_add((self.projection_vertex_cursor as u64).wrapping_mul(3)),")
b = replace_once(b, "        self.projection_cursor = 0;\n    }\n\n    fn reject", "        self.projection_cursor = 0;\n        self.projection_vertex_cursor = 0;\n    }\n\n    fn reject")
start = b.index("        let (p0, p1, p3) = (window.polygon[0]")
end = b.index("        let polygon: Option<[[f64; 3]; 4]>", start)
replacement = """        if fenestration.overhang_depth_m <= 0.0 && fenestration.fin_depth_m <= 0.0 {
            self.advance_projection();
            return;
        }
        if window.polygon.len() < 3 {
            return self.reject();
        }
        let normal = window.normal;
        let (horizontal, vertical) = aperture_axes(normal);
        let origin = window.polygon[0];
        if let Some(point) = window.polygon.get(self.projection_vertex_cursor) {
            let delta = [point[0] - origin[0], point[1] - origin[1], point[2] - origin[2]];
            let (u, v) = (dot(delta, horizontal), dot(delta, vertical));
            if self.projection_vertex_cursor == 0 {
                self.projection_extrema = [u, u, v, v];
            } else {
                let [u_min, u_max, v_min, v_max] = &mut self.projection_extrema;
                *u_min = u_min.min(u);
                *u_max = u_max.max(u);
                *v_min = v_min.min(v);
                *v_max = v_max.max(v);
            }
            self.projection_vertex_cursor += 1;
            return;
        }
        let [u_min, u_max, v_min, v_max] = self.projection_extrema;
        let along = |point: [f64; 3], direction: [f64; 3], distance: f64| [point[0] + direction[0] * distance, point[1] + direction[1] * distance, point[2] + direction[2] * distance];
        let p0 = along(along(origin, horizontal, u_min), vertical, v_min);
        let (width, height) = (u_max - u_min, v_max - v_min);
"""
b = b[:start] + replacement + b[end:]
old = """        if self.projection_cursor >= 2 {
            self.projection_cursor = 0;
            self.cursor += 1;
        } else {
            self.projection_cursor += 1;
        }
    }

    fn step_receiver_casters"""
new = """        self.advance_projection();
    }

    fn advance_projection(&mut self) {
        if self.projection_cursor >= 2 {
            self.projection_cursor = 0;
            self.projection_vertex_cursor = 0;
            self.cursor += 1;
        } else {
            self.projection_cursor += 1;
        }
    }

    fn step_receiver_casters"""
b = replace_once(b, old, new)
newtest = '''
#[test]
fn imported_aperture_projection_uses_host_local_envelope() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/projection.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut model = crate::model::test_model_single_zone();
        let polygon: Vec<[f64; 3]> = serde_json::from_value(row["polygon"].clone()).unwrap();
        model.fenestrations.push(Fenestration {
            id: EntityId(31), name: row["id"].as_str().unwrap().into(), surface_id: EntityId(30),
            u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, area_m2: 2.0, height_m: 1.0, sill_height_m: 1.0,
            frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0,
            overhang_depth_m: row["overhang"].as_f64().unwrap(), overhang_offset_m: 0.2,
            fin_depth_m: row["fin"].as_f64().unwrap(), fin_offset_m: 0.2, glazing_construction_id: None, vertices_m: polygon,
        });
        let mut builder = PrecomputeBuilder::new(60, 60);
        for _ in 0..10_000 {
            if builder.stage() == PrecomputeStage::Projections { break; }
            builder.step(&model);
        }
        assert_eq!(builder.stage(), PrecomputeStage::Projections);
        let before = builder.retained_wire_signature()[4];
        builder.step(&model);
        let shaded = row["overhang"].as_f64().unwrap() > 0.0 || row["fin"].as_f64().unwrap() > 0.0;
        assert_eq!(builder.retained_wire_signature()[4], before + if shaded { 3 } else { 1 });
        let wire = serde_json::to_vec(&builder).unwrap();
        let mut builder: PrecomputeBuilder = serde_json::from_slice(&wire).unwrap();
        for _ in 0..10_000 {
            if builder.is_complete() { break; }
            builder.step(&model);
        }
        assert!(builder.is_complete());
        assert!(!builder.backing_rejected());
        let pre = builder.finish();
        let expected: Vec<Vec<[f64; 3]>> = serde_json::from_value(row["expected"].clone()).unwrap();
        assert_eq!(pre.casters.len(), expected.len(), "{}", row["id"]);
        for (actual, expected) in pre.casters.iter().zip(expected) {
            assert_eq!(actual.len(), expected.len());
            for (point, expected) in actual.iter().zip(expected) {
                for axis in 0..3 { assert!((point[axis] - expected[axis]).abs() < 1e-9, "{}", row["id"]); }
            }
        }
    }
}
'''
new = {builder:b, geometry:g, tests:original[tests]+newtest, fixture:(ticket/"projection-fixture.json").read_text(), schema:(ticket/"projection-fixture.schema.json").read_text()}
parts=[]
for path, after in new.items():
    before = original.get(path, "")
    print(path, "preimage", sha256(before.encode()).hexdigest(), "bytes", len(after.encode()))
    parts.extend(unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile="a/"+str(path) if before else "/dev/null", tofile="b/"+str(path)))
(ticket/"projection-precompute-detached.patch").write_text("".join(parts))
