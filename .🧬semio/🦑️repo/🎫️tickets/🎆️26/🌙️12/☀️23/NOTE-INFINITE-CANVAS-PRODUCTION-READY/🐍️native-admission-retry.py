"""🔄️ Retries this ticket's native descriptor only after an initial memory-admission refusal."""

from datetime import datetime, timezone
from pathlib import Path
import json
import subprocess
import time

TICKET = Path(__file__).resolve().parent
OUTPUT = TICKET / "🗑️generated"
CANDIDATE = OUTPUT / "wasm" / "describe-zip-source-refresh-capture.json"
CANONICAL = CANDIDATE.with_name("describe-qualified-local-cache-capture.json")
MANIFEST = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml"
COMMAND = [
    "repo", "capacity", "run", "--memory=768", "--", "repo", "cargo",
    "--store=shared", "--configuration=prototype", "--parallelism=1",
    "--offload=distribute", f"--capture={CANDIDATE}", "--", "build", "--locked",
    "--manifest-path", MANIFEST, "-p", "semio-plugin-describe", "--bin", "semio-plugin-describe",
]
PROMOTE = """
import { readFile, link, unlink } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const [ticket, candidate, canonical] = process.argv.slice(1);
const bytes = await readFile(candidate);
const { capturedEmitter } = await import(pathToFileURL(join(ticket, "🐍️stage-note-component.ts")).href);
const name = process.platform === "win32" ? "semio-plugin-describe.exe" : "semio-plugin-describe";
const executable = await capturedEmitter(candidate, name, new AbortController().signal);
if (!bytes.equals(await readFile(candidate))) throw new Error("Descriptor capture changed during verification");
await link(candidate, canonical);
await unlink(candidate);
console.log(JSON.stringify({ canonical, executable }));
"""


def admit():
    """📊️ Waits for the normal admission ledger to show room for the command."""
    while True:
        try:
            result = subprocess.run(
                ["repo", "capacity", "status", "--json", "--summary"],
                check=True, capture_output=True, timeout=15,
            )
            state = json.loads(result.stdout)
            if state.get("sampleFresh") and state["headroomMegabytes"] >= 512:
                print(f"Normal admission headroom sampled at {state['headroomMegabytes']} MiB.", flush=True)
                return
        except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
            print(f"Capacity sample unavailable ({type(error).__name__}).", flush=True)
        time.sleep(15)


def admission_refusal(log, exit_code):
    """🔍️ Recognizes only an initial command-memory refusal with no compiler capture."""
    if exit_code != 2 or CANDIDATE.exists():
        return False
    tail = log_tail(log)
    return b"Capacity execution failed" in tail and b"command needs at least 512 MB of free memory" in tail


def log_tail(log):
    """📄️ Reads only the bounded tail of an attempt log."""
    with log.open("rb") as stream:
        stream.seek(max(0, log.stat().st_size - 32768))
        return stream.read()


def main():
    """🚦 Waits, runs one attempt at a time, and promotes only verified success."""
    lock = OUTPUT / "native-admission-retry.lock"
    lock.mkdir()
    try:
        delay = 15
        while not CANONICAL.exists():
            if CANDIDATE.exists():
                raise SystemExit("An existing descriptor candidate requires inspection.")
            print("Waiting for 512 MiB of normal descriptor command headroom.", flush=True)
            admit()
            stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%S%fZ")
            log = OUTPUT / f"native-emitter-admission-{stamp}.log"
            print(f"Starting the managed descriptor build. Log {log.name}", flush=True)
            with log.open("xb") as stream:
                result = subprocess.run(COMMAND, stdout=stream, stderr=subprocess.STDOUT)
            if result.returncode == 0:
                subprocess.run(
                    ["repo", "tools", "exec", "--light", "node", "--",
                     "--experimental-transform-types", "--disable-warning=ExperimentalWarning",
                     "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", "--input-type=module",
                     "-e", PROMOTE, str(TICKET), str(CANDIDATE), str(CANONICAL)],
                    check=True,
                )
                return
            if not admission_refusal(log, result.returncode):
                raise SystemExit(f"Descriptor build exited {result.returncode}. Inspect {log.name}.")
            print(f"Initial command grant refused. Resampling after {delay} seconds.", flush=True)
            time.sleep(delay)
            delay = min(120, delay * 2)
    finally:
        lock.rmdir()


if __name__ == "__main__":
    main()
