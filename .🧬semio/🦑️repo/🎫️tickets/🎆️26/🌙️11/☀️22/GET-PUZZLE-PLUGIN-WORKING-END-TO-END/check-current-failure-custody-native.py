"""🧳 Typecheck the current case-local failure owner against a native test graph."""
from pathlib import Path
import json
import subprocess

ticket = Path(__file__).resolve().parent
reference = ticket / "check-current-puzzle2d-lookup-native.py"
context = {"__file__": str(reference)}
exec(compile(reference.read_text().split('print("Compiling current snapshot library', 1)[0], str(reference), "exec"), context)
source = context["schema"].parent / "✏️editor/🧰️kit/⚠️failure-custody/🦀️.rs"
output = context["output"]
harness = output / "failure-custody.rs"
harness.write_text("pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema { pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::testkit; } } } } }\n" + f'#[path = {json.dumps(source.as_posix(), ensure_ascii=False)}] mod failure_custody;\n', encoding="utf-8")
exe = output / "failure-custody-test"
external = {name: context["test_direct"][name] for name in ("semio_framework_value", "semio_s_artifact_puzzle_2d_records")}
context["compile_rust"](harness, exe, "failure_custody_current", context["test_owner"], external, ["--test"])
raise SystemExit(subprocess.run([exe, "--test-threads=1"]).returncode)
