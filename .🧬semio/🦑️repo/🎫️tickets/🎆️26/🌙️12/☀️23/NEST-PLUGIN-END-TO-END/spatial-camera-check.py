"""Exercise the production framing functions against the shared linked target fixture."""

import json
import os
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d")
fixture = json.loads(next(root.glob("**/linked-target-scale.json")).read_text())
vertices = list(zip(*(iter(fixture["positions"]),) * 3))
minimum, maximum = fixture["minimum"], fixture["maximum"]
for axis, axis_values in enumerate(zip(*vertices)):
    assert min(axis_values) == minimum[axis]
    assert minimum[axis] + (max(axis_values) - minimum[axis]) * fixture["after"][axis] == maximum[axis]
cage_min = [0, *minimum[1:]]
cage_max = [maximum[0] - minimum[0], *maximum[1:]]
target = list(map(lambda bounds: sum(bounds) / 2, zip(cage_min, cage_max)))
waiting = [-8, cage_max[1] + 10, cage_max[2] + 10]
paint = next(root.glob("**/🎨️paint/🦀️.rs")).read_text()
dispatch = next(root.glob("**/🧭️dispatch/🦀️.rs")).read_text()
functions = paint[paint.index("fn bin_extent("):paint.index("fn camera_at(")]
functions += dispatch[dispatch.index("pub fn orbit_of("):dispatch.index("fn camera(orbit")].replace("crate::scene::paint::", "").replace("crate::scene::ViewerChildMeshes", "ViewerChildMeshes").replace("crate::scene::V3", "V3")


def values(numbers):
    return repr(list(map(float, numbers)))


source = """
type V3 = [f64; 3];
struct Nest3dSnapshot;
struct Placement3d;
struct Bin { min: V3, max: V3 }
struct Marks { load_step: usize, waiting_page: u32 }
struct ViewerChildMeshes(Bin);
#[derive(Default)]
struct Nest3dConfig {
    orbit_distance: f64, orbit_target_x: f64, orbit_target_y: f64,
    orbit_target_z: f64, orbit_yaw: f64, orbit_pitch: f64,
}
struct Orbit { target: V3, yaw: f64, pitch: f64, distance: f64 }
fn bins_for_with(_: &Nest3dSnapshot, _: &[Placement3d], children: Option<&ViewerChildMeshes>) -> Vec<Bin> {
    children.into_iter().map(|mesh| Bin { min: mesh.0.min, max: mesh.0.max }).collect()
}
fn visible_in_with(_: &Nest3dSnapshot, marks: &Marks, _: &[Placement3d], _: &[Bin], children: Option<&ViewerChildMeshes>) -> Vec<Bin> {
    assert_eq!(marks.waiting_page, 2);
    children.into_iter().map(|_| Bin { min: WAITING, max: WAITING }).collect()
}
"""
source += functions
source += f"const WAITING: V3 = {values(waiting)};\n"
source += f"""
fn main() {{
    let lo = {values(cage_min)};
    let hi = {values(cage_max)};
    let children = ViewerChildMeshes(Bin {{ min: lo, max: hi }});
    let config = Nest3dConfig::default();
    assert_eq!(extent(&Nest3dSnapshot, &[], Some(&children)), (lo, hi));
    assert_ne!(extent(&Nest3dSnapshot, &[], None), (lo, hi));
    assert_eq!(frame_extent(&Nest3dSnapshot, &[], &Marks {{ load_step: 1, waiting_page: 2 }}, Some(&children)), (lo, hi));
    assert_eq!(frame_extent(&Nest3dSnapshot, &[], &Marks {{ load_step: 0, waiting_page: 2 }}, Some(&children)), ([WAITING[0], lo[1], lo[2]], [hi[0], WAITING[1], WAITING[2]]));
    let orbit = orbit_of(&Nest3dSnapshot, &[], &config, Some(&children));
    assert_eq!(orbit.target, {values(target)});
    assert!(orbit.distance > 0.0 && orbit.yaw.is_finite() && orbit.pitch.is_finite());
}}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
binary = generated / "camera-check"
try:
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "-o", str(binary), "-"], input=source, text=True, check=True)
    subprocess.run([os.fspath(binary.resolve())], check=True)
finally:
    binary.unlink(missing_ok=True)
    if not any(generated.iterdir()):
        generated.rmdir()
print("Initial camera and explicit frame passed the linked target fixture.")
