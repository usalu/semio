"""📦️ The tree after each batch of `🧭️apply-batches.md`, batch 6 first: one JSON file per step with the changed files, the deletes, the moves and how many finds missed.
Usage: python3 -I -B batch-states.py <output folder> [batch id ...]. Writes only into the output folder."""
import contextlib, io, json, os, re, runpy, sys
HERE = os.path.dirname(os.path.abspath(__file__))
rows = [line.split("|") for line in open(os.path.join(HERE, "🧭️apply-batches.md"), encoding="utf-8").read().split("\n") if re.match(r"\| \d+[ab]? \|", line)]
batches = [(row[1].strip(), [name.strip() for name in row[3].split(",")]) for row in rows]
batches.sort(key=lambda batch: (batch[0] != "00", batch[0] != "6", int(batch[0].rstrip("ab")), batch[0]))
out = sys.argv[1]
wanted = sys.argv[2:] or ["present"] + [name for name, _ in batches]
os.makedirs(out, exist_ok=True)
for step in wanted:
    names = set()
    for name, lists in batches if step != "present" else []:
        names |= set(lists)
        if name == step:
            break
    path = os.path.join(HERE, "check-all-plans.py")
    code = open(path, encoding="utf-8").read()
    end = '"moved": moved}))'
    assert code.count(end) == 1
    code = code.replace(end, '"moved": moved, "missed": [f"{entry[0]} {entry[2]} {entry[1]}" for entry in report["failed"]] + [f"{entry[0]}: {entry[1][:200]}" for entry in report["scripts"]]}))')
    sys.argv = [path, "--state"]
    space = {"__name__": "loaded", "__file__": path}
    exec(compile(code, path, "exec"), space)
    known = [row[0] for row in space["SOURCES"]]
    unknown = sorted(names - set(known))
    space["SOURCES"] = [row for row in space["SOURCES"] if row[0] in names]
    said = io.StringIO()
    with contextlib.redirect_stdout(said):
        space["main"]()
    text = said.getvalue()
    state = json.loads(text[text.index('{"files"'):])
    state["unknown"] = unknown
    json.dump(state, open(os.path.join(out, step + ".json"), "w", encoding="utf-8"), ensure_ascii=False)
    print(step, len(state["files"]), "changed files", len(state["missed"]), "missed", "unknown lists: " + ", ".join(unknown) if unknown else "", flush=True)
