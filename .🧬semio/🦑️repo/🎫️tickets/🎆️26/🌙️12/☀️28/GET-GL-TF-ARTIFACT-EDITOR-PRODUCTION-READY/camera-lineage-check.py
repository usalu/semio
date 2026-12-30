import json
from pathlib import Path
import subprocess
import sys
import tomllib

gltf, fixture_path, clips_path = map(Path, sys.argv[1:])
surface = gltf / "👁️viewer" / "🧩️surface"
fixture = json.loads(fixture_path.read_text())
lineage = (surface / "🧬️lineage" / "🦀️.rs").read_text()
viewport = (surface / "🪟️viewport" / "🦀️.rs").read_text()
cache = (surface / "🗃️cache" / "🦀️.rs").read_text()


def section(source, start, end):
    return source[source.index(start):source.index(end, source.index(start))]


def rust_array(values):
    return json.dumps(values, ensure_ascii=False)


document = fixture["document"]
initial = list(range(len(document["nodes"])))
assert ["camera-lineage-" + str(i) for i in initial if "camera" in document["nodes"][i]] == fixture["initial"]
cases = [f'check(&[], &{rust_array([1, 2])}, "", &{rust_array(fixture["initial"])});']
for case in fixture["cases"]:
    order = case["order"] if case["operation"] == "reorder" else [index for index in initial if index != case["index"]]
    active = [index for index, ancestor in enumerate(order) if "camera" in document["nodes"][ancestor]]
    expected = [f"camera-lineage-{order[index]}" for index in active]
    assert expected == case["expected"], case["name"]
    body = str(len(initial)) + ";" + ",".join(map(str, order))
    cases.append(f'check(&{rust_array(order)}, &{rust_array(active)}, {json.dumps(body)}, &{rust_array(expected)});')

clips = json.loads(clips_path.read_text())
ids = clips["initial"].copy()
next_id = len(ids)
steps = []
for step in clips["steps"]:
    match step["edit"]:
        case "reorder":
            ids = [ids[index] for index in step["order"]]
            shift = f'Shift::Reordered(vec!{rust_array(step["order"])})'
        case "create":
            ids.insert(step["position"], next_id)
            next_id += 1
            shift = f'Shift::Created({step["position"]})'
        case "delete":
            ids.pop(step["index"])
            shift = f'Shift::Deleted({step["index"]})'
        case "move":
            ids.insert(step["position"], ids.pop(step["index"]))
            shift = f'Shift::Moved({step["index"]}, {step["position"]})'
        case edit:
            raise ValueError(edit)
    assert ids == step["ids"], step
    ids_for_slots = [f'animation-lineage-{ids[slot]}' for slot in step["slots"]]
    steps.append(f'check({shift}, &{rust_array(ids)}, &{rust_array(step["slots"])}, &{rust_array(ids_for_slots)});')

parts = [
    r"""
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
mod scene_assembly {
    pub struct GltfRig { pub nodes: Vec<()>, pub cameras: Vec<Camera>, pub clips: Vec<GltfRigClip> }
    pub struct GltfRigClip { pub id: String }
    pub struct Camera { pub node: usize, pub id: String }
}
#[derive(Clone)]
pub struct Lanes { pub rig: Vec<String> }
pub type Revision = (u32, [u8; 32], u64);
type SceneKey = (Revision, Option<usize>);
const KEPT: usize = 4;
""",
    """
mod lineage {
    use std::collections::BTreeSet;
    #[derive(Default)]
    struct GltfViewConfig { hidden: Vec<String>, collapsed: Vec<String>, isolated: Vec<String>, nodes: Vec<String> }
"""
    + section(lineage, "const DOCUMENTS", "/// 🧵️") +
    f"""
    pub fn check_clips() {{
        let mut count = {len(clips["initial"])};
        let mut stored = Vec::new();
        let mut check = |shift, ids: &[u32], slots: &[usize], expected: &[&str]| {{
            stored = follow_animations(&stored, "fixture", count, &[shift]).unwrap();
            count = ids.len();
            let body = entry(&stored, "fixture").unwrap();
            assert_eq!(published_ids(body, count).unwrap(), ids);
            let mut rig = super::scene_assembly::GltfRig {{
                nodes: vec![], cameras: vec![],
                clips: slots.iter().map(|slot| super::scene_assembly::GltfRigClip {{ id: format!("animation-{{slot}}") }}).collect(),
            }};
            super::identify_clips(&mut rig, count, body);
            assert_eq!(rig.clips.into_iter().map(|clip| clip.id).collect::<Vec<_>>(), expected);
        }};
        {" ".join(steps)}
    }}
}}
""",
    section(viewport, "fn identify_cameras", "/// 🧲️"),
    "pub fn entity_index(id: &str, family: &str) -> Option<usize> {\n    id.strip_prefix(family)?.strip_prefix('-')?.parse().ok()\n}\n",

    section(cache, "type LaneKey", "/// 🔖️"),
    f"""
fn check(order: &[u32], mounts: &[usize], body: &str, expected: &[&str]) {{
    let hidden = BTreeSet::new();
    let revision = Some((1, [1; 32], 0));
    let count = if body.is_empty() {{ 3 }} else {{ order.len() }};
    let render = || {{
        let mut rig = scene_assembly::GltfRig {{
            nodes: vec![(); count], clips: vec![],
            cameras: mounts.iter().map(|&node| scene_assembly::Camera {{ node, id: format!("camera-node-{{node}}") }}).collect(),
        }};
        identify_cameras(&mut rig, body);
        Ok::<_, ()>(Lanes {{ rig: rig.cameras.into_iter().map(|camera| camera.id).collect() }})
    }};
    let first = lanes(revision, Some(0), &hidden, (Some(body), None), render).unwrap();
    assert_eq!(first.rig, expected);
    let again = lanes::<()>(revision, Some(0), &hidden, (Some(body), None), || panic!("existing key must remain cached")).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
}}
fn main() {{
    {" ".join(cases)}
    lineage::check_clips();
    assert!(lineage::published_ids("3;0,2", 3).is_none());
    assert!(lineage::published_ids("3;0+4", 3).is_none());
}}
""",
]
generated = Path(__file__).resolve().parent / "🗑️generated"
generated.mkdir(exist_ok=True)
binary = generated / "camera-lineage-check"
toolchain = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
location = subprocess.check_output(
    ["repo", "tools", "exec", "--light", "rustup", "--", "which", "--toolchain", toolchain, "rustc"],
    text=True, timeout=30,
)
compiler = next(Path(line.strip()) for line in location.splitlines()
                if Path(line.strip()).name in {"rustc", "rustc.exe"} and Path(line.strip()).is_file())
subprocess.run([str(compiler), "--edition=2024", "-o", str(binary), "-"],
               text=True, input="\n".join(parts), check=True, timeout=30)
subprocess.run([binary], check=True, timeout=30)
print(f"Production lineage and cache functions agreed with the independent oracle in {len(cases)} camera states and {len(steps)} animation edits.")
