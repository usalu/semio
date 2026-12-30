"""🧱 Adds the end-plate joint `joint-ep` and the load cases `w-wind` and `g-permanent` to EN 1993 fixtures that refer to them without holding them. The row values come from the oracle document `angle-tower-leg-unequal`, the field order from the `insert-joint-row` scenario; the row is appended last, so every index in a diff stays valid. A row that another document of the same scenario holds was removed on purpose and stays missing. Dry run without `--apply`; a second run changes nothing. Usage: en1993-add-missing-rows.py <any-root> [--apply]"""
import collections, json, os, re, sys

ROOT, APPLY = sys.argv[1] + "/🧪️tests/🧫️fixtures", "--apply" in sys.argv
WANTED = [("loadCases", "g-permanent"), ("loadCases", "w-wind"), ("joints", "joint-ep")]
KEYS = {"loadCases": {"loadCaseId", "maxCaseId", "minCaseId"}, "joints": {"jointId"}}


def block(text, collection):
    found = re.search(r'\n  "%s": \[(?:\]|\n.*?\n  \])' % collection, text, re.S)
    assert found, collection
    return found


def row_text(values, order, collection, row_id):
    row = next(r for r in values[collection] if r["id"] == row_id)
    shape = next(r for r in order[collection] if r["id"] == row_id)
    assert set(row) == set(shape), row_id
    lines = json.dumps({k: row[k] for k in shape}, indent=2, ensure_ascii=False).split("\n")
    return "".join("\n    " + line for line in lines)


def refers(value, keys, row_id):
    if isinstance(value, dict):
        return any(k in keys and v == row_id or refers(v, keys, row_id) for k, v in value.items())
    return isinstance(value, list) and any(refers(v, keys, row_id) for v in value)


def main():
    donor = json.load(open(ROOT + "/📄️oracle-documents/angle-tower-leg-unequal/🔣️.json", encoding="utf-8"))
    order = json.load(open(ROOT + "/🧬️mutations/➕️insert-joint-row/✅apply/🔣️.after.json", encoding="utf-8"))
    order["loadCases"] = donor["loadCases"]
    changed, kinds, kept = {}, collections.Counter(), []
    for folder, _, files in os.walk(ROOT):
        texts = {}
        for f in files:
            if f.endswith(".json"):
                text = open(os.path.join(folder, f), encoding="utf-8").read()
                tree = json.loads(text)
                if isinstance(tree, dict) and isinstance(tree.get("members"), list) and "loadCases" in tree:
                    texts[f] = (text, tree)
        for collection, row_id in WANTED:
            holds = {f: any(r["id"] == row_id for r in tree[collection]) for f, (_, tree) in texts.items()}
            missing = [f for f, (_, tree) in texts.items() if not holds[f] and refers(tree, KEYS[collection], row_id)]
            if any(holds.values()):
                kept += [(row_id, os.path.relpath(os.path.join(folder, f), ROOT)) for f in missing]
                continue
            for f, (text, tree) in list(texts.items()) if missing else ():
                at, row = block(text, collection), row_text(donor, order, collection, row_id)
                body = at[0][:-1] + row + "\n  ]" if at[0].endswith("[]") else at[0][:-4] + "," + row + "\n  ]"
                new = text[:at.start()] + body + text[at.end():]
                tree[collection].append(json.loads(row))
                assert json.loads(new) == tree, (folder, f)
                texts[f] = (new, tree)
                changed[os.path.join(folder, f)] = new
                kinds[row_id] += 1
    print(dict(kinds), "files", len(changed), "kept missing", kept)
    if APPLY:
        for path, new in changed.items():
            with open(path + ".new", "w", encoding="utf-8") as out:
                out.write(new)
            os.replace(path + ".new", path)
        print("applied")


main()
