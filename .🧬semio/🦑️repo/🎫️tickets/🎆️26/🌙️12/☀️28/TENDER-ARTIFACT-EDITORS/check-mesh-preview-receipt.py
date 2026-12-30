from itertools import product
from pathlib import Path
import json
import subprocess


ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path / "rust-toolchain.toml").is_file())
staging = root / "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging"
generated = ticket / "🗑️generated"
dependencies = generated / "native-vat/debug/deps"
binary = generated / "mesh-preview-receipt-tests"
modules = {
    "retirement": staging / "♻️retirement/🦀️.rs",
    "mesh_preview_receipt": staging / "🧾️mesh-preview-receipt.rs",
}
source = "\n".join(f"#[path = {json.dumps(str(path), ensure_ascii=False)}] mod {name};" for name, path in modules.items())
staging_tests = (staging / "🧪️tests/🦀️.rs").read_text(encoding="utf-8").split("\n#[test]\n")
fixture = json.dumps(str(staging / "🧪️tests/🧾️mesh-preview-receipt.json"), ensure_ascii=False)
receipt_tests = (
    "preview_receipt_acknowledges_monotone_pages_and_invalidates",
    "preview_frame_markers_name_only_presentable_previews",
    "preview_aliases_and_original_meshes_use_disjoint_keys",
)
source += """
#[cfg(test)]
mod staging_receipt_tests {
    use super::{mesh_preview_receipt::*, retirement::prepared_close_authored};
    use semio_framework_job::{InteractiveJobCloseStep as CloseStep, RetainedCloneGrant};
"""
for name in receipt_tests:
    test = next(test for test in staging_tests if test.startswith(f"fn {name}()"))
    source += "\n#[test]\n" + test.replace('"🧾️mesh-preview-receipt.json"', fixture)
source += "\n}\n"
crates = ("semio_framework_job", "semio_framework_value", "semio_framework_value_testing_admission", "serde_json")
options = [
    sorted(dependencies.glob(f"lib{name}-*.rlib"), key=lambda path: path.stat().st_mtime, reverse=True)
    for name in crates
]
for libraries in product(*options):
    flags = [argument for name, path in zip(crates, libraries) for argument in ("--extern", f"{name}={path}")]
    result = subprocess.run(
        ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "--test",
         "--crate-name", "mesh_preview_receipt_tests", "-L", f"dependency={dependencies}",
         "-o", str(binary), *flags, "-"],
        input=source, text=True, capture_output=True, check=False,
    )
    if result.returncode == 0:
        subprocess.run([str(binary)], check=True)
        break
else:
    raise SystemExit(result.stderr if all(options) else "Required Rust library files are missing")
