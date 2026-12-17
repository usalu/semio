"""🔍 Verify (closure audited by blob identity) the successfully linked Puzzle guest, descriptors and six actor roles."""

from argparse import ArgumentParser
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import mkdtemp

root = Path.cwd()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
parser = ArgumentParser()
producer = parser.add_mutually_exclusive_group(required=True)
producer.add_argument("--source-stamp", type=Path)
producer.add_argument("--inspect-linked-component", type=Path)
parser.add_argument("--build-log", type=Path, required=True)
options = parser.parse_args()
sys.dont_write_bytecode = True
from puzzle_source_snapshot import snapshot_base

base = "semio_hub_puzzle_component"
verification = "current" if options.source_stamp else "linked artifact"
component = (options.inspect_linked_component or
             generated / "builder/lane-wasip2/t/wasm32-wasip2/prototype" / f"{base}.wasm").resolve()

with options.build_log.open(encoding="utf-8") as log:
    lines = (line.strip() for line in log)
    finished = False
    expected_digest = None
    for line in lines:
        if line.startswith("Finished `prototype` profile"):
            finished = True
        if line.startswith("Current WASIp2 component SHA-256 "):
            expected_digest = line.rsplit(" ", 1)[1]
if options.source_stamp and (not finished or expected_digest is None):
    raise SystemExit("The current WASIp2 build has no successful Cargo receipt with a component digest.")
if not finished:
    raise SystemExit("The linked WASIp2 component has no successful Cargo receipt.")
if not component.is_relative_to(generated) or not component.is_file():
    raise SystemExit("The linked WASIp2 file is absent from ticket-generated storage.")
with component.open("rb") as stream:
    digest = file_digest(stream, "sha256").hexdigest()
if expected_digest is not None and digest != expected_digest:
    raise SystemExit("The component differs from the compiler receipt.")
if options.source_stamp:
    expected_sources = {filename: expected for expected, filename in
                        (line.split("\t", 1) for line in options.source_stamp.read_text(encoding="utf-8").splitlines())}
    closure = subprocess.run([sys.executable, "-B", str(ticket / "audit-snapshot-closure.py"), str(snapshot_base(root, "p2")),
                              str(component.with_suffix(".d"))], text=True, capture_output=True)
    print(closure.stdout.strip(), flush=True)
    if closure.returncode:
        raise SystemExit("Closure sources differ from the snapshot blobs.")

output = Path(mkdtemp(prefix="guest-current-" if options.source_stamp else "guest-linked-", dir=generated))
print("Verification output", output, flush=True)
print(f"WASIp2 {verification} component SHA-256 {digest}", flush=True)

def managed(memory, tool, *args, stdout=None, stderr=None, env=None):
    command = ["repo", "capacity", "run", f"--memory={memory}", "--cpu=1", "--",
               "repo", "tools", "exec", "--light", tool, "--", *map(str, args)]
    subprocess.run(command, cwd=root, env=env, stdout=stdout, stderr=stderr, check=True)

managed(1800, "node", root / "node_modules/@bytecodealliance/jco/dist/jco.js", "transpile",
        component, "-o", output, "--name", base, "--instantiation", "async", "--map",
        "semio:framework/pure=./🟨️.js", "semio:framework/host-async=./🟨️.js")
managed(256, "python", ticket / "guest-wasm-locals.py", component, "50000")
managed(256, "python", ticket / "guest-wasm-stack.py", output / f"{base}.core.wasm",
        "--expected-stack", "8388608", "--expected-memory-maximum", "8192")
managed(512, "bun", ticket / "guest-browser-probe.ts", "prepare", "current", output)
node = ("--v8-pool-size=1", "--experimental-wasm-jspi")
descriptor_exit = f"""import {{ appendFileSync as emitDescriptor }} from "node:fs";
process.stdout.write = chunk => {{
  emitDescriptor({json.dumps(str(output / "probe.b64"))}, chunk);
  return true;
}};
"""
descriptor_probe = descriptor_exit + (output / "probe-source.mjs").read_text(encoding="utf-8")
(output / "probe.b64").write_bytes(b"")
managed(2350, "node", *node, "--input-type=module", "--eval",
        descriptor_probe, output / f"{base}.js", stdout=subprocess.DEVNULL)
