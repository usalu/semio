"""📏 Sums the repository sources of every compiled crate from the dep-info files of a Cargo lane and lists those near the provenance bound. Usage: crate-source-bounds.py <build log> [percent]"""
import collections, glob, json, os, re, sys

root = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 7))
limit = 262144
share = float(sys.argv[2]) if len(sys.argv) > 2 else 85
units = {}
for line in open(sys.argv[1], encoding="utf8", errors="ignore"):
    if '"compiler-artifact"' not in line:
        continue
    try:
        row = json.loads(line)
    except ValueError:
        continue
    for name in row["filenames"]:
        units[name] = (row["target"]["name"], row["manifest_path"])
sums = {}
for name, (crate, manifest) in units.items():
    stem = os.path.splitext(name)[0]
    base = os.path.basename(stem)
    found = [stem + ".d", os.path.join(os.path.dirname(stem), base[3:] + ".d") if base.startswith("lib") else ""]
    for dep in filter(os.path.isfile, found):
        text = open(dep, encoding="utf8", errors="ignore").read()
        first = re.sub(r"\\ ", "\0", text.split("\n\n")[0].split(": ", 1)[-1])
        files = {part.replace("\0", " ") for part in first.split()}
        files = {part if os.path.isabs(part) else f"{root}/{part}" for part in files}
        files = {os.path.realpath(part) for part in files if part.startswith(root) and "/.cache/" not in part and os.path.isfile(part)}
        if files:
            sums[crate] = (sum(map(os.path.getsize, files)), len(files), files)
        break
print(len(units), "artifacts", len(sums), "crates measured")
for crate, (size, count, files) in sorted(sums.items(), key=lambda item: -item[1][0]):
    if size * 100 >= limit * share:
        print(size, count, crate, "OVER" if size > limit else "")
