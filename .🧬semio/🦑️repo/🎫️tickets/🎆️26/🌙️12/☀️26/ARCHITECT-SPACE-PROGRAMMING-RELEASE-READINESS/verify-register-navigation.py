import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


EDITOR = Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")


def option(value):
    return "None" if value is None else f"Some({json.dumps(value)}.into())"


def main():
    fixture = json.loads((EDITOR / "🧪️tests/🔬️unit/register-navigation.json").read_text())
    selector = (EDITOR / "🎭️modes/✏️edit/🪟️windows/📋️register/🎚️config/🦀️.rs").read_text()
    selector = selector[selector.index("pub fn target("):selector.index("/// 📬️ Addresses a selection")]
    harness = """
pub const ARCHITECT_WINDOW_REGISTER: &str = "architect-register";
mod semio_plugin {
    pub struct Window { pub id: String, pub window_kind_id: String }
    pub struct ViewModel { pub window_id: Option<String>, pub focused_window_id: Option<String>, pub window_instances: Vec<Window> }
    pub struct Fault;
    impl From<&str> for Fault { fn from(_: &str) -> Self { Self } }
}
"""
    assertions = []
    for row in fixture["cases"]:
        windows = [window for window in fixture["windows"] if not row.get("withoutRegisters") or window["windowKindId"] != "architect-register"]
        roster = ",".join(
            f"semio_plugin::Window {{ id: {json.dumps(window['id'])}.into(), window_kind_id: {json.dumps(window['windowKindId'])}.into() }}"
            for window in windows
        )
        expected = "None" if row["expected"] is None else f"Some({json.dumps(row['expected'])})"
        assertions.append(
            f"let view = semio_plugin::ViewModel {{ window_id: {option(row['windowId'])}, "
            f"focused_window_id: {option(row['focusedWindowId'])}, window_instances: vec![{roster}] }}; "
            f"assert_eq!(config::target(&view).ok(), {expected}, {json.dumps(row['title'])});"
        )
    source = harness + "\nmod config { use crate::semio_plugin;\n" + selector + "\n}\nfn main() {\n" + "\n".join(assertions) + "\n}"
    generated = Path(__file__).parent / "🗑️generated"
    generated.mkdir(exist_ok=True)
    try:
        with TemporaryDirectory(prefix="n-", dir=generated) as scratch:
            path = Path(scratch)
            code = path / "navigation.rs"
            binary = path / ("navigation.exe" if os.name == "nt" else "navigation")
            code.write_text(source)
            subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "--edition", "2024", str(code), "-o", str(binary)], check=True)
            subprocess.run([binary], check=True)
    finally:
        if not any(generated.iterdir()):
            generated.rmdir()
    print("Production Register target selection matches all neutral navigation cases.")


if __name__ == "__main__":
    main()
