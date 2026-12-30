from pathlib import Path
from itertools import product
from math import prod
import json
import sqlite3
import subprocess
import tempfile

engine = next(Path("✏️s").glob("*plugins/*nest/*engine"))
spatial = next(engine.glob("*spatial"))
cases = json.loads(next(spatial.glob("*tests/*fixtures/stock-removal.json")).read_text())
live = json.loads(next(spatial.glob("*tests/*pin/live.json")).read_text())

def vector(values):
    return "[" + ", ".join(str(float(value)) for value in values) + "]"

subset = json.loads(next(spatial.glob("*tests/*fixtures/*subset-sum/*.json")).read_text())
parts = subset["problem"]["parts"]
container = subset["problem"]["containers"][0]
rules = subset["problem"]["rules"]
volumes = [prod(part["shape"]["box"]["size"]) for part in parts]

def optimum(target, minimum_at_second):
    candidates = []
    for counts in product(*(range(part["quantity"] + 1) for part in parts)):
        volume = sum(count * unit for count, unit in zip(counts, volumes))
        if volume <= target and counts[1] >= minimum_at_second:
            candidates.append((volume, counts))
    return max(candidates)

initial_volume, initial_counts = optimum(rules["targetVolume"], 0)
assert list(initial_counts) == subset["expect"]["partCounts"]
assert initial_volume == subset["expect"]["packedVolume"]
target = 10
retargeted_volume, retargeted_counts = optimum(target, 1)
assert retargeted_counts == (0, 1, 1)

case_code = []
with sqlite3.connect(":memory:") as db:
    db.execute("create table stock (kind integer primary key, copies integer)")
    db.execute("create table placements (kind integer, copy integer, pinned integer)")
    db.execute("create table mapping (old integer primary key, new integer)")
    for case in cases:
        for table in ("stock", "placements", "mapping"):
            db.execute(f"delete from {table}")
        db.executemany("insert into stock values (?, ?)", enumerate(case["afterCounts"]))
        db.executemany("insert into mapping values (?, ?)", enumerate(case["stockMapping"]))
        db.execute("insert into placements values (?, ?, 1)", (case["stockKind"], case["stockCopy"]))
        matching, = db.execute("""
            select count(*) from placements
            join mapping on placements.kind = mapping.old
            join stock on mapping.new = stock.kind
            where placements.copy < stock.copies and placements.pinned = 1
        """).fetchone()
        assert bool(matching) is case["keepsPlacement"], case["name"]
        mapping = ", ".join("None" if i is None else f"Some({i})" for i in case["stockMapping"])
        case_code.append(f"({case['stockKind']}, {case['stockCopy']}, &{case['afterCounts']}, &[{mapping}], {str(case['keepsPlacement']).lower()})")

rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="spatial-stock-", dir=generated) as work:
    work = Path(work)
    bindings = []
    for name in ("foundation", "solid", "spatial"):
        root = next(engine.glob(f"*{name}"))
        source = next(root.glob("*packages/*rust/*.rs")) if name != "foundation" else next(root.glob("*.rs"))
        crate = f"semio_s_plugin_nest_{name}"
        artifact = work / f"lib{crate}.rlib"
        subprocess.run([str(rust), "--edition=2021", "--crate-type=rlib", "--crate-name", crate,
                        "-L", f"dependency={work}", *bindings, str(source), "-o", str(artifact)], check=True)
        bindings.extend(["--extern", f"{crate}={artifact}"])
    harness = work / "spatial_stock.rs"
    harness.write_text(r"""
use semio_s_plugin_nest_spatial::*;
fn live_pin() {
    let part = SpatialPart::new(SpatialShape::Box { size: PART_SIZE }, 2);
    let container = SpatialContainer::new(ContainerShape::Box { size: CONTAINER_SIZE }, 1);
    let problem = SpatialProblem { parts: vec![part], containers: vec![container], rules: SpatialRules::default() };
    let warm: Vec<_> = WARM_POSITIONS.into_iter().enumerate().map(|(copy, position)| SpatialPlacement {
        instance: InstanceId::new(0, copy as u32), stock: StockId::new(0, 0),
        pose: SpatialPose { position, rotation: math::IDENTITY }, hold: Hold::Free,
    }).collect();
    let mut nester = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
    let mut displayed = None;
    for _ in 0..MAX_STEPS {
        let progress = nester.step(&mut || true);
        displayed = nester.live().placements.iter().find(|row| nester.best().placements.iter().any(|best| best.instance == row.instance && (best.pose != row.pose || best.stock != row.stock))).copied();
        if displayed.is_some() || progress == Advance::Exhausted { break; }
    }
    let displayed = displayed.expect("a working placement differs from the incumbent");
    nester.amend(Amendment::Pin(displayed.instance)).unwrap();
    let expected = SpatialPlacement { hold: Hold::Pinned, ..displayed };
    assert!(nester.best().placements.contains(&expected));
    let mut units = 0;
    nester.step(&mut || { units += 1; units >= 200 });
    assert!(nester.best().placements.contains(&expected));
    assert!(verify(&problem, &nester.best().placements).is_empty());
}
fn subset_sum() {
    let parts = [SUBSET_PARTS].into_iter().map(|(size, quantity)| {
        let mut part = SpatialPart::new(SpatialShape::Box { size }, quantity);
        part.orientations = OrientationPolicy::Fixed;
        part
    }).collect();
    let container = SpatialContainer::new(ContainerShape::Box { size: SUBSET_CONTAINER }, SUBSET_CONTAINER_COUNT);
    let rules = SpatialRules { objective: SpatialObjective::SubsetSum, target_volume: Some(SUBSET_VOLUME), search_lanes: SUBSET_LANES,
        stall_rounds: SUBSET_STALL, work_limit: Some(SUBSET_LIMIT), ..SpatialRules::default() };
    let mut problem = SpatialProblem { parts, containers: vec![container], rules };
    let mut nester = SpatialNester::new(problem.clone(), &[], 1).unwrap();
    while nester.step(&mut || false) != Advance::Exhausted {}
    let counts = |rows: &[SpatialPlacement]| [0,1,2].map(|kind| rows.iter().filter(|row| row.instance.part == kind).count());
    assert_eq!(counts(&nester.best().placements), SUBSET_EXPECTED);
    assert_eq!(report(&problem, &nester.best().placements).unwrap().packed_volume, SUBSET_VOLUME);
    let pinned = nester.best().placements[0].instance;
    nester.amend(Amendment::Pin(pinned)).unwrap();
    problem.rules.target_volume = Some(RETARGET_VOLUME);
    nester.replace_problem(problem.clone(), &ProblemMapping::identity(3, 1)).unwrap();
    let mut nester = SpatialNester::restore(problem.clone(), &nester.encode()).unwrap();
    while nester.step(&mut || false) != Advance::Exhausted {}
    assert_eq!(counts(&nester.best().placements), RETARGET_EXPECTED);
    assert_eq!(report(&problem, &nester.best().placements).unwrap().packed_volume, RETARGET_VOLUME);
    assert!(nester.best().placements.iter().any(|row| row.instance == pinned && row.hold == Hold::Pinned));
    assert!(verify(&problem, &nester.best().placements).is_empty());
}
fn main() {
    live_pin();
    subset_sum();
    let cases: &[(u32, u32, &[u32], &[Option<u32>], bool)] = &[CASES];
    for &(stock_kind, stock_copy, counts, stock, expected) in cases {
        let cube = SpatialPart::new(SpatialShape::Box { size: [30.0; 3] }, 2);
        let container = SpatialContainer::new(ContainerShape::Box { size: [100.0, 40.0, 40.0] }, 2);
        let mut problem = SpatialProblem { parts: vec![cube], containers: vec![container; stock_kind as usize + 1], rules: SpatialRules::default() };
        let row = |copy, stock, x| SpatialPlacement { instance: InstanceId::new(0, copy), stock, pose: SpatialPose { position: [x, 15.0, 15.0], rotation: math::IDENTITY }, hold: Hold::Free };
        let mut warm = [row(0, StockId::new(0, 0), 15.0), row(1, StockId::new(stock_kind, stock_copy), 85.0)];
        let mut free = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
        warm[1].hold = Hold::Pinned;
        let mut pinned = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
        problem.containers.truncate(counts.len());
        for (container, &count) in problem.containers.iter_mut().zip(counts) { container.quantity = count; }
        let mapping = ProblemMapping { parts: vec![Some(0)], stock: stock.to_vec() };
        free.replace_problem(problem.clone(), &mapping).unwrap();
        pinned.replace_problem(problem.clone(), &mapping).unwrap();
        assert_eq!(pinned.best().placements.iter().any(|row| row.instance == warm[1].instance), expected);
        assert_eq!(pinned.best(), free.best());
        assert_eq!(pinned.encode(), free.encode());
        let mut units = 0;
        pinned.step(&mut || { units += 1; units >= 400 });
        assert!(verify(&problem, &pinned.best().placements).is_empty());
    }
}
""".replace("CASES", ", ".join(case_code)).replace("PART_SIZE", vector(live["partSize"]))
        .replace("CONTAINER_SIZE", vector(live["containerSize"]))
        .replace("WARM_POSITIONS", "[" + ", ".join(map(vector, live["warmPositions"])) + "]")
        .replace("MAX_STEPS", str(live["maxSteps"]))
        .replace("SUBSET_PARTS", ", ".join(f'({vector(part["shape"]["box"]["size"])}, {part["quantity"]})' for part in parts))
        .replace("SUBSET_CONTAINER_COUNT", str(container["quantity"]))
        .replace("SUBSET_CONTAINER", vector(container["shape"]["box"]["size"]))
        .replace("SUBSET_VOLUME", str(float(initial_volume)))
        .replace("SUBSET_LANES", str(rules["searchLanes"]))
        .replace("SUBSET_STALL", str(rules["stallRounds"]))
        .replace("SUBSET_LIMIT", str(rules["workLimit"]))
        .replace("SUBSET_EXPECTED", str(list(initial_counts)))
        .replace("RETARGET_VOLUME", str(float(retargeted_volume)))
        .replace("RETARGET_EXPECTED", str(list(retargeted_counts))))
    binary = work / "spatial_stock"
    subprocess.run([str(rust), "--edition=2021", "-L", f"dependency={work}", *bindings, str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual spatial engine passed live pinning, stock removal, and Subset Sum retargeting. The SQLite and exhaustive volume oracles agreed.")
