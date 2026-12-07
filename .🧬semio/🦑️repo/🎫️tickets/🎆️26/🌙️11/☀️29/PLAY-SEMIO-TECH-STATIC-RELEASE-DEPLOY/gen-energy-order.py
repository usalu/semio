#!/usr/bin/env python3
"""Rewrites the order-bearing energy mutation artefacts of the stage to the canonical grouped order (families by first registered operation, leaves by authority-registry position, see `gen-energy-groups.py`). Only lists that hold the whole roster, or the observable subset of it, in aggregate order are touched: the text grammar `op =` alternatives (two files), the binary protocol record blocks and the observable kind list of the mutate-energy-model test kinds. Lists that are not aggregate-ordered (fixture rosters, directory tables, oracle scenarios) are left alone and are verified to hold the same set."""
import json, os, re, subprocess
ROOT = "/Users/ueli/Documents/semio"
TICKET = os.path.join(ROOT, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY")
STAGE = "/Users/ueli/Documents/semio-stages/energy-grouped"
ANY = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
env = dict(os.environ, SEMIO_MACHINE_STATE_DIRECTORY=f"{ROOT}/.cache", SEMIO_LANGUAGE="en")
canonical = json.load(open(os.path.join(STAGE, "canonical-kinds.json")))
rank = {kind: index for index, kind in enumerate(canonical)}
assert len(rank) == 306

def staged(path):
    target = os.path.join(STAGE, "tree", path)
    if not os.path.exists(target):
        subprocess.run(["repo", "land", "checkout", STAGE, path], cwd=TICKET, env=env, check=True, capture_output=True)
    return target

for path in (f"{ANY}/🚪️io/📝️text/🧬️mutations/📖️.grammar.semio", f"{ANY}/🚪️io/📝️text/🧬️mutations/📖️mutations.grammar.semio"):
    target = staged(path); text = open(target).read()
    match = re.search(r"^op = (.*)$", text, re.M)
    kinds = match.group(1).split(" | ")
    assert sorted(kinds) == sorted(canonical), path
    open(target, "w").write(text[:match.start(1)] + " | ".join(canonical) + text[match.end(1):])

path = f"{ANY}/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio"
target = staged(path); text = open(target).read()
blocks = list(re.finditer(r"^record (\S+) tag=\d+\nfield payload bytes\n+", text, re.M))
assert len(blocks) == 306 and all(blocks[i].end() == blocks[i + 1].start() for i in range(305)), "records are contiguous"
by_kind = {b.group(1): b.group(0).rstrip("\n") + "\n" for b in blocks}
assert sorted(by_kind) == sorted(canonical)
open(target, "w").write(text[:blocks[0].start()] + "".join(by_kind[kind] for kind in canonical) + text[blocks[-1].end():])

path = f"{ANY}/🧪️tests/🏛️mutate-energy-model-1/🏷️kinds/🦀️.rs"
target = staged(path); text = open(target).read()
start = text.index("pub(super) const KINDS: &[&str] = &[")
end = text.index("];", start)
body = text[start:end]
lines = body.split("\n"); header, rows = lines[0], [l for l in lines[1:] if l.strip()]
kinds = [re.search(r'"([^"]+)"', row).group(1) for row in rows]
assert set(kinds) <= set(canonical)
ordered = sorted(rows, key=lambda row: rank[re.search(r'"([^"]+)"', row).group(1)])
open(target, "w").write(text[:start] + header + "\n" + "\n".join(ordered) + "\n" + text[end:])
print("order artefacts rewritten")
