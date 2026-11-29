"""🧾️ A first reading of what `plan.py` and `cover.ts` found for a person, for the hand that writes `people/<id>.ts`: draft.py <cover file> <id> prints per scale the located shapes that are one loft of the body (`loft`), the straight slender boxes (`tube`), the shapes that stand for several solids of their bone (an outline spec per view) and everything else (`look`), with the pieces that an earlier lane stacked beside a shape."""
import glob, json, re, sys
cover, name = sys.argv[1], sys.argv[2]
a = json.load(open(glob.glob(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/{name}/🔣️.json")[0]))["asset"]
out = {}
for line in open(cover).read().splitlines():
    m = re.match(r"^(\d+) (\w+) (\+?)(\S+?)(?:@(\S+) (\S+))?(?: \((\S+)\))?: (.*)$", line)
    if not m: print("??", line[:120]); continue
    scale, view, plus, sid, bone, kind, _, rest = m.groups()
    body = {b["id"]: b for b in a["volumes"][scale]["body"]}
    if plus:
        best = re.findall(r"(\S+) (\d+)%", rest)
        if not best or int(best[0][1]) < 60: out.setdefault(scale, []).append(f"look  {view:9} solid {sid} ({body[sid]['kind']}@{body[sid]['bone']}) is under no shape to 60 %: {rest[:80]}")
        continue
    held = re.findall(r"([\w-]+)\((\w+)@([\w-]+)\)", rest.split(" | ")[0])
    stem = re.sub(r"-[lr]$", "", sid)
    same = [h for h in held if h[2] == bone or h[0].startswith(stem)]
    others = [h[0] for h in same if h[0] != sid]
    pieces = sorted({s["id"] for v in a["representations"][scale]["geometry"].values() for s in v if re.match(re.escape(sid) + r"-(fill-\w+|\d+|l\d+)$", s["id"]) and s["id"] not in body})
    extra = f" pieces {','.join(pieces)}" if pieces else ""
    b = body.get(sid)
    if kind.startswith("loft"): text = f"look  {view:9} {sid} is a loft already: {rest[:100]}"
    elif b is not None and b["kind"] == "loft" and not others: text = f"loft  {sid}{extra}"
    elif b is not None and b["kind"] == "box" and b.get("slender") and not others: text = f"tube  {sid}{extra}"
    elif same: text = f"outline {scale} {view} {sid}={'+'.join(([sid] if b is not None else []) + others)}@prism=1,fit={int(scale) // 50}{extra}"
    else: text = f"look  {view:9} {sid} ({kind}, body {b['kind'] if b else '-'}): {rest[:100]}"
    out.setdefault(scale, []).append(text)
for scale in sorted(out, key=int):
    print(f"1:{scale}")
    for text in sorted(set(out[scale])): print("  " + text[:400])
