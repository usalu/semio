"""Judges the description of every energy mutation command as the catalog's description law will (missing, length 24-480 and one line, German untranslated,
repeated, shared), from the input schemas the editor builds them from. usage: python3 -I description-census.py [model artifact folder]"""
import collections, glob, json, os, sys
root = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)).split("/.🧬semio/")[0], "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model")
leaves = glob.glob(glob.escape(root) + "/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/*/*/🧬️schema/🔣️.json")
rows, problems = {}, []
for path in sorted(leaves):
    name = "/".join(path.split("/")[-4:-2])
    schema = json.load(open(path, encoding="utf-8"))
    labels = schema.get("x-semio-energy-operation", {}).get("labels")
    if not labels:
        problems.append((name, "missing"))
        continue
    detail = next((p["x-semio-ui"]["description"] for p in schema.get("properties", {}).values() if "description" in p.get("x-semio-ui", {})), {})
    rows[name] = {language: f"{labels[language]}. {detail[language]}" if language in detail else f"{labels[language]}." for language in ("en", "de")}
shared = collections.Counter(row["en"].strip() for row in rows.values())
for name, row in rows.items():
    for language, text in row.items():
        if not 24 <= len(text.strip()) <= 480 or "\n" in text: problems.append((name, f"schema {language} {len(text.strip())}: {text}"))
    if row["en"].strip() == row["de"].strip(): problems.append((name, "untranslated"))
    if shared[row["en"].strip()] > 1: problems.append((name, "shared: " + row["en"]))
for name, problem in problems: print(name, problem[:150])
print(f"{len(leaves)} schemas, {len(rows)} with labels, {len(problems)} problem(s)")
