"""🔎️ Audit exact retained Cargo dependency identities without mutating build caches."""
import json
import sys
from pathlib import Path

ticket = Path(__file__).resolve().parent
build = ticket / "🗑️generated/builder/lane-wasip2/b"
roots = [build / "wasm32-wasip2/prototype/build", build / "prototype/build"]
index = {}
for root in roots:
    for fingerprint in root.glob("*/*/fingerprint/lib-*"):
        if fingerprint.suffix or not fingerprint.with_suffix(".json").is_file():
            continue
        key = fingerprint.read_text().strip()
        if key:
            index.setdefault(key, []).append(fingerprint)

actor_leaf = "--actor-leaf" in sys.argv
target = roots[0] / ("semio-framework-actor-retained-context/e4b9efd46d05eae3/fingerprint/lib-semio_framework_actor_retained_context" if actor_leaf else "semio-hub-puzzle-component/0e3ed1371b665ee9/fingerprint/lib-semio_hub_puzzle_component")
visited = set()
missing = {}
ambiguous = {}
packages = {}
dependencies = {}


def visit(fingerprint):
    if fingerprint in visited:
        return
    visited.add(fingerprint)
    dependencies[fingerprint] = []
    data = json.loads(fingerprint.with_suffix(".json").read_text())
    packages.setdefault(fingerprint.parents[2].name, []).append(fingerprint)
    for _, alias, _, value in data["deps"]:
        key = value.to_bytes(8, "little").hex()
        matches = index.get(key, [])
        if not matches:
            missing.setdefault((alias, key), []).append(fingerprint)
        elif len(matches) != 1:
            ambiguous[(alias, key)] = matches
        else:
            dependencies[fingerprint].append(matches[0])
            visit(matches[0])


visit(target)
print("selected", target)
print("closure", len(visited), "packages", len(packages), "missing", len(missing), "ambiguous", len(ambiguous))
for (alias, key), owners in sorted(missing.items()):
    print("MISSING", alias, key, "required by", ",".join(sorted({p.parents[2].name for p in owners})))
for (alias, key), matches in sorted(ambiguous.items()):
    print("AMBIGUOUS", alias, key, len(matches))
for name in ("semio-plugin-instance-commands", "semio-plugin-runtime-ops", "semio-framework-actor", "semio-plugin-reactor-turn", "semio-plugin-reactor-wit-bridge", "semio-plugin-reactor-context", "semio-plugin", "semio-s-artifact-puzzle-2d-v1", "semio-hub-puzzle", "semio-hub-puzzle-component"):
    for fingerprint in packages.get(name, []):
        print("SELECTED", name, fingerprint.parents[1].name, int(fingerprint.stat().st_mtime))

changed = set()
unavailable = []
for fingerprint in visited:
    package = fingerprint.parents[2].name
    unit = fingerprint.parents[1]
    crate = fingerprint.name.removeprefix("lib-")
    outputs = list((unit / "out").glob(f"lib{crate}-*.rmeta")) + list((unit / "out").glob(f"lib{crate}-*.rlib")) + list((unit / "out").glob(f"lib{crate}-*.so"))
    if not outputs and package != "semio-hub-puzzle-component":
        unavailable.append((package, unit.name, crate))
    if not package.startswith("semio-"):
        continue
    depfiles = list((unit / "out").glob(f"{crate}-*.d"))
    if not depfiles:
        continue
    line = depfiles[0].read_text(errors="replace").splitlines()[0]
    if ": " not in line:
        continue
    stamp = fingerprint.with_suffix(".json").stat().st_mtime
    for token in line.split(": ", 1)[1].split():
        path = Path(token)
        if path.is_file() and path.stat().st_mtime > stamp:
            changed.add(fingerprint)
            break

dirty = set(changed)
while True:
    added = {owner for owner, children in dependencies.items() if any(child in dirty for child in children)} - dirty
    if not added:
        break
    dirty.update(added)
print("FIRST_PARTY_SOURCE_NEWER", len(changed), "DEPENDENT_UNITS", len(dirty), "UNAVAILABLE_LIBRARIES", len(unavailable))
for package, unit, crate in sorted(unavailable):
    print("UNAVAILABLE", package, unit, crate)
for name in ("semio-plugin-instance-commands", "semio-plugin-runtime-ops", "semio-framework-actor", "semio-plugin-reactor-turn", "semio-plugin-reactor-wit-bridge", "semio-plugin-reactor-context", "semio-plugin", "semio-s-artifact-puzzle-2d-v1", "semio-hub-puzzle", "semio-hub-puzzle-component"):
    for fingerprint in packages.get(name, []):
        print("FRESHNESS", name, fingerprint.parents[1].name, "source-newer", fingerprint in changed, "dependency-dirty", fingerprint in dirty)

if actor_leaf:
    crate = "semio_framework_actor_retained_context"
    source = Path.cwd() / "🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs"
    output = ticket / "🗑️generated/wasip2-actor-direct.rmeta"
    args = [str(source), "--crate-name", crate, "--crate-type", "rlib", "--edition", "2021", "--target", "wasm32-wasip2", "--emit", "metadata", "-Z", "threads=1", "-C", "metadata=semio_actor_direct_witness", "-o", str(output)]
    data = json.loads(target.with_suffix(".json").read_text())
    for _, alias, _, value in data["deps"]:
        key = value.to_bytes(8, "little").hex()
        matches = index.get(key, [])
        if len(matches) != 1:
            raise RuntimeError((alias, key, len(matches)))
        unit = matches[0].parents[1]
        crate_name = matches[0].name.removeprefix("lib-")
        outputs = list((unit / "out").glob(f"lib{crate_name}-*.rmeta")) or list((unit / "out").glob(f"lib{crate_name}-*.rlib")) or list((unit / "out").glob(f"lib{crate_name}-*.so"))
        if len(outputs) != 1:
            raise RuntimeError((alias, unit, outputs))
        args.extend(["--extern", f"{alias}={outputs[0]}"])
    for directory in sorted({p.parents[1] / "out" for p in visited}):
        args.extend(["-L", f"dependency={directory}"])
    response = ticket / "🗑️generated/wasip2-actor-direct.args"
    response.write_text("\n".join(args) + "\n")
    print("CANDIDATE_COMMAND", "repo tools exec --light rustc -- @" + str(response))
    print("CANDIDATE_ONLY", "not executed; Cargo profile and environment parity are not proved")
