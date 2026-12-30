"""🧭 Wait for the shared scheduler source, then request one governed Remodel build."""
from pathlib import Path
from subprocess import run
from time import monotonic, sleep
import sys

workspace = Path.cwd()
build = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
caller = build / "📥️caller/📋️contract/🟦️.ts"
generation = build / "🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/🟦️.ts"
previous = None
deadline = monotonic() + 7200

while monotonic() < deadline:
    if caller.is_file():
        source = caller.read_bytes()
        dependency = generation.read_bytes() if generation.is_file() else b""
        if b"TaskGenerationReceiptDataV1" not in source or b"TaskGenerationReceiptDataV1" in dependency:
            ready = source, dependency
            if ready == previous:
                print("Shared scheduler import is published. Requesting the governed Remodel bundle.", flush=True)
                sys.exit(run([
                    "repo", "run", "@semio-tech/framework-os-dev:build-local-bundle-remodel-react-release",
                    "--configuration=release", "--source=snapshot", "--parallel=1",
                ], cwd=workspace).returncode)
            previous = ready
        else:
            previous = None
    sleep(15)

print("Shared scheduler receipt source was still unavailable after two hours.", flush=True)
sys.exit(75)
