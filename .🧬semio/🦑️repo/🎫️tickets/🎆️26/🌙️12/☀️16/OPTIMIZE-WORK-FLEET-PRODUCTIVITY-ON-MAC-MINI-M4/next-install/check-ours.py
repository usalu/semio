"""🔍️ Read-only check of a landing manifest against a tree: prints every drift, source mismatch and open import, exit 0 when the manifest may land, 2 when not. It has no write path at all; landing is land-ours.py.
@see ./land_checks.py"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import land_checks
man = json.load(open(sys.argv[1])); root = os.path.realpath(sys.argv[2] if len(sys.argv) > 2 else '/Users/ueli/Documents/semio')
found = land_checks.problems(man, root)
for kind, path, detail in found[:40]: print(kind.upper(), path, detail)
print('may land' if not found else 'must not land: ' + str(len(found)), '|', len(man), 'rows'); sys.exit(2 if found else 0)
