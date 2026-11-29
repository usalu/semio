"""📝️ Sets the decision notes of a recipe: note.py <id> <scale> <en> <de> writes the sentence pair under `notes.<scale>.silhouette` of `people/<id>.json` (`refit.ts` appends it to the `silhouette` decision of that scale, once)."""
import json, os, sys
name, scale, en, de = sys.argv[1:5]
path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "people", f"{name}.json")
r = json.load(open(path)); r.setdefault("notes", {})[scale] = {"silhouette": {"en": en, "de": de}}
open(path, "w").write(json.dumps(r, indent=None if "shapes" in r else 2, ensure_ascii=False) + "\n")
