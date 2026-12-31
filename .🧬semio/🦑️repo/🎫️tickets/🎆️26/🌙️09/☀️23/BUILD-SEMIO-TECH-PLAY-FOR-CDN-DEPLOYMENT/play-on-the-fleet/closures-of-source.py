"""📐️ The own crates of every component of a laid source, by the reader of component-closures.py, for the workspaces and crates named in <folder>.json (whole-source.py). Usage: python3 -I closures-of-source.py <laid folder> <output.json>"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
folder, out = os.path.abspath(sys.argv[1]), sys.argv[2]
text = open(HERE + "/component-closures.py", encoding="utf8").read()
text = re.sub(r"(?m)^release=.*\n", "", text[: text.index("rows=[]\n")])
sys.argv = ["component-closures.py", folder]
reader = {}
exec(text, reader)
places = {}
for base, inner, names in os.walk(folder):
    if "Cargo.toml" in names:
        found = (reader["toml"](base) or {}).get("package", {}).get("name")
        if found:
            places.setdefault(found, base)
rows = []
for workspace, crates in json.load(open(folder + ".json", encoding="utf8"))["plan"]:
    if workspace == ".":
        continue
    for crate in crates:
        seen, lost = reader["closure"](places[crate])
        own = sorted({(reader["toml"](place).get("package") or {}).get("name") for place in seen} - {None})
        rows.append({"component": re.sub(r"^semio-(hub|s-plugin)-|-component$", "", crate), "crate": crate, "workspace": workspace, "crates": len(own), "lost": len(lost), "names": own})
json.dump(rows, open(out, "w", encoding="utf8"), ensure_ascii=False)
print(len(rows), "components,", sum(row["lost"] > 0 for row in rows), "with a lost dependency, names used twice:", sorted({row["component"] for row in rows if sum(other["component"] == row["component"] for other in rows) > 1}))
