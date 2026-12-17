import json
import os
from pathlib import Path
import subprocess
import sys

import numpy as np


source, fixture, output = map(Path, sys.argv[1:])
document = json.loads(fixture.read_text(encoding="utf-8"))
rings = [np.asarray(ring, dtype=float) for ring in [document["outline"], document["opening"]]]
expected = [
    (first.tolist(), last.tolist())
    for ring in rings
    for first, last in zip(ring, np.roll(ring, -1, axis=0))
]
opening_ordinal = document["closingOpeningEdge"]
assert list(np.mean(expected[opening_ordinal], axis=0)) == document["midpoint"]
assert len(expected) == sum(map(len, rings))

schema = source.read_text(encoding="utf-8")
start = schema.index("impl FemSolid {")
end = schema.index("\n#[cfg(test)]", start)
implementation = schema[start:end]

def rust_point(point):
    return json.dumps([float(axis) for axis in point])

def rust_ring(ring):
    return "vec![" + ", ".join(map(rust_point, ring)) + "]"

edges = "[" + ", ".join(f"({rust_point(first)}, {rust_point(last)})" for first, last in expected) + "]"
test = f"""
struct FemSolid {{
    outline: Vec<[f64; 2]>,
    holes: Vec<Vec<[f64; 2]>>,
}}
{implementation}
#[test]
fn every_authored_edge_matches_the_oracle() {{
    let solid = FemSolid {{ outline: {rust_ring(rings[0])}, holes: vec![{rust_ring(rings[1])}] }};
    let expected = {edges};
    assert_eq!(solid.footprint_edge_count(), expected.len());
    for (ordinal, edge) in expected.into_iter().enumerate() {{
        assert_eq!(solid.footprint_edge(ordinal), Some(edge));
    }}
    let (ring, start, points) = solid.footprint_edge_slot({opening_ordinal}).unwrap();
    assert_eq!((ring, start, points.len()), ({document["ring"]}, {document["endpoints"][0]}, {len(rings[1])}));
    assert_eq!(solid.footprint_edge(expected.len()), None);
    assert_eq!(solid.footprint_edge(usize::MAX), None);
}}
"""
output.mkdir(parents=True, exist_ok=True)
rust_source = output / "footprint-edge-oracle.rs"
binary = output / ("footprint-edge-oracle.exe" if os.name == "nt" else "footprint-edge-oracle")
rust_source.write_text(test, encoding="utf-8")
subprocess.run(["rustc", "--edition=2024", "--test", rust_source, "-o", binary], check=True)
subprocess.run([binary], check=True)
print(f"NumPy agrees on all {len(expected)} directed edges and the opening midpoint.")
