"""Oracle of the module-missing parser: a regular expression over the loader message, resolution is posixpath."""
import json, os, posixpath, re, sys

here = os.path.dirname(os.path.abspath(__file__))
pattern = re.compile(r"Cannot find module ['\"]([^'\"]+)['\"] from ['\"]([^'\"]+)['\"]")
rows = json.load(open(os.path.join(here, "🔣️.json"), encoding="utf8"))["causes"]
for row in rows:
    found = pattern.search(row["text"])
    parsed = None
    if found and found[2].startswith("/") and (found[1].startswith(".") or found[1].startswith("/")):
        parsed = {"specifier": found[1], "importer": found[2], "target": posixpath.normpath(posixpath.join(posixpath.dirname(found[2]), found[1]))}
    if parsed != row["parsed"]:
        sys.exit("mismatch: %r != %r" % (parsed, row["parsed"]))
print("ok", len(rows))
