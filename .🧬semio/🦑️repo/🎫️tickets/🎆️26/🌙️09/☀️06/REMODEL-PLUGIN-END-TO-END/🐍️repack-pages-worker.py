"""🧵️ Reuse an audited Pages payload and materialize the current release-pin shard worker."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("baseline", type=Path)
parser.add_argument("receipt", type=Path)
parser.add_argument("pinned", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("--modules", type=Path)
parser.add_argument("--shell", type=Path)

args = parser.parse_args()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
source, destination = args.baseline.resolve(), args.output.resolve()
if not source.is_relative_to(generated) or not destination.is_relative_to(generated):
    raise SystemExit("Both sites must be inside the ticket's generated directory")
worker = Path("🔌️plugin-modules/🧵️shard/🟨️shard-worker.js")
hash_file = lambda path: hashlib.file_digest(path.open("rb"), "sha256").hexdigest()
original = json.loads(args.receipt.read_text())
entries = {row["path"]: row for row in original["inventory"]}
if original["findings"] or Path(original["root"]).resolve() != source:
    raise SystemExit("Expected the audited baseline receipt")
files = {p.relative_to(source).as_posix() for p in source.rglob("*") if p.is_file()}
if files != set(entries) or any(hash_file(source / path) != row["sha256"] for path, row in entries.items()):
    raise SystemExit("The baseline no longer matches its audited files")
manifest = json.loads((source / "🧾️packed.json").read_text())
if any(row["path"] == worker.as_posix() for row in manifest["files"]):
    raise SystemExit("The worker is listed as a packed payload and needs a full release build")

stage = destination.with_name(destination.name + ".pending")
if destination.exists() or stage.exists():
    raise SystemExit("Expected new output paths")
shutil.copytree(source, stage, copy_function=os.link)
replacement = stage / worker.with_suffix(".fresh.js")
component = Path("🔌️plugin-modules/📸️remodel")
bun = ["repo", "tools", "exec", "--light", "bun", "--"]

try:
    subprocess.run([*bun, str(ticket / "📜️shard-worker-regen.ts"), str(replacement), str(args.pinned.resolve())], check=True)
    ready = replacement.read_text()
    if "grantWasmMemoryStream(bytes.body, memoryBytes)" not in ready:
        raise SystemExit("The replacement must be the streamed worker")
    if args.modules is None and hash_file(replacement) == entries[worker.as_posix()]["sha256"]:
        raise SystemExit("The baseline already has the streamed worker")
    os.replace(replacement, stage / worker)
    if args.modules is None:
        stage.rename(destination)
    else:
        if args.shell is None or any(not row["path"].startswith(component.as_posix() + "/") for row in manifest["files"]):
            raise SystemExit("An isolated component repack needs the owning shell and a component-only packed manifest")
        modules = args.modules.resolve()
        expected = (modules / "core.sha256").read_text().strip()
        core = modules / "📸️remodel/semio_hub_remodel_component.core.wasm"
        if hash_file(core) != expected:
            raise SystemExit("Native module core differs from its receipt")
        shutil.rmtree(stage / component)
        (stage / "🧾️packed.json").unlink()
        subprocess.run([*bun, str(ticket / "📜️copy-remodel-browser-module.ts"), str(stage), str(modules), str(args.pinned.resolve()), str(args.shell.resolve())], check=True)
        for relative in entries:
            if relative.startswith(component.as_posix() + "/") and relative.endswith("/offload.wasm") and not (stage / relative).is_file():
                os.link(source / relative, stage / relative)
        environment = {**os.environ, "SEMIO_REMODEL_TICKET_SOURCE_ROOT": str(args.pinned.resolve()), "SEMIO_REMODEL_EXPECTED_CORE_SHA256": expected}
        subprocess.run([*bun, str(ticket / "📜️release-browser-pack.ts"), str(stage)], env=environment, check=True)
        subprocess.run([sys.executable, "-I", str(ticket / "🐍️site-publish.py"), str(stage), str(destination)], check=True)
        shutil.rmtree(stage)

except BaseException:
    shutil.rmtree(stage, ignore_errors=True)
    raise
