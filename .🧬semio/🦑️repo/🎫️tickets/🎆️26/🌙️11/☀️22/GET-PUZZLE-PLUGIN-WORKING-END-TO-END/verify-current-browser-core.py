"""🧪 Verify current Puzzle bindings through the production browser delivery resolver."""

from argparse import ArgumentParser
from hashlib import file_digest
import json
from pathlib import Path
import subprocess
import sys
from tempfile import mkdtemp

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
parser = ArgumentParser()
parser.add_argument("receipt", nargs="?", type=Path)
parser.add_argument("--inspect-linked-core", type=Path)
options = parser.parse_args()
if (options.receipt is None) == (options.inspect_linked_core is None):
    parser.error("Provide a source receipt or one linked core for functional inspection.")
sys.dont_write_bytecode = True
from puzzle_source_snapshot import snapshot_base
from puzzle_source_witness import require_source_identity

if options.receipt:
    receipt = json.loads(options.receipt.read_text(encoding="utf-8"))
    core = Path(receipt["core"]).resolve()
    source = snapshot_base(root, "pb") / "tree"
    require_source_identity(source, receipt["sources"], (source / (ticket / "p4-profile.ts").relative_to(Path.cwd()),),
                            core.with_suffix(".d"))
else:
    core = options.inspect_linked_core.resolve()
if not core.is_relative_to(generated) or not core.is_file():
    raise SystemExit("The linked raw Wasm file is absent from ticket-generated storage.")
with core.open("rb") as stream:
    digest = file_digest(stream, "sha256").hexdigest()
    if options.receipt and digest != receipt["sha256"]:
        raise SystemExit("The linked raw Wasm differs from its compiler receipt.")

verification = "current" if options.receipt else "linked artifact"
print(f"Browser {verification} SHA-256 {digest}", flush=True)
output = Path(mkdtemp(prefix="browser-current-" if options.receipt else "browser-linked-", dir=generated))
print("Verification output", output, flush=True)
package = output / "package"
bundle = output / "bundle"
board = generated / "🏗️nakagin-capsule-tower-painted.json"


def managed(memory, tool, *arguments):
    command = ["repo", "capacity", "run", f"--memory={memory}", "--cpu=1", "--",
               "repo", "tools", "exec", "--light", tool, "--", *map(str, arguments)]
    subprocess.run(command, check=True)


subprocess.run(["repo", "tools", "exec", "--light", "python", "--",
                str(ticket / "stage-managed-bindgen.py"), "bind", str(core), str(package)], check=True)
managed(2350, "node", ticket / "ui-wasm-smoke.mjs", package, board)
managed(2350, "node", "--experimental-strip-types", ticket / "probe-puzzle-wasm-delivery.ts",
        package, bundle, "--stories")
managed(2350, "node", "--experimental-strip-types", ticket / "probe-puzzle-board-factories.ts",
        bundle, board)
print(f"Verified browser {verification} bindings, Vite story builds and four Board sessions in Node", flush=True)
