import re
import sqlite3
import sys
import tomllib
from pathlib import Path

surface = Path("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface")
workspace = Path("🧰️framework/🛍️products/💻️os")
owner = surface / "🫧️live-lanes/🎛️editor-wiring/🦀️.rs"
manifest = surface / "🎛️live-editor/📦️packages/🦀️rust/Cargo.toml"
deps = tomllib.loads(manifest.read_text())["dependencies"]
prelude = (surface / "📋️prelude/🦀️.rs").read_text()
os_facade = (workspace / "📦️packages/🦀️rust/🦀️.rs").read_text()
declaration = Path("🧰️framework/🔨️modules/🗣️dsl/🧬️schema/✨️derive/🦀️.rs").read_text()
source = owner.read_text()
selected = re.search(r"#\[derive\(([^\n]+)\)\]\n#\[dsl\(keyword = \"evaluate-units\"\)\]\npub struct EvaluateUnitsArguments", source)
assert selected is not None
macro = next(x.strip() for x in selected[1].split(",") if x.strip().endswith("::DslRecord"))
provision = (macro == "dsl::__dsl_record_derive::DslRecord" and "semio-os-kernel" in deps and
             "extern crate semio_os_kernel as dsl;" in prelude and
             "pub use semio_framework_dsl_record_derive as __dsl_record_derive;" in os_facade and
             "#[proc_macro_derive(DslRecord, attributes(dsl, value))]" in declaration)
db = sqlite3.connect(":memory:")
computed = db.execute("select ?='dsl::__dsl_record_derive::DslRecord' and ?=1 and instr(?, 'extern crate semio_os_kernel as dsl;')>0 and instr(?, 'pub use semio_framework_dsl_record_derive as __dsl_record_derive;')>0 and instr(?, '#[proc_macro_derive(DslRecord, attributes(dsl, value))]')>0",
                      (macro, int("semio-os-kernel" in deps), prelude, os_facade, declaration)).fetchone()[0]
assert provision == bool(computed)
assert provision, f"unavailable record derive path {macro}"
print(f"retained evaluation derives through the locked OS DSL facade: {macro}")
