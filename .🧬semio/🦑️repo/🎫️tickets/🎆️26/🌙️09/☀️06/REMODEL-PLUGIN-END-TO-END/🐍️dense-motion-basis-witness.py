"""📐️ Compare the real motion assembly hunk with its former operation order."""
import json
import os
from pathlib import Path
import sqlite3
import shutil
import subprocess


root = Path.cwd()
dense = root / "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🌫️dense"
source = (dense / "🧩️patch-match-stereo/🦀️.rs").read_text()
fixtures = json.loads((dense / "🧪️tests/🧫️fixtures/motion-basis.json").read_text())
output = Path(__file__).resolve().parent / "🗑️generated/28/motion-basis"
output.mkdir(parents=True, exist_ok=True)
db = sqlite3.connect(":memory:")


def array(items):
    return "[" + ",".join(repr(float(item)) for item in items) + "]"


def row(case):
    count, = db.execute("SELECT CASE WHEN ? > 0 THEN 4 ELSE 0 END", (len(case["sources"]),)).fetchone()
    sources = "vec![" + ",".join(array(x) for x in case["sources"]) + "]"
    return f'({json.dumps(case["id"])},{array(case["reference"])},{sources},{count})'


hunk = source[source.index("struct SourceMotion"):source.index("/// 🕸️ The window")]
context = source[source.index("pub(super) struct RefContext"):source.index("/// 🧩️ One window")]
stub = """
use std::sync::atomic::{AtomicUsize, Ordering};
static WORLD_CALLS: AtomicUsize = AtomicUsize::new(0);
const PATCH_MATCH_MAX_SOURCES: usize = 64;
mod remodeling_image { pub struct ImageGray; }
mod remodeling_camera {
    pub struct CameraPose(pub super::Se3);
    pub struct Intrinsics;
}
mod semio_s_artifact_remodel_remodeling_lie {
    pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema {
        pub mod lie_internals { pub use crate::Se3; }
    }}}}}
}
pub struct Se3([f64; 6], bool);
impl Se3 {
    fn inverse(&self) -> Self {
        Self(self.0.map(|value| -value), true)
    }
    fn act(&self, p: [f64; 3]) -> [f64; 3] {
        if self.1 { WORLD_CALLS.fetch_add(1, Ordering::Relaxed); }
        std::array::from_fn(|i| {
            let j = (i + 1) % 3;
            let k = (i + 2) % 3;
            p[i] + self.0[i + 3].sin() * p[j] + self.0[j + 3].cos() * p[k] + self.0[i]
        })
    }
}
struct RayTable;
struct Stencil;
impl Stencil { fn new(_: i32, _: &RayTable) -> Self { Self } }
"""
test = """
fn main() {
    for (id, reference, sources, count) in vec![VECTORS] {
        let pose = remodeling_camera::CameraPose(Se3(reference, false));
        let source: Vec<_> = sources.into_iter().map(|p| (
            remodeling_image::ImageGray, remodeling_camera::CameraPose(Se3(p, false)), remodeling_camera::Intrinsics)
        ).collect();
        let to_world = pose.0.inverse();
        let expected: Vec<_> = source.iter().map(|(_, p, _)| {
            let carried = |point| p.0.act(to_world.act(point));
            let origin = carried([0.0; 3]);
            let axes: [[f64; 3]; 3] = std::array::from_fn(|axis| {
                let end = carried(std::array::from_fn(|other| if other == axis { 1.0 } else { 0.0 }));
                std::array::from_fn(|i| end[i] - origin[i])
            });
            (origin.map(f64::to_bits), axes.map(|col| col.map(f64::to_bits)))
        }).collect();
        WORLD_CALLS.store(0, Ordering::Relaxed);
        let image = remodeling_image::ImageGray;
        let rays = RayTable;
        let measured = RefContext::new(&image, &rays, &pose, &source, 3);
        let bits: Vec<_> = measured.motions.iter().map(|m| (m.translation.map(f64::to_bits), m.columns.map(|col| col.map(f64::to_bits)))).collect();
        assert_eq!(bits, expected, "{id}: preserved floating-point bit patterns and source order");
        assert_eq!(WORLD_CALLS.load(Ordering::Relaxed), count, "{id}: world-frame transformed points");
    }
}
"""
rust = output / "motion.rs"
binary = output / "motion-check"
rust.write_text(stub + hunk + context.replace("pub(super) ", "") + test.replace("VECTORS", ",".join(map(row, fixtures))))
if not os.environ.get("SEMIO_HOST_CAPACITY_GRANT"):
    raise SystemExit("Run this single-file witness inside a governed repo capacity reservation")
compiler = shutil.which("rustc")
if not compiler:
    raise SystemExit("The workspace Rust compiler is unavailable")
subprocess.run([compiler, "--edition=2024", "-Awarnings", str(rust), "-o", str(binary)], check=True, timeout=30)
subprocess.run([str(binary)], check=True)
print(f"{len(fixtures)} motion-basis vectors matched bit-for-bit and met the SQLite world-transform count")
