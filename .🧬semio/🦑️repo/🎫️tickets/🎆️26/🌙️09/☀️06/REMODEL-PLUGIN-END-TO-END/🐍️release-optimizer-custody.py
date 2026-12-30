"""🧮 Replays the scoped optimizer admission candidate on the reviewed release tooling."""

import hashlib
import sys
from pathlib import Path


checkout = Path(sys.argv[1])
native = Path("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build")
component = native / "🧩️component-pass/🟦️.ts"
paths = [
    (native / "🧩️component-pass/🧮️stage-memory/🟦️.ts", "11a98c07f1b3", "361c9daf57d2"),
    (native / "🗃️stage-cache/🟦️.ts", "3a9042a30ec2", "1d33cac8a5d9"),
    (Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/☁️stage-fleet/🟦️.ts"), "cc338b1ba80e", "86fa8ec66ee6"),
    (Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts"), "8895e31825d5", "a4a9dd5fc1c1"),
]

def check(data, expected, path):
    actual = hashlib.sha256(data).hexdigest()
    if not actual.startswith(expected):
        raise ValueError(f"Optimizer tooling changed at {path}: {actual[:12]}")

changes = {}
for path, before, after in paths:
    destination = checkout / path
    candidate = path.read_bytes()
    check(candidate, after, path)
    if destination.read_bytes() != candidate:
        check(destination.read_bytes(), before, destination)
        changes[destination] = candidate

path = checkout / component
old = path.read_text()
live = component.read_bytes()
check(live, "2b927f98b0e6", component)
if "  const reserveOptimizer=" not in old:
    check(path.read_bytes(), "e274dbf647bf", path)
    current = live.decode("utf-8").splitlines()
    patch = "\n".join(line for line in current if line.startswith(("  const reserveOptimizer=", "  const stageMemory=createStageMemoryV1(")))
    original = next(line for line in old.splitlines() if line.startswith("  const stageMemory=createStageMemoryV1("))
    assert patch.count("const ") == 3 and old.count(original) == 1
    updated = old.replace(original, patch).replace("import {createStageMemoryV1,", "import {acquireOptimizerMemoryV1,createStageMemoryV1,", 1)
    changes[path] = updated.encode("utf-8")

for destination, content in changes.items():
    destination.write_bytes(content)
    print(destination.relative_to(checkout), flush=True)
