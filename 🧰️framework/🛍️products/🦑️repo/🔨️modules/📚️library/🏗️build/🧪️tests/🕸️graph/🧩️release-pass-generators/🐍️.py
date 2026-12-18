"""🧩️ Independent model of the generator prerequisites of a release pass target: a crate root belongs to a pass when it equals the directory of the workspace manifest or lies below it; the repository root takes every root."""
import json
import pathlib
import posixpath
import sys

here = pathlib.Path(__file__).resolve().parent
corpus = json.loads(next(here.glob("*.json")).read_text(encoding="utf8"))


def depends(row):
    if not row["workspace"].endswith("Cargo.toml"):
        return None
    directory = posixpath.dirname(row["workspace"]) or "."
    below = [root for root in row["roots"] if directory == "." or root == directory or root.startswith(directory + "/")]
    return sorted(set(row.get("dependsOn", [])) | {"gen:" + root for root in below})


failures = [row["name"] for row in corpus["cases"] if depends(row) != row["expected"]]
print(f"release pass generators model: {len(corpus['cases']) - len(failures)} of {len(corpus['cases'])} agree")
sys.exit(1 if failures else 0)
