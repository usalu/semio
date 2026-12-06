"""🧪 Materialize a bounded copy of receipt-bound interface test sources."""
from hashlib import sha256
import json
from pathlib import Path
import re
import sys
import tomllib

source, stage, packages, typescript = (Path(arg).resolve(strict=True) for arg in sys.argv[1:5])
receipt = (source / ".snapshot.json").read_bytes()
subject = json.loads(receipt)
modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
process = Path("🧰️framework/🔨️modules/🏃️process")
build = modules / "📚️library/🏗️build"
launcher = modules / "🚀️launcher/🗂️registry/🔣️.json"
entries = [
    modules / "⌨️cli/🧭️repo-cli/🌳️command-tree/🧪️tests/🟦️.ts",
    build / "🗂️queries/🧪️tests/🟦️.ts",
    build / "🕸️graph/🔍️projection/🧪️tests/🟦️.ts",
    build / "🔬️test-file/🎯️affected/🧪️tests/🟦️.ts",
    process / "🧪️testing/🟨️bun/🧯️ceiling/📜️script.ts",
    build / "🗄️cas/⌨️command/🟦️.ts",
    build / "🗄️cas/🌡️partition/🟦️.ts",
    build.parent / "🕸️dependencies/🧭️direction/🚀️bootstrap/🟨️.cjs",
    build.parent / "🕸️dependencies/🧭️direction/🏗️construction/🟨️.cjs",
    Path(json.loads((source / launcher).read_bytes())["language"]["protocol"]),
]
queue = [*entries, launcher, Path("package.json"), Path("📋️project.json"), Path("bunfig.toml"),
         process / "🧰️tools/🔣️.json", process / "🧪️testing/🟨️bun/🚧️operands/🧬️schema/🔣️.json",
         build / "🗄️cas/📋️status/🧬️schema/🔣️.json", build / "🗄️cas/📋️status/🧪️tests/🔣️.json"]
queue.extend(path.relative_to(source) for entry in entries for path in (source / entry).parent.glob("*.json"))
bun_config = tomllib.loads((source / "bunfig.toml").read_text())
queue.extend(Path(path) for path in (*bun_config["preload"], *bun_config["test"]["preload"]))
graph_roster = build / "🕸️graph/🔐️authority/📋️sources/🔣️.json"
materials = json.loads((source / graph_roster).read_bytes())
queue.extend(build.parent / path for field in ("graphSelf", "graphAdditional") for path in materials[field])
queue.extend(build / "🧬️schema" / name for name in ("📣️publication.json", "🚪️admission.json", "📋️owners.json", "🚪️selection.json"))
queue.append(modules / "🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json")
queue.append(launcher.parent.parent / "📦️workspaces/🧬️schema/🔣️.json")
queue.extend(Path(name) / "package.json" for name in json.loads((source / "package.json").read_bytes())["workspaces"])
pattern = re.compile(r"""(?:\bfrom\s*|\bimport\s*(?:\(\s*(?:/\*[^*]*\*/\s*)*)?|\brequire\(\s*|\bnew URL\(\s*)["'](\.{1,2}/[^"'\r\n]+)["']""")
observed = {}
total = 0
while queue:
    item = queue.pop()
    if item in observed:
        continue
    origin = source / item
    if origin.is_symlink() or not origin.is_file():
        raise ValueError(f"Expected physical Source file: {item}")
    data = origin.read_bytes()
    total += len(data)
    if len(observed) >= 6000 or total > 64 << 20 or len(str(stage / item)) > 256:
        raise ValueError(f"Bounded interface Source exceeded: {item}")
    observed[item] = sha256(data).hexdigest()
    target = stage / item
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
    if origin.suffix not in {".ts", ".mts", ".cts", ".js", ".mjs", ".cjs", ".tsx"}:
        continue
    for match in pattern.finditer(data.decode()):
        candidate = origin.parent / match[1]
        if candidate.is_file():
            queue.append(candidate.resolve().relative_to(source))
roster_digest = sha256()
with (source / ".snapshot.rows").open("rb") as rows:
    matched = 0
    for raw in rows:
        roster_digest.update(raw)
        kind, path, digest = raw.decode("utf-8").rstrip("\n").split("\t", 3)[:3]
        relative = Path(path)
        if relative in observed:
            if kind != "f" or observed[relative] != digest:
                raise ValueError(f"Interface Source differs from registered material: {path}")
            matched += 1
if roster_digest.hexdigest() != subject["digest"] or matched != len(observed) or (source / ".snapshot.json").read_bytes() != receipt:
    raise ValueError("Interface Source was not completely verified against the retained cut")
lock_bytes = (Path(subject["origin"]) / "bun.lock").read_bytes()
lock = json.loads(lock_bytes)["packages"]
package_pins = json.loads((packages.parent / "receipt.json").read_bytes())
if any(pin != lock.get(name, [None])[-1] for name, pin in package_pins.items()):
    raise ValueError("Physical test clients differ from the selected test dependency lock")
node_modules = stage / "node_modules"
node_modules.mkdir(exist_ok=True)
for package in packages.iterdir():
    link = node_modules / package.name
    if link.resolve() != package:
        link.symlink_to(package)
if json.loads((typescript.parent / "receipt.json").read_bytes())["typescript"] != lock["typescript"][-1]:
    raise ValueError("TypeScript differs from the frozen package pin")
typescript_link = node_modules / "typescript"
if typescript_link.resolve() != typescript / "typescript":
    typescript_link.symlink_to(typescript / "typescript")
(stage / "interface-source.json").write_text(json.dumps({
    "snapshot": subject, "testDependencyLock": sha256(lock_bytes).hexdigest(), "files": {path.as_posix(): digest for path, digest in sorted(observed.items())}
}, ensure_ascii=False))
print(f"{len(observed)} registered files, {total} bytes", flush=True)
