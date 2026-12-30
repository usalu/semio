"""Check the spatial subset-sum fixture against SQLite, then compile and exercise the real Rust engine."""

import json
import math
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess

engine = Path("✏️s/🔌️plugins/🪺️nest/⚙️engine")
fixture = engine / "🧊️spatial/🧪️tests/🧫️fixtures/🧮️subset-sum/🔣️.json"
case = json.loads(fixture.read_text())
problem = case["problem"]
artifact = next(Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts").glob("*3d"))/"🏅️standards/🔖️1/🪆️subsets/✳️any"
saved = json.loads((artifact/"🚪️io/📤️export/🧪️tests/🧫️fixtures/🔣️subset.json").read_text())
volumes = [(i, math.prod(p["shape"]["box"]["size"])) for i, p in enumerate(problem["parts"]) for _ in range(p["quantity"])]
with sqlite3.connect(":memory:") as db:
    db.execute("create table part (i integer primary key, kind integer, volume real)")
    db.executemany("insert into part values (?, ?, ?)", [(i, kind, v) for i, (kind, v) in enumerate(volumes, 1)])
    answer, volume = db.execute("""
        with recursive choices(i, total, selected) as (
          values(0, 0.0, '')
          union all
          select part.i, total, selected from choices join part on part.i = choices.i + 1
          union all
          select part.i, total + volume, selected || part.kind || ','
          from choices join part on part.i = choices.i + 1
          where total + volume <= ?
        )
        select selected, total from choices where i = ? order by total desc limit 1
    """, (problem["rules"]["targetVolume"], len(volumes))).fetchone()
    kinds = [int(i) for i in answer.split(",") if i]
    assert [kinds.count(i) for i in range(len(problem["parts"]))] == case["expect"]["partCounts"]
    print(f"SQLite oracle selected {kinds} at {volume} mm³", flush=True)

output = Path(__file__).parent / "🗑️generated/subset-check"
output.mkdir(parents=True, exist_ok=True)
def rustc(*arguments):
    compiler = os.environ.get("NEST_CHECK_RUSTC")
    command = [compiler] if compiler else ["repo", "tools", "exec", "--light", "rustc", "--"]
    subprocess.run([*command, "--edition=2021", "-L", str(output), *map(str, arguments)], check=True)

prefix = "semio_s_plugin_nest_"
libraries = {}
for crate, file, deps in [
    ("foundation", engine / "🏛️foundation/🦀️.rs", []),
    ("solid", engine / "🔷️solid/📦️packages/🦀️rust/🦀️.rs", ["foundation"]),
    ("spatial", engine / "🧊️spatial/📦️packages/🦀️rust/🦀️.rs", ["foundation", "solid"]),
]:
    library = output / f"lib{prefix}{crate}.rlib"
    extras = [x for dep in deps for x in ("--extern", f"{prefix}{dep}={libraries[dep]}")]
    rustc("--crate-name", prefix + crate, "--crate-type", "rlib", file, "-o", library, *extras)
    libraries[crate] = library

runner = output / "check.rs"
dims = ", ".join("([" + ", ".join(str(float(v)) for v in part["shape"]["box"]["size"]) + "], " + str(part["quantity"]) + ")" for part in problem["parts"])
source = """
use semio_s_plugin_nest_foundation::{Advance, Amendment, Hold, InstanceId, ProblemMapping, StockId, ViolationKind};
use semio_s_plugin_nest_spatial::{ContainerShape, OrientationPolicy, SpatialContainer, SpatialNester, SpatialObjective, SpatialPart, SpatialPlacement, SpatialPose, SpatialProblem, SpatialRules, SpatialShape, report, verify};

fn finish(nester: &mut SpatialNester) {
    for _ in 0..1000 {
        if nester.step(&mut || true) == Advance::Exhausted {
            return;
        }
    }
    panic!("solver failed to terminate");
}

fn main() {
    let parts = [DIMS].into_iter().map(|(size, n)| {
        let mut item = SpatialPart::new(SpatialShape::Box { size }, n);
        item.orientations = OrientationPolicy::Fixed;
        item
    }).collect();
    let containers = vec![SpatialContainer::new(ContainerShape::Box { size: [24.0, 2.0, 2.0] }, 1)];
    let rules = SpatialRules { objective: SpatialObjective::SubsetSum, target_volume: Some(LIMIT), search_lanes: 3, stall_rounds: 8, work_limit: Some(1000), ..Default::default() };
    let mut problem = SpatialProblem { parts, containers, rules };
    let mut nester = SpatialNester::new(problem.clone(), &[], 3).unwrap();
    finish(&mut nester);
    assert_eq!(nester.best().placements.iter().map(|row| row.instance.part).collect::<Vec<_>>(), EXPECTED);
    assert!(verify(&problem, &nester.best().placements).is_empty());
    assert_eq!(report(&problem, &nester.best().placements).unwrap().packed_volume, LIMIT);
    let first = nester.best().placements[0].instance;
    nester.amend(Amendment::Pin(first)).unwrap();
    problem.rules.target_volume = Some(10.0);
    nester.replace_problem(problem.clone(), &ProblemMapping::identity(3, 1)).unwrap();
    let mut nester = SpatialNester::restore(problem.clone(), &nester.encode()).unwrap();
    finish(&mut nester);
    let placed = &nester.best().placements;
    assert_eq!(placed.len(), 2);
    assert!(placed.iter().any(|row| row.instance == InstanceId::new(2, 0)));
    assert!(placed.iter().any(|row| row.instance == first && row.hold == Hold::Pinned));
    assert!(verify(&problem, placed).is_empty());
    problem.rules.target_volume = Some(5.0);
    nester.replace_problem(problem, &ProblemMapping::identity(3, 1)).unwrap();
    assert!(nester.conflicts().iter().any(|v| v.kind == ViolationKind::Volume));

    let saved = SpatialProblem {
        parts: vec![SpatialPart::new(SpatialShape::Box { size: [20.0, 10.0, 30.0] }, 1)],
        containers: vec![SpatialContainer::new(ContainerShape::Box { size: [100.0, 80.0, 60.0] }, 1)],
        rules: SpatialRules { objective: SpatialObjective::SubsetSum, target_volume: Some(SAVED_TARGET), ..Default::default() },
    };
    let mut row = SpatialPlacement { instance: InstanceId::new(0, 0), stock: StockId::new(0, 0), pose: SpatialPose::default(), hold: Hold::Free };
    row.pose.position = [SAVED_INSIDE + 10.0, 5.0, 15.0];
    assert_eq!(verify(&saved, &[row]), Vec::new());
    assert_eq!(report(&saved, &[row]).unwrap().packed_volume, SAVED_PACKED);
    row.pose.position[0] = SAVED_OUTSIDE + 10.0;
    assert!(!verify(&saved, &[row]).is_empty());

}
"""
for key, value in {"SAVED_TARGET": saved["target"], "SAVED_INSIDE": saved["inside"]["x"], "SAVED_PACKED": saved["inside"]["packed"], "SAVED_OUTSIDE": saved["outside"]["x"]}.items():
    source = source.replace(key, str(float(value)))
runner.write_text(source.replace("DIMS", dims).replace("LIMIT", str(float(problem["rules"]["targetVolume"]))).replace("EXPECTED", repr(kinds)))
binary = output / ("check.exe" if shutil.which("cmd.exe") else "check")
rustc("--crate-name", "nest_subset_check", runner, "-o", binary, "--extern", f"{prefix}foundation={libraries['foundation']}", "--extern", f"{prefix}spatial={libraries['spatial']}")
subprocess.run([str(binary)], check=True)
print("Rust engine matched the fixture and passed live retarget, checkpoint and pin-conflict checks.")