managed(512, "bun", ticket / "guest-browser-probe.ts", "finalize", "current", output)

declared = root / "🌎️hub/🧩️compositions/🧩️puzzle/🧩️component"
drift = [name for name, same in (
    ("Descriptor Pack drift", (declared / "🛂️.descriptor.semio").read_bytes() == (output / "🛂️.descriptor.semio").read_bytes()),
    ("Descriptor JSON drift", json.loads((declared / "🔣️.json").read_text(encoding="utf-8")) == json.loads((output / "🔣️.json").read_text(encoding="utf-8"))),
) if not same]
for name in drift:
    print(name, flush=True)

probe = output / "editor-probe.mjs"
managed(512, "bun", "build", "--target=node", "--outfile", probe, ticket / "guest-editor-probe.ts")
failures = []


def actor(dimension, role, locale, *flags, scenario="lifecycle", material_nodes=None):
    app = f"s.puzzle.puzzle{dimension}d@1/*#{role}"
    file = output / f"{role}-{dimension}d-{locale}-{scenario}.log"
    environment = {**os.environ, "PUZZLE_LOCALE": locale}
    environment.pop("PUZZLE_ITEM_TENURE", None)
    if material_nodes is not None:
        environment["PUZZLE_OWNED_NODES"] = str(material_nodes)
    try:
        with file.open("wb") as log:
            managed(2350, "node", *node, ticket / "guest-sync-output.mjs", probe,
                    output / "🌉️bridge.js", app, *flags, stdout=log, stderr=subprocess.STDOUT,
                    env=environment)
    except subprocess.CalledProcessError as error:
        failures.append(file.name)
        print(f"Failed {file.name} with exit {error.returncode}", flush=True)
    else:
        print(f"Passed {file.name}", flush=True)


for route, flags in (("inline", ()), ("file-picker", ("--owned-material-chunked",))):
    actor(2, "editor", "de", "--genesis", "--owned-material", *flags, "--add-node",
          "--history-roundtrip", "--document-history-diagnostic", "--sqlite-replay",
          "--ingress-receipt-diagnostic", scenario=f"constrained-{route}", material_nodes=512)


actor(2, "editor", "de", "--genesis", "--owned-material", "--cancel-material",
      "--ingress-receipt-diagnostic", scenario="constrained-import-cancel", material_nodes=512)

actor(2, "editor", "de", "--renderer-original-stock", "--genesis", "--owned-material", "--owned-material-chunked",
      "--cancel-material", "--drain-after-retire", "--retry-source-close", scenario="renderer-file-picker-cancel", material_nodes=512)

for dimension in (2, 3, 5):
    edit = "--add-node" if dimension == 2 else "--geometry"
    for locale in ("en", "de"):
        actor(dimension, "editor", locale, "--genesis", edit, "--history-roundtrip",
              "--document-history-diagnostic", "--sqlite-replay")
        actor(dimension, "viewer", locale)
actor(3, "editor", "de", "--genesis", "--geometry", "--translate-3d", scenario="translation")
actor(5, "editor", "de", "--genesis", "--geometry", "--checkpoint-5d", scenario="checkpoint")

for route, flags in (("inline", ()), ("file-picker", ("--owned-material-chunked",))):
    actor(2, "editor", "de", "--renderer-original-stock", "--genesis", "--owned-material", *flags,
          "--add-node", "--history-roundtrip", "--document-history-diagnostic", "--sqlite-replay",
          "--ingress-receipt-diagnostic", scenario=f"renderer-{route}", material_nodes=512)

if failures or drift:
    raise SystemExit(f"{len(failures)} actor invocations failed, descriptor drift {drift}. See {output}")
print(f"Verified the WASIp2 {verification} descriptor Pack, matching JSON and 20 actor invocations", flush=True)
