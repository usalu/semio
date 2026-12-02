"""🧪 Check staged clone delegation against the current framework trait declarations."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
trait = repo / "🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📜️clone-and-cursor-traits/🦀️.rs"
source_api = repo / "🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/🦀️.rs"
xml = next(repo.glob("✏️s/**/📰️xml/**/🧬️schema/📸️snapshot/🦀️.rs"))
declarations = trait.read_text()
ref = source_api.read_text()
node = xml.read_text()
candidate = (ticket / "xlsx-array-original-clone.rs").read_text()
assert "semio_framework_value::RetainedClone)]" in node and "pub enum XmlNode {" in node
for method in ("retained_clone_cursor", "advance_selection", "advance_into", "recover_advance_into", "output_ready", "take_demand", "take_work_demand", "take", "recover_take", "begin_close_demand", "begin_close_work_demand", "begin_close_into", "recover_begin_close_into", "close_bound_demands", "close_bound_work_demand", "close_bound_into", "recover_close_bound_into", "terminal_is_empty"):
    assert ("fn " + method + "(") in declarations or ("fn " + method + "<") in declarations, method
    assert method in candidate, method
assert "fn reference_identity(self)->(u64,usize,usize,usize)" in ref
assert "self.identity != source.reference_identity()" in candidate
assert "self.closing && !recover" in candidate
assert "self.cursor.recover_advance_into" in candidate and "self.cursor.recover_take" in candidate
assert "self.cursor.recover_close_bound_into" in candidate
gen = ticket / "🗑️generated"
gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="array-clone-", dir=gen) as work:
    staged = Path(work) / "staged.rs"
    subprocess.run([sys.executable, str(ticket / "stage-xlsx-array-original-clone.py"), str(staged)], check=True)
    subprocess.run(["rustc", "--edition=2024", "-Zunpretty=ast-tree", str(staged)], env={**os.environ, "RUSTC_BOOTSTRAP": "1"}, stdout=subprocess.DEVNULL, check=True, timeout=60)
print("live trait method and source-identity checks, unique anchor and staged Rust parser passed")
