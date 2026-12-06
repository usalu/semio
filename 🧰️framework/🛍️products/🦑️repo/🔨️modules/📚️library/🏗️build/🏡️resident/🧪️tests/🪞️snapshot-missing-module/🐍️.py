"""Oracle of the module-missing parser: a regular expression over the loader message, resolution is posixpath."""
import json, os, posixpath, re, sys

here = os.path.dirname(os.path.abspath(__file__))
pattern = re.compile(r"Cannot find module ['\"]([^'\"]+)['\"] (?:imported )?from (?:['\"]([^'\"]+)['\"]|([^'\"\n]+?)\s*$)", re.M)
rows = json.load(open(os.path.join(here, "🔣️.json"), encoding="utf8"))["causes"]
for row in rows:
    found = pattern.search(row["text"])
    parsed = None
    importer = (found[2] or found[3]) if found else None
    if found and importer and importer.startswith("/") and (found[1].startswith(".") or found[1].startswith("/")):
        parsed = {"specifier": found[1], "importer": importer, "target": posixpath.normpath(posixpath.join(posixpath.dirname(importer), found[1]))}
    if parsed != row["parsed"]:
        sys.exit("mismatch: %r != %r" % (parsed, row["parsed"]))
print("ok", len(rows))
