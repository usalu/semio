from pathlib import Path
import json
import subprocess
import tempfile

root = Path.cwd()
engine = next(root.glob("✏️s/*plugins/*nest/*engine"))
artifact = next(root.glob("✏️s/*plugins/*nest/*artifacts/*3d"))
fixture = json.loads(next(artifact.glob("*modules/*problem/*tests/*fixtures/mesh-scale.json")).read_text())
schema = next(artifact.glob("*standards/*1/*subsets/*any/*schema/*snapshot/*.rs")).read_text()
def function(source, name):
    start = source.index("fn " + name + "(")
    if source[start - 4:start] == "pub ": start -= 4
    brace = source.index("{", start)
    depth = 1
    end = brace + 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}")
        end += 1
    return source[start:end]

def vector(values):
    return "[" + ", ".join(str(float(value)) for value in values) + "]"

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
    harness = work / "mesh_retarget.rs"
    code = r"""
use semio_s_plugin_nest_spatial::*;
HELPERS
BOX_TEST
fn main() {
    rejected_free_drop_disappears_from_live_without_disturbing_pin();
    let positions = POSITIONS;
    let indices = INDICES;
    let triangles: Vec<[u32;3]> = indices.chunks_exact(3).map(|p| [p[0],p[1],p[2]]).collect();
    let vertices = |scale| scaled_mesh_positions(&positions, scale).unwrap().chunks_exact(3).map(|p| [p[0],p[1],p[2]]).collect();
    let make = |scale| SpatialProblem {
        parts: vec![SpatialPart::new(SpatialShape::Box { size: [0.1;3] }, 2)],
        containers: vec![SpatialContainer::new(ContainerShape::Mesh { vertices: vertices(scale), triangles: triangles.clone() }, 1)],
        rules: SpatialRules::default(),
    };
    let original = make([1.0;3]);
    let smaller = make([0.5,1.0,1.0]);
    let row = |copy, position, hold| SpatialPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0,0), pose: SpatialPose { position, rotation: math::IDENTITY }, hold };
    let pin = row(0, [1.2,2.2,3.05], Hold::Pinned);
    let free = row(1, [2.4,2.2,3.05], Hold::Free);
    assert!(verify(&original, &[pin, free]).is_empty());
    assert!(!verify(&smaller, &[pin, free]).is_empty());
    let mut nester = SpatialNester::new(original.clone(), &[pin, free], 1).unwrap();
    assert!(nester.best().placements.contains(&pin));
    assert!(nester.best().placements.contains(&free));
    nester.replace_problem(smaller.clone(), &ProblemMapping::identity(1,1)).unwrap();
    assert_eq!(nester.best().placements, vec![pin]);
    assert!(nester.live().unplaced.contains(&free.instance));
    let mut nester = SpatialNester::restore(smaller.clone(), &nester.encode()).unwrap();
    assert_eq!(nester.best().placements, vec![pin]);
    nester.replace_problem(original.clone(), &ProblemMapping::identity(1,1)).unwrap();
    assert_eq!(nester.best().placements, vec![pin]);
    assert!(nester.live().unplaced.contains(&free.instance));
    let mut held = SpatialNester::new(original.clone(), &[pin, free], 1).unwrap();
    held.amend(Amendment::Drag { instance: free.instance, stock: free.stock, pose: free.pose }).unwrap();
    let dragged = SpatialPlacement { hold: Hold::Dragged, ..free };
    assert!(held.best().placements.contains(&dragged));
    held.replace_problem(smaller.clone(), &ProblemMapping::identity(1,1)).unwrap();
    assert!(held.best().placements.contains(&pin));
    assert!(held.best().placements.contains(&dragged));
    assert!(!held.conflicts().is_empty());
    held.replace_problem(original.clone(), &ProblemMapping::identity(1,1)).unwrap();
    assert!(held.best().placements.contains(&dragged));
    assert!(held.conflicts().is_empty());
    held.replace_problem(smaller.clone(), &ProblemMapping::identity(1,1)).unwrap();
    assert!(!held.conflicts().is_empty());
    held.amend(Amendment::Drop { instance: free.instance, stock: free.stock, pose: free.pose, pin: false }).unwrap();
    assert_eq!(held.best().placements, vec![pin]);
    assert!(held.conflicts().is_empty());
    assert!(!held.live().placements.iter().any(|row| row.instance == free.instance));
    assert!(held.live().unplaced.contains(&free.instance));
    assert!(verify(&smaller, held.live().placements).is_empty());
    let mut units = 0;
    held.step(&mut || { units += 1; units >= 200 });
    assert!(!held.live().placements.contains(&free));
    assert!(verify(&smaller, &held.best().placements).is_empty());
    let valid_pose = SpatialPose { position: [1.5,2.2,3.05], rotation: math::IDENTITY };
    let mut valid = SpatialNester::new(original.clone(), &[pin, free], 1).unwrap();
    valid.amend(Amendment::Drop { instance: free.instance, stock: free.stock, pose: valid_pose, pin: false }).unwrap();
    let accepted = SpatialPlacement { pose: valid_pose, ..free };
    assert!(valid.best().placements.contains(&accepted));
    assert!(valid.live().placements.contains(&accepted));
    assert!(valid.best().placements.contains(&pin));
    println!("mesh retarget, pinned/free/dragged, reset, checkpoint and release passed");
}
"""
    code = code.replace("HELPERS", "\n".join(function(schema, n) for n in ("mesh_bounds", "scaled_mesh_positions", "valid_mesh_scale")))
    unit = next(next(engine.glob("*spatial")).glob("*tests/*unit/*.rs")).read_text()
    code = code.replace("BOX_TEST", function(unit, "rejected_free_drop_disappears_from_live_without_disturbing_pin"))
    code = code.replace("POSITIONS", vector(fixture["positions"])).replace("INDICES", "[" + ", ".join(str(v) + "u32" for v in fixture["indices"]) + "]")
    harness.write_text(code)
    binary = work / "mesh_retarget"
    subprocess.run([str(rust), "--edition=2021", "-L", f"dependency={work}", *bindings, str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
