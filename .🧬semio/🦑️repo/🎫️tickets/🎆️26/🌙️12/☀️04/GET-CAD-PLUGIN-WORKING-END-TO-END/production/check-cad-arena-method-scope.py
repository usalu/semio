"""🧭 Prove method resolution for the arena ID trait used by the CAD exchange reach."""
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path.cwd()
source = root / "✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📤️mesh-export/🧊️v2-reach/🦀️.rs"
trait_import = "use semio_framework_3d_brep_representation::arena::ArenaId;"
lines = source.read_text(encoding="utf-8").splitlines()
observed = next((line for line in lines if line == trait_import), "")
assert any(".raw_index()" in line for line in lines)
if len(sys.argv) == 1:
    assert observed, "Trait-only raw_index needs ArenaId in the exchange reach module scope"
    print("CAD exchange reach names the ArenaId provider for all raw_index call sites")
    raise SystemExit(0)
assert sys.argv[1:] == ["--compile"]
fixture = """
extern crate self as semio_framework_3d_brep_representation;
pub mod arena {
    pub trait ArenaId { fn raw_index(self) -> u32; }
    #[derive(Clone, Copy)]
    pub struct VertexId(u32);
    impl ArenaId for VertexId { fn raw_index(self) -> u32 { self.0 } }
}
mod reach {
    IMPORT
    pub fn raw(id: &super::arena::VertexId) -> u32 { id.raw_index() }
}
pub use reach::raw;
""".replace("IMPORT", observed)
parent = Path(__file__).resolve().parents[1] / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="arena-scope-", dir=parent) as output:
    result = subprocess.run(
        ["repo", "tools", "exec", "--light", "rustc", "--", "--crate-name", "cad_arena_scope",
         "--crate-type", "lib", "--edition", "2021", "--emit", "metadata", "--out-dir", output, "-"],
        input=fixture, text=True, check=False,
    )
raise SystemExit(result.returncode)
