"""🛠️ Applies the hand edit of a person (`assets/<id>.py`, a function `apply(doc)` that finds what it changes by id and changes nothing twice): `python3 apply.py <id> <out json>` writes the edited copy of the catalog file, `python3 apply.py <id> --land` writes the catalog file itself (under a repo claim taken by the caller; the file is written only when it is still the one that was read)."""
import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import edit

CATALOG = os.path.join(HERE.split("/.🧬semio/")[0], "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans")
ident, target = sys.argv[1], sys.argv[2]
spec = importlib.util.spec_from_file_location("asset", os.path.join(HERE, "assets", ident.replace("-", "_") + ".py"))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
doc = edit.Doc(os.path.join(CATALOG, ident, "🔣️.json"))
module.apply(doc)
if target == "--land":
    doc.save()
else:
    doc.write(target)
    for line in doc.log:
        print(line)
