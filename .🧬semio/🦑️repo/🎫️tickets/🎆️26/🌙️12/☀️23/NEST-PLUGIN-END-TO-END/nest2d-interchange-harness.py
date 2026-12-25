"""Runs the interchange tests with plain rustc against the real schema types, derives stripped."""
import pathlib, re, subprocess, sys, tempfile

root = pathlib.Path(__file__).resolve()
while not (root / "AGENTS.md").exists():
    root = root.parent
subset = root / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any"
snapshot = (subset / "🧬️schema/📸️snapshot/🦀️.rs").read_text()
validation = subset / "🧬️schema/📸️snapshot/🧾️validation/🦀️.rs"
snapshot = snapshot.split("//#region 🔑️Keys")[0] + "impl std::fmt::Display" + snapshot.split("impl std::fmt::Display")[1]
snapshot = re.sub(r"^\s*(#\[(canonical_json|value|state|artifact_schema)[^\n]*\]|use (::)?(semio|semio_framework_value_derive)[^\n]*)\n", "", snapshot, flags=re.M)
snapshot = re.sub(r", ToValue, FromValue[^)\]]*(?=\)\])", "", snapshot)
snapshot = snapshot.replace('#[path = "🧾️validation/🦀️.rs"]', f'#[path = "{validation}"]')
interchange = subset / "🚪️io/🔁️interchange"
with tempfile.TemporaryDirectory() as scratch:
    scratch = pathlib.Path(scratch)
    (scratch / "snapshot.rs").write_text(snapshot)
    (scratch / "lib.rs").write_text(f'pub mod schema {{ #[path = "{scratch}/snapshot.rs"] pub mod snapshot; }}\n#[path = "{interchange}/🦀️.rs"]\npub mod interchange;\n')
    env = dict(__import__("os").environ, NEST2D_INTERCHANGE_FIXTURES=str(interchange / "🧪️tests/🧫️fixtures"))
    subprocess.run(["rustc", "--edition=2021", "--test", "-C", "debuginfo=0", str(scratch / "lib.rs"), "-o", str(scratch / "t")], check=True, env=env)
    sys.exit(subprocess.run([str(scratch / "t"), *sys.argv[1:]], env=env).returncode)
