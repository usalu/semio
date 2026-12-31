from pathlib import Path
import subprocess

root = Path(__file__).parent
source = Path("✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial/📍️place/🦀️.rs")
text = source.read_text()
begin = text.index("fn fit_far(")
end = text.index("fn box_spot(", begin)
tests = (source.parent / "🧪️tests/🦀️.rs").read_text().replace("use super::{fit_far, support_anchor, EPS};", "")
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
harness = generated / "spatial-fit-exact.rs"
binary = generated / "spatial-fit-exact-test"
solid = Path("✏️s/🔌️plugins/🪺️nest/⚙️engine/🔷️solid")
eps = next(line for line in (solid / "🧱️shape/🦀️.rs").read_text().splitlines() if line.startswith("pub const EPS:"))
v3 = next(line for line in (solid / "📐️math/🦀️.rs").read_text().splitlines() if line.startswith("pub type V3"))
harness.write_text(eps + "\n" + v3 + "\n" + text[begin:end] + tests)
subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "--test", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
