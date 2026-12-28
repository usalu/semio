"""🔬 Inspect an already-linked component without invoking publication."""

import argparse
import hashlib
import pathlib
import subprocess


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("emitter", type=pathlib.Path)
parser.add_argument("linked", type=pathlib.Path)
parser.add_argument("cargo_output", type=pathlib.Path)
parser.add_argument("output")
options = parser.parse_args()
root = pathlib.Path(__file__).resolve().parent.parent / "🗑️generated" / "site"
name = pathlib.Path(options.output)
if name.name != options.output or options.output in ("", ".", ".."):
    parser.error("output must be a single directory name")
output = root / name
if output.exists() or output.is_symlink() or root.resolve() != root:
    parser.error("output must be unused and inside the ticket generated directory")
linked_digest = digest(options.linked)
if linked_digest != digest(options.cargo_output):
    parser.error("linked and Cargo output bytes differ")
print(f"Verified the linked byte digest against Cargo output: {linked_digest}", flush=True)
output.mkdir()
subprocess.run(
    [str(options.emitter.resolve()), "describe", str(options.linked.resolve()), "--out", str(output), "--prepare-actor"],
    check=True,
)
