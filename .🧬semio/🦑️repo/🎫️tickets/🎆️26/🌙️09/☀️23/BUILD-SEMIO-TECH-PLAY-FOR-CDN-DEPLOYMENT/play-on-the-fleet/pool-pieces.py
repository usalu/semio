"""🧩 Writes play's pieces for feed-pool.py from the order of play-idle-queue.jsonl, stdio-media, stdio-binary and stdio-image first. Without --group each light component is built alone for wasm, and described too with --describe. With --group=<n> up to n components of one workspace share a job that also describes them: that paid off only until the macro repair of 1 January 2027, when about 110 units above wit_bindgen_rust_macro compiled anew in every job. Usage: python3 -I pool-pieces.py <play-idle-queue.jsonl> <closures.json> <output.jsonl> <digest of the laid source> [--group=<n>] [--describe] [--memory=<MB>] [--only=<machine,…>] [--done=<component,…>] [--rank=<n>] [--prefix=<of the ids>]"""
import json, sys

plain = [word for word in sys.argv[1:] if not word.startswith("--")]
options = dict(word[2:].partition("=")[::2] for word in sys.argv[1:] if word.startswith("--"))
lines = [json.loads(text) for text in open(plain[0], encoding="utf8") if text.strip()]
closures = {row["crate"]: row for row in json.load(open(plain[1], encoding="utf8"))}
FIRST = [f"semio-hub-stdio-{name}-component" for name in ("media", "binary", "image")]
size, done = int(options.get("group", 1)), set(options.get("done", "").split(","))
crate_of = lambda line: next(word[11:] for word in line["words"] if word.startswith("--packages="))
place = lambda crate: FIRST.index(crate) if crate in FIRST else len(FIRST)
groups = []
for line in sorted(lines, key=lambda line: place(crate_of(line))):
    row = {**closures[crate_of(line)], "memory": max(line["memory"], int(options.get("memory", 0)))}
    if row["component"] in done:
        continue
    if groups and groups[-1][0]["workspace"] == row["workspace"] and len(groups[-1]) < size:
        groups[-1].append(row)
    else:
        groups.append([row])
pieces = []
for number, group in enumerate(groups, 1):
    names = [row["component"] for row in group]
    pieces.append({
        "id": f"{options['prefix']}-{number:02}" if size > 1 else options.get("prefix", "play-wasm") + "-" + names[0],
        "action": "build", "configuration": "release", "target": "wasm32-wasip2", "kind": "--lib", "folder": plain[3], "workspace": group[0]["workspace"],
        "packages": ",".join(row["crate"] for row in group),
        **({"extra": ["--artifact-tool=plugin-describe"]} if size > 1 or "describe" in options else {}),
        **({"only": options["only"].split(",")} if "only" in options else {}),
        "memory": max(row["memory"] for row in group), "seconds": 1800 + 450 * len(group), "room": 2 if "g1-m22" not in options.get("only", "") else 3, "rank": int(options.get("rank", 6)),
        "crates": sorted({name for row in group for name in row["names"]}),
    })
with open(plain[2], "w", encoding="utf8") as file:
    file.writelines(json.dumps(piece, ensure_ascii=False) + "\n" for piece in pieces)
print(len(pieces), "pieces,", sum(len(group) for group in groups), "components")
