"""🧾️ Writes the groups of light-groups.py (--json=) as lines for remote-exec's job-queue.py: one carried release build per group that also describes its components. Each line is independent of the others. Refuses more than 31 crates, more than 1,024 characters of names, a name used twice, a workspace or crate that the laid source does not hold. Usage: python3 -I queue-lines.py <groups.json> <laid folder> <memory MB> <seconds> <output.jsonl> [--prefix=<of the ids>]"""
import json, os, sys

# 🏔️ Measured peaks that need more than the common booking, with the broker's margin of 1.15: brep 2,925 MB.
PREFIX = next((word[9:] for word in sys.argv if word.startswith("--prefix=")), "play-light")
MORE = {"semio-s-plugin-flow-brep-component": 3400}
groups, folder, memory, seconds, out = json.load(open(sys.argv[1], encoding="utf8")), os.path.abspath(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
known = {(workspace, crate) for workspace, crates in json.load(open(folder + ".json", encoding="utf8"))["plan"] for crate in crates}
seen, lines = set(), []
for number, group in enumerate(groups, 1):
    names = ",".join(group["crates"])
    assert len(group["crates"]) <= 31 and len(names) <= 1024, group["components"]
    for crate in group["crates"]:
        assert (group["workspace"], crate) in known and crate not in seen, crate
        seen.add(crate)
    key = f"{PREFIX}-{number:02}"
    lines.append({"id": key, "memory": max([memory, *(MORE.get(crate, 0) for crate in group["crates"])]), "first": 40, "last": 30, "seconds": seconds, "words": ["--platform=darwin-arm64", f"--source={folder}", "--action=build", "--configuration=release", "--target=wasm32-wasip2", "--lib", f"--packages={names}", "--artifact-tool=plugin-describe", f"--output={os.path.dirname(folder)}/{key}", group["workspace"]]})
with open(out, "w", encoding="utf8") as file:
    file.writelines(json.dumps(line, ensure_ascii=False) + "\n" for line in lines)
print(len(lines), "lines,", len(seen), "components")
