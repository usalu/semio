"""🧭️ Oracle of the workspace root: walks the ancestry of every corpus start directory with `pathlib` and `json` of the Python standard library and answers the nearest directory that holds both markers and a package.json that declares workspaces.

@see https://docs.python.org/3/library/pathlib.html#pathlib.Path.parents
@see ../../../../../🔨️modules/🏃️process/🧭️routing/🏠️workspace/🧪️tests/🧫️fixtures/🔣️.json
"""

import json
import os
import pathlib

from semio_repo_test import Adapter, Outcome

CORPUS = "🧰️framework/🔨️modules/🏃️process/🧭️routing/🏠️workspace/🧪️tests/🧫️fixtures/🔣️.json"
MARKERS = ("📋️project.json", "package.json")
MAXIMUM_DEPTH = 32


def plain(path):
    """📄️ Whether a path is a regular file and no link."""
    return path.is_file() and not path.is_symlink()


def nearest(start):
    """🔎️ The nearest ancestor within the depth limit with paired markers and declared workspaces, `None` when none or when a package.json cannot be read."""
    directory = pathlib.Path(os.path.abspath(start))
    for candidate in [directory, *directory.parents][:MAXIMUM_DEPTH]:
        if all(plain(candidate / name) for name in MARKERS):
            try:
                declared = json.loads((candidate / MARKERS[1]).read_text(encoding="utf8")).get("workspaces")
            except ValueError:
                return None
            if isinstance(declared, (list, dict)):
                return candidate
    return None


def corpus_roots(ctx):
    """🧭️ The root of every corpus row, relative to the directory its files were written to."""
    with open(os.path.join(ctx.repo_root, CORPUS), encoding="utf8") as handle:
        rows = json.load(handle)["cases"]
    roots = []
    for index, row in enumerate(rows):
        base = pathlib.Path(ctx.work_dir, "oracle", str(index))
        if row["expected"] is None:
            base = base.joinpath(*["a"] * MAXIMUM_DEPTH)
        for name, content in row["files"].items():
            path = base.joinpath(*name.split("/"))
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf8")
        start = base.joinpath(*row["start"].split("/"))
        start.mkdir(parents=True, exist_ok=True)
        found = nearest(start)
        roots.append({"id": row["id"], "root": None if found is None else pathlib.PurePosixPath(os.path.relpath(found.resolve(), base.resolve())).as_posix()})
    return Outcome({"roots": roots})


def adapter():
    """🔮️ Oracle role only: the Go launcher is the subject of every scenario of this case."""
    return Adapter("python").oracle("corpus-resolves-the-nearest-root", corpus_roots)
