"""🧪 Exercise the current CAD face boundary code with the authored Forest Left solid."""

import hashlib
import json
import os
from pathlib import Path
import subprocess

TICKET = Path(__file__).resolve().parent
CAD = Path("✏️s/🔌️plugins/📐️cad")


def rust_value(value):
    return json.dumps(value, ensure_ascii=False)


def main():
    source = next(CAD.glob("**/🧬️schema/📐️geometry/🦀️.rs"))
    asset = next(CAD.glob("**/📚️examples/🖼️assets/🎮️play/🔣️.json"))
    read = {path: path.read_bytes() for path in (source, asset)}
    code = read[source].decode().split("fn to_vec3(", 1)[1]
    code = "fn to_vec3(" + code.split("pub fn import_geometry_handles(", 1)[0]
    shape = next(row["model"] for row in json.loads(read[asset])["models"] if row["id"] == "spatial.shape")
    geometry = shape["geometry"]

    def rows(name, expression):
        return ",\n".join(f"({rust_value(row['id'])}.into(), {expression(row)})" for row in geometry[name])

    def strings(values):
        return "vec![" + ", ".join(rust_value(value) + ".into()" for value in values) + "]"

    def point(values):
        return "[" + ", ".join(repr(float(value)) for value in values) + "]"

    data = {
        "VERTICES": rows("vertices", lambda row: point(row["position"])),
        "EDGES": rows("edges", lambda row: f"CadEdge {{ vertex_ids: {strings(row['vertexIds'])} }}"),
        "WIRES": rows("wires", lambda row: f"CadWire {{ edge_ids: {strings(row['edgeIds'])} }}"),
        "FACES": ",\n".join(
            f"CadFace {{ wire_ids: {strings(row['wireIds'])}, surface: CadPlaneSurface {{ normal: {point(row['surface']['normal'])} }} }}"
            for row in geometry["faces"]
        ),
    }
    declarations = """
use std::collections::HashMap;
type Vec3 = [f64; 3];
struct CadEdge { vertex_ids: Vec<String> }
struct CadWire { edge_ids: Vec<String> }
struct CadPlaneSurface { normal: Vec3 }
struct CadFace { wire_ids: Vec<String>, surface: CadPlaneSurface }
"""
    check = """
#[test]
fn forest_boundary_follows_authored_planes_and_closes_coherently() {
    let vertices = HashMap::from([VERTICES]);
    let edges: HashMap<String, CadEdge> = HashMap::from([EDGES]);
    let wires: HashMap<String, CadWire> = HashMap::from([WIRES]);
    let edge_refs = edges.iter().map(|(key, edge)| (key.clone(), edge)).collect();
    let wire_refs = wires.iter().map(|(key, wire)| (key.clone(), wire)).collect::<HashMap<_, _>>();
    let faces = [FACES];
    let mut shared = HashMap::<_, (usize, i32)>::new();
    let mut changed = 0;
    for face in &faces {
        let wire = wire_refs[&face.wire_ids[0]];
        let original = wire_points(wire, &edge_refs, &vertices);
        let ring = face_boundary_points(face, &wire_refs, &edge_refs, &vertices);
        assert!(ring.len() >= 3);
        assert_ne!(ring.first(), ring.last());
        assert_eq!(ring[0], original[0]);
        changed += usize::from(ring[1] != original[1]);
        let key = |point: Vec3| point.map(|x| if x == 0.0 { 0 } else { x.to_bits() });
        for i in 0..ring.len() {
            let from = key(ring[i]);
            let to = key(ring[(i + 1) % ring.len()]);
            assert_ne!(from, to);
            let uses = shared.entry((from.min(to), from.max(to))).or_default();
            uses.0 += 1;
            uses.1 += if from < to { 1 } else { -1 };
        }
    }
    assert_eq!(faces.len(), 57);
    assert_eq!(changed, 25);
    assert_eq!(shared.len(), 126);
    assert!(shared.values().all(|uses| *uses == (2, 0)));
}
"""
    for name, value in data.items():
        check = check.replace(name, value)
    output = TICKET / "🗑️generated/obj-orientation"
    output.mkdir(exist_ok=True)
    spec = output / "probe.rs"
    spec.write_text(declarations + code + check, encoding="utf-8")
    suffix = ".exe" if os.name == "nt" else ""
    target = output / ("probe" + suffix)
    candidates = sorted((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc" + suffix))
    assert len(candidates) == 1, "one installed workspace Rust toolchain required"
    subprocess.run([str(candidates[0]), "--edition=2024", "--test", str(spec), "-o", str(target)], check=True)
    subprocess.run([str(target), "--test-threads=1"], check=True)
    for path, before in read.items():
        assert path.read_bytes() == before, f"source changed: {path}"
        print(f"{hashlib.sha256(before).hexdigest()} {path}")


if __name__ == "__main__":
    main()
