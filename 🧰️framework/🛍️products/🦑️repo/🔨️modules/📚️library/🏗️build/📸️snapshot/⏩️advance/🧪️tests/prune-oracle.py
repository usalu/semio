"""🧪 Independent oracle for the pruning of directories that the removal of snapshot files leaves empty: the expected directories are exactly the ancestors of the files that remain."""
import json,sys
from pathlib import Path
import importlib.util,pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)
cases=[
 {"name":"the-last-file-of-a-nest-takes-its-empty-parents","files":["a/b/c/x.ts","a/y.ts"],"remove":["a/b/c/x.ts"]},
 {"name":"a-sibling-keeps-the-shared-parent","files":["a/b/x.ts","a/b/z.ts","k/m.ts"],"remove":["a/b/x.ts"]},
 {"name":"every-file-removed-leaves-only-the-root","files":["a/b/x.ts","c/d/e/f.ts"],"remove":["a/b/x.ts","c/d/e/f.ts"]},
 {"name":"a-top-level-file-has-no-parent-to-prune","files":["x.ts","a/y.ts"],"remove":["x.ts"]},
 {"name":"an-absent-file-changes-nothing","files":["a/b/x.ts"],"remove":["a/b/nothing.ts"]}
]
def ancestors(path):
 parts=path.split("/")[:-1];return ["/".join(parts[:n]) for n in range(1,len(parts)+1)]
for case in cases:
 left=[p for p in case["files"] if p not in case["remove"]]
 case["directories"]=sorted({d for p in left for d in ancestors(p)})
out=json.dumps({"cases":cases},indent=1,ensure_ascii=False)+"\n"
try:
    fixtures.expect_fixture(Path(__file__).with_name("prune.vectors.json"), out)
except fixtures.FixtureMismatch as mismatch:
    sys.exit(str(mismatch))
