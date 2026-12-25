"""Stages the real-plugin laws of the finished tool run. Usage: stage.py apply|restore [tree]. The law file is new; its include line and the two dev-dependencies are added to whatever the tree holds now, so other staged tests stay untouched."""
import pathlib, shutil, sys
home = pathlib.Path.home(); work = home / ".rb/work/proof"; rm = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else home / ".rb/rm"
A = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling"
E = f"{A}/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🛰️synthetic-orbit/🧪️tests/🧩️example"
law, example, manifest = f"{E}/👻️finished-run/🦀️.rs", f"{E}/🦀️.rs", f"{A}/📦️packages/🦀️rust/Cargo.toml"
include = 'include!("👻️finished-run/🦀️.rs");\n'
up = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor"
dependencies = [
    f'semio-plugin-reactor-lifecycle = {{ path = "{up}/📨️pending/📦️packages/🦀️rust", features = ["artifact-app-testing"] }}',
    f'semio-plugin-runtime-ops = {{ path = "{up}/🏃️runtime/🧰️ops/📦️packages/🦀️rust", features = ["artifact-app-testing"] }}',
]
mode = sys.argv[1]
if mode == "apply":
    (rm / law).parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(work / "new" / law, rm / law)
    text = (rm / example).read_text()
    if include not in text:
        (rm / example).write_text(text.rstrip("\n") + "\n\n" + include)
    text = (rm / manifest).read_text()
    for line in dependencies:
        if line.split(" = ")[0] not in text:
            assert text.count("[dev-dependencies]\n") == 1
            text = text.replace("[dev-dependencies]\n", "[dev-dependencies]\n" + line + "\n")
    (rm / manifest).write_text(text)
elif mode == "restore":
    if (rm / law).is_file():
        (rm / law).unlink()
    text = (rm / example).read_text()
    (rm / example).write_text(text.replace("\n" + include, ""))
    text = (rm / manifest).read_text()
    for line in dependencies:
        text = text.replace(line + "\n", "")
    (rm / manifest).write_text(text)
else:
    raise SystemExit("apply|restore [tree]")
print(f"{mode}: {rm}")
