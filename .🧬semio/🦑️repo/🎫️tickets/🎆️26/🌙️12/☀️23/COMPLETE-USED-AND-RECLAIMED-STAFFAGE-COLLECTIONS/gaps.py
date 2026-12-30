"""🧮️ Works out from the catalogue and the workflow transcripts which steps are open and prints the `args` for pipeline.js: `python3 gaps.py [--full]`. A step counts as done only when its agent returned a result; findings whose fix never returned are listed with their text."""
import glob, json, os, re, sys
from collections import defaultdict
import status

STYLES = list(status.STYLES)
ROOT = "/Users/ueli/.claude/projects/-Users-ueli-Documents-semio/"
steps = defaultdict(list)
for folder in glob.glob(ROOT + "*/subagents/workflows/wf_*"):
    results = {}
    for line in open(folder + "/journal.jsonl"):
        entry = json.loads(line)
        if entry.get("type") == "result" and entry.get("result"): results[entry.get("agentId")] = entry["result"]
    for file in glob.glob(folder + "/agent-*.jsonl"):
        head = json.loads(open(file).readline())
        content = head["message"]["content"]
        text = content if isinstance(content, str) else " ".join(part.get("text", "") for part in content)
        agent = os.path.basename(file)[6:-6]
        slug = re.search(r"asset(?::)? `([a-z0-9-]+)`|Asset `([a-z0-9-]+)`", text)
        if not slug: continue
        slug = slug[1] or slug[2]
        style = re.search(r"style `([a-z]+)`", text)
        kind = "review" if text.lstrip().find("Review the published realistic") >= 0 else "style-review" if "Review the five style" in text else "fix" if "a reviewer found defects" in text else "model"
        steps[slug, kind, style[1] if style else "realistic"].append((os.path.getmtime(file), results.get(agent), text))
out = []
for row in json.loads((status.HERE / "assign.json").read_text()):
    slug, file = row["slug"], status.CATALOG / row["folder"] / row["slug"] / "🔣️.json"
    if not file.exists():
        out.append({"slug": slug}); continue
    missing = []
    for style in STYLES:
        rendition = file.parent / "🎭️styles" / style / "🔣️.json"
        registered = style in status.entries[slug]["styles"]
        if not (rendition.exists() and registered and len(status.cells(json.loads(rendition.read_text())["rendition"])) == 4): missing.append(style)
    if not any(key[0] == slug for key in steps) and not missing: continue
    done = lambda kind, style="realistic": [entry for entry in steps[slug, kind, style] if entry[1]]
    item = {"slug": slug, "published": True}
    if done("review"): item["reviewed"] = True
    fixes = {}
    for kind, styles in (("review", ["realistic"]), ("style-review", STYLES)):
        for _, result, _ in done(kind):
            for style in styles:
                found = [d["text"] for d in result.get("defects", []) if d["style"] == style]
                if found and not any(r.get("published") for _, r, _ in done("fix", style)): fixes[style] = found
    if missing: item["styles"] = missing
    if fixes: item["fixes"] = fixes
    if done("style-review") : item["judged"] = True
    if missing or fixes or not item.get("reviewed") or not item.get("judged"): out.append(item)
if "--full" in sys.argv: print(json.dumps(out, ensure_ascii=False))
else:
    for item in out: print(item["slug"], "NEW" if not item.get("published") else "", "" if item.get("reviewed") else "unreviewed", "missing:" + ",".join(item.get("styles", [])), "fixes:" + ",".join(item.get("fixes", {})), "judged" if item.get("judged") else "unjudged")
    print(len(out), "assets open")
