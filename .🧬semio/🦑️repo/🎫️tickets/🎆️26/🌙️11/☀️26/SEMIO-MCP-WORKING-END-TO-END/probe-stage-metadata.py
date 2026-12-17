#!/usr/bin/env python3
"""🔎 Resolve only the retained stage with pinned Cargo and no lockfile writes."""
import hashlib
import json
import os
from pathlib import Path
import argparse
import subprocess
import sys
import stat

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
stage = generated / "native-stage"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("overlay", type=Path)
parser.add_argument("cargo", type=Path)
parser.add_argument("cargo_home", type=Path)
parser.add_argument("--no-deps", action="store_true")
parser.add_argument("--pinned-compiler-info", action="store_true")
parser.add_argument("--allow-stage-lock-update", action="store_true")
args = parser.parse_args()
overlay = args.overlay.resolve(strict=True)
declaration = json.loads((stage / "stage.json").read_text())
root = Path.cwd().resolve()
live_lock = root / "Cargo.lock"
stage_lock = overlay / "Cargo.lock"
for path in (live_lock, stage_lock):
    info = path.lstat()
    if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
        raise SystemExit(f"separate regular single-link lock required: {path}")
if os.path.samefile(live_lock, stage_lock):
    raise SystemExit("live and overlay lock must have distinct identities")
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
before = {"liveLock":sha(live_lock), "stageLock":sha(stage_lock), "liveSources":{}, "stageSources":{}}
for path in declaration["bases"]:
    expected = (stage / "tree" / path).read_bytes()
    actual = (overlay / path).read_bytes()
    if hashlib.sha256(actual).digest() != hashlib.sha256(expected).digest():
        raise SystemExit(f"retained overlay no longer matches staged file: {path}")
    before["liveSources"][path] = sha(root / path)
    before["stageSources"][path] = hashlib.sha256(actual).hexdigest()
environment = dict(os.environ, CARGO_HOME=str(args.cargo_home.resolve(strict=True)))
if args.pinned_compiler_info:
    rustc = args.cargo.resolve(strict=True).with_name("rustc" + args.cargo.suffix)
    environment.update(RUSTC=str(rustc.resolve(strict=True)), CARGO_BUILD_RUSTC=str(rustc), RUSTC_WRAPPER="", CARGO_BUILD_RUSTC_WRAPPER="")
command = [str(args.cargo.resolve(strict=True)), "metadata", "--offline", "--format-version", "1"]
if not args.allow_stage_lock_update:
    command.append("--locked")
if args.no_deps:
    command.append("--no-deps")
stem = "native-stage-metadata-no-deps" if args.no_deps else "native-stage-metadata"
with (generated / (stem + ".json")).open("w") as output, (generated / (stem + ".err")).open("w") as error:
    result = subprocess.run(command, cwd=overlay, env=environment, stdout=output, stderr=error, check=False)
after = {"liveLock":sha(live_lock), "stageLock":sha(stage_lock), "liveSources":{}, "stageSources":{}}
for path in declaration["bases"]:
    after["liveSources"][path] = sha(root / path)
    after["stageSources"][path] = sha(overlay / path)
(generated / "native-stage-metadata-digests.json").write_text(json.dumps({"before":before,"after":after}, ensure_ascii=False, indent=2)+"\n")
if before["liveLock"] != after["liveLock"] or before["liveSources"] != after["liveSources"] or before["stageSources"] != after["stageSources"]:
    raise SystemExit("live or staged source changed during metadata")
print(f"pinned offline {'isolated-lock-update' if args.allow_stage_lock_update else 'locked'} metadata exit={result.returncode}")
sys.exit(result.returncode)
