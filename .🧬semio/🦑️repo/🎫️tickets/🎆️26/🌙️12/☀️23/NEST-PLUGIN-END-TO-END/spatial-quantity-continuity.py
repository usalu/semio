from pathlib import Path
import json
import subprocess
import tempfile
import sqlite3

root = Path.cwd()
engine = next(root.glob("✏️s/*plugins/*nest/*engine"))
fixture = json.loads((Path(__file__).parent / "spatial-quantity-continuity.json").read_text())
def vector(values):
    return "[" + ", ".join(str(float(value)) for value in values) + "]"

with sqlite3.connect(":memory:") as db:
    db.execute("create table prior (part integer, copy integer, stock integer, hold text)")
    db.executemany("insert into prior values (?, ?, ?, ?)", [(0, 0, 0, "Pinned"), (0, 1, 0, "Dragged")])
    db.execute("create table part_map (old integer, new integer)")
    db.execute("create table stock_map (old integer, new integer)")
    db.executemany("insert into part_map values (?, ?)", enumerate(fixture["partMapping"]))
    db.executemany("insert into stock_map values (?, ?)", enumerate(fixture["stockMapping"]))
    mapped = db.execute("select part_map.new, prior.copy, stock_map.new, prior.hold from prior join part_map on prior.part = part_map.old join stock_map on prior.stock = stock_map.old order by prior.copy").fetchall()
    assert mapped == [(1, 0, 1, "Pinned"), (1, 1, 1, "Dragged")]

rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="mesh-retarget-", dir=generated) as work:
    work = Path(work)
    bindings = []
    for name in ("foundation", "solid", "spatial"):
        source_root = next(engine.glob(f"*{name}"))
        source = next(source_root.glob("*packages/*rust/*.rs")) if name != "foundation" else next(source_root.glob("*.rs"))
        crate = f"semio_s_plugin_nest_{name}"
        library = work / f"lib{crate}.rlib"
        print("compiling", name, flush=True)
        subprocess.run([str(rust), "--edition=2021", "--crate-type=rlib", "--crate-name", crate, "-L", f"dependency={work}", *bindings, str(source), "-o", str(library)], check=True)
        bindings.extend(["--extern", f"{crate}={library}"])
    harness = work / "quantity_continuity.rs"
    code = r"""
use semio_s_plugin_nest_spatial::*;
fn main() {
    let part = SpatialPart::new(SpatialShape::Box { size: PART_SIZE }, INITIAL_PARTS);
    let target = SpatialContainer::new(ContainerShape::Box { size: STOCK_SIZE }, INITIAL_STOCK);
    let initial = SpatialProblem { parts: vec![part.clone()], containers: vec![target.clone()], rules: SpatialRules::default() };
    let row = |copy, position, hold| SpatialPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0,0), pose: SpatialPose { position, rotation: math::IDENTITY }, hold };
    let pin = row(0, PIN, Hold::Pinned);
    let free = row(1, DRAG, Hold::Free);
    assert!(verify(&initial, &[pin,free]).is_empty());
    let mut nester = SpatialNester::new(initial.clone(), &[pin,free], 1).unwrap();
    nester.amend(Amendment::Drag { instance: free.instance, stock: free.stock, pose: free.pose }).unwrap();
    let mut enlarged = initial.clone();
    enlarged.parts[0].quantity = MORE_PARTS;
    enlarged.containers[0].quantity = MORE_STOCK;
    nester.replace_problem(enlarged.clone(), &ProblemMapping::identity(1,1)).unwrap();
    let held = SpatialPlacement { hold: Hold::Dragged, ..free };
    assert!(nester.best().placements.contains(&pin));
    assert!(nester.best().placements.contains(&held));
    assert!(nester.live().unplaced.contains(&InstanceId::new(0,2)));
    let expanded = SpatialProblem { parts: vec![part, enlarged.parts[0].clone()], containers: vec![target, enlarged.containers[0].clone()], rules: enlarged.rules.clone() };
    let mapping = ProblemMapping { parts: vec![Some(PART_MAPPING)], stock: vec![Some(STOCK_MAPPING)] };
    nester.replace_problem(expanded.clone(), &mapping).unwrap();
    let mapped_pin = SpatialPlacement { instance: InstanceId::new(1,0), stock: StockId::new(1,0), ..pin };
    let mapped_held = SpatialPlacement { instance: InstanceId::new(1,1), stock: StockId::new(1,0), ..held };
    assert!(nester.best().placements.contains(&mapped_pin));
    assert!(nester.best().placements.contains(&mapped_held));
    for id in [InstanceId::new(0,0),InstanceId::new(0,1),InstanceId::new(1,2)] { assert!(nester.live().unplaced.contains(&id)); }
    let mut nester = SpatialNester::restore(expanded.clone(), &nester.encode()).unwrap();
    assert!(nester.best().placements.contains(&mapped_pin));
    assert!(nester.best().placements.contains(&mapped_held));
    nester.amend(Amendment::Unplace(mapped_held.instance)).unwrap();
    assert!(!nester.live().placements.iter().any(|row| row.instance == mapped_held.instance));
    nester.amend(Amendment::Restore(mapped_held.instance)).unwrap();
    assert!(nester.best().placements.contains(&mapped_pin));
    assert!(!nester.best().placements.iter().any(|row| row.instance == mapped_held.instance));
    let mut work = 0;
    nester.step(&mut || { work += 1; work >= 1000 });
    assert!(nester.best().placements.contains(&mapped_pin));
    assert!(verify(&expanded, &nester.best().placements).is_empty());
    println!("quantity growth, added kinds, pin/drag remap, checkpoint and restore passed");
}
"""
    for marker, value in (("PART_SIZE", vector(fixture["partSize"])), ("STOCK_SIZE", vector(fixture["containerSize"])), ("INITIAL_PARTS", str(fixture["initialPartQuantity"])), ("INITIAL_STOCK", str(fixture["initialStockQuantity"])), ("MORE_PARTS", str(fixture["increasedPartQuantity"])), ("MORE_STOCK", str(fixture["increasedStockQuantity"])), ("PART_MAPPING", str(fixture["partMapping"][0])), ("STOCK_MAPPING", str(fixture["stockMapping"][0])), ("PIN", vector(fixture["pin"])), ("DRAG", vector(fixture["drag"]))):
        code = code.replace(marker, value)
    harness.write_text(code)
    binary = work / "quantity_continuity"
    subprocess.run([str(rust), "--edition=2021", "-L", f"dependency={work}", *bindings, str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
