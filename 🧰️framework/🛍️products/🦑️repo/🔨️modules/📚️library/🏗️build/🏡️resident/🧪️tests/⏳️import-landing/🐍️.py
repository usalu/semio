"""Oracle of the restart-cause parser: the pattern comes from the format-stamps schema, resolution is posixpath."""
import json, os, posixpath, re, sys

here = os.path.dirname(os.path.abspath(__file__))
schema = os.path.join(here, "../../../🧷️format-stamps/🧬️schema/🔣️.json")
pattern = re.compile(json.load(open(schema, encoding="utf8"))["$defs"]["Protocol"]["const"]["loadFailure"]["importMissing"]["pattern"])
rows = json.load(open(os.path.join(here, "🔣️.json"), encoding="utf8"))["causes"]
for row in rows:
    found = pattern.search(row["text"].strip())
    parsed = None
    if found and found[1].startswith(".") and found[2].startswith("/"):
        parsed = {"specifier": found[1], "importer": found[2], "target": posixpath.normpath(posixpath.join(posixpath.dirname(found[2]), found[1]))}
    if parsed != row["parsed"]:
        sys.exit("mismatch: %r != %r" % (parsed, row["parsed"]))
print("ok", len(rows))
