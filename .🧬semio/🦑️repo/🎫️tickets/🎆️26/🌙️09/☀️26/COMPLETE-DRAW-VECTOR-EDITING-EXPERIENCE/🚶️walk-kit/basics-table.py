"""🧾️ Writes `../🚶️basics-results.md` from the walk's state files: every row as works, does nothing, wrong, missing or silent, in EN and DE.

Run: python3 -I basics-table.py <folder that holds en/ and de/ walk folders> <release name> [table name]
"""
import collections, glob, json, os, sys

folder, release = sys.argv[1], sys.argv[2]
table = sys.argv[3] if len(sys.argv) > 3 else "🚶️basics-results.md"
state = {}
for path in glob.glob(os.path.join(glob.escape(folder), "*", "state-*.json")):
    with open(path, encoding="utf-8") as handle:
        for locale, rows in json.load(handle).items():
            state.setdefault(locale, {}).update(rows)


def verdict(result):
    if result is None:
        return "not walked", ""
    if result["passed"]:
        return "works", "; ".join(fact for fact in result.get("facts", []) if fact != "works")[:120]
    text = result.get("failure", "")
    head, _, rest = text.partition(": ")
    return (head, rest) if head in ("does nothing", "wrong", "missing", "silent", "setup failed", "not judged") else ("harness", text)


names = sorted({name for rows in state.values() for name in rows})
out = [f"# 🚶️ basics on {release}: results", "", "One real input per row, judged in the exported document. Every row starts from a fresh drawing."]
for locale in ("en", "de"):
    counts = collections.Counter(verdict(row)[0] for row in state.get(locale, {}).values())
    out.append(f"\n{locale.upper()}: {sum(counts.values())} walked, " + ", ".join(f"{count} {name}" for name, count in counts.most_common()) + ".")
out += ["", "| row | EN | DE | detail |", "|---|---|---|---|"]
for name in names:
    en, de = verdict(state.get("en", {}).get(name)), verdict(state.get("de", {}).get(name))
    detail = en[1] if en[1] or en[0] == de[0] else de[1]
    out.append(f"| {name.removeprefix('basics-')} | {en[0]} | {de[0]} | {detail.replace('|', '/')[:220]} |")
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", table), "w", encoding="utf-8") as handle:
    handle.write("\n".join(out) + "\n")
print("\n".join(out[3:6]))
