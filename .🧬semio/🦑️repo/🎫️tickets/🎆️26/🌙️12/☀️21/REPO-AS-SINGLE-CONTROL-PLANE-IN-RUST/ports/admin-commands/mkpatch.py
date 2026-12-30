"""Builds a wiring patch from exact replacements over the live files: python3 mkpatch.py <spec.json> <out.patch>"""
import difflib, json, re, sys


def missing(manifest, old, new):
    """📦️ `new` without the dependency rows the manifest already declares under [dependencies], so an earlier turn's row is never doubled."""
    declared = re.search(r"^\[dependencies\]\n(.*?)(?=^\[|\Z)", manifest, re.M | re.S)
    keys = set(re.findall(r"^([\w-]+)\s*[=.]", declared.group(1), re.M)) if declared else set()
    added = new.replace(old, "", 1).splitlines(True)
    doubled = [line for line in added if (row := re.match(r"([\w-]+)\s*=", line)) and row.group(1) in keys]
    for line in doubled:
        new = new.replace(line, "", 1)
    return new

out = []
for row in json.load(open(sys.argv[1])):
    before = open(row["file"]).read()
    after = before
    for old, new in row["replace"]:
        if after.count(old) != 1:
            sys.exit(f'{row["file"]}: expected one match of {old!r}, found {after.count(old)}')
        after = after.replace(old, missing(before, old, new) if row["file"].endswith("Cargo.toml") and row["file"] != "Cargo.toml" else new)
    for line in difflib.unified_diff(before.splitlines(True), after.splitlines(True), "a/" + row["file"], "b/" + row["file"]):
        out.append(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n")
open(sys.argv[2], "w").write("".join(out))
