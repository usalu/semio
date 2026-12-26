"""🧊️ Port the two live CAD publication repairs to the frozen v19.2 guest sources."""
from hashlib import sha256
from pathlib import Path
import argparse
import json


MODULES = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
STORE = MODULES / "🏪️store/⚙️engine/🧳️bundle/🦀️.rs"
CHILD = MODULES / "🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group/🦀️.rs"


def insert(original, anchor, addition):
    if original.count(anchor) != 1 or addition in original:
        raise ValueError(f"expected a single unpatched anchor {anchor!r}")
    return original.replace(anchor, addition + anchor, 1)


def between(source, first, last):
    start = source.index(first)
    return source[start:source.index(last, start)]


def store_repair(base, live):
    pump = between(live, "/// 🚰️ Retires returned reads", "#[inline]\nfn batch_item_base")
    end = "                }\n"
    call = between(live, "                if publication.registry_retirement.is_some()", end) + end
    base = insert(base, "                let staged_root = publication.stage.as_ref()", call)
    return insert(base, "#[inline]\nfn batch_item_base", pump)


def child_repair(base, live):
    quote = between(live, "/// 🎟️ Quotes one child publication", "#[cfg(test)]")
    marker = "        if !group.projection_ready()"
    previous = between(base, "        if !group.publications_ready(){let _capacity=", marker)
    branch = between(live, "        if !group.publications_ready() {", marker)
    base = insert(base, "impl<'ctx, A:ArtifactApp", quote)
    return insert(base.replace(previous, "", 1), marker, branch)


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("live", type=Path)
parser.add_argument("frozen", type=Path)
parser.add_argument("record", type=Path)
parser.add_argument("--apply", action="store_true")
args = parser.parse_args()
repairs = []
for relative, name, repair in ((STORE, "store", store_repair), (CHILD, "child", child_repair)):
    original = (args.frozen / relative).read_bytes()
    live = (args.live / relative).read_bytes()
    patched = repair(original.decode(), live.decode()).encode()
    repairs.append((relative, name, original, live, patched))

if args.apply:
    args.record.mkdir(parents=True, exist_ok=False)
    for relative, name, original, _, patched in repairs:
        (args.record / f"{name}.original").write_bytes(original)
        destination = args.frozen / relative
        if destination.read_bytes() != original:
            raise RuntimeError(f"frozen base changed before writing {relative}")
        temporary = destination.with_suffix(".port")
        temporary.write_bytes(patched)
        temporary.replace(destination)

result = {
    name: {"source": str(relative), "base": sha256(original).hexdigest(),
           "live": sha256(live).hexdigest(), "ported": sha256(patched).hexdigest()}
    for relative, name, original, live, patched in repairs
}
if args.apply:
    (args.record / "source-digests.json").write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps(result, indent=2))
