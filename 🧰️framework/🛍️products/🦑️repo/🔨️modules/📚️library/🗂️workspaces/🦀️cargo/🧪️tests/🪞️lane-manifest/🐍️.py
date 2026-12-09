#!/usr/bin/env python3
"""🐍️ Independent oracle of the repository-relative manifest path of a snapshot lane command; it shares no code with `🟦️.ts`.
usage: 🐍️.py <vectors.json>     print the expected paths of every row."""
import json, os, sys

SUFFIX = ".receipt.json"


def lane_root(environment):
    receipt = environment.get("SEMIO_SOURCE_SNAPSHOT_RECEIPT")
    if "SEMIO_SOURCE_SNAPSHOT" not in environment or receipt is None:
        return None
    name = os.path.basename(receipt)
    if not name.endswith(SUFFIX) or name == SUFFIX:
        return None
    return os.path.join(os.path.dirname(receipt), name[: -len(SUFFIX)])


def relative(root, manifest, environment):
    outside = os.path.relpath(manifest, root)
    lane = lane_root(environment)
    overlay = environment.get("SEMIO_LAND_OVERLAY_ROOT")
    inside = overlay is not None and not os.path.relpath(manifest, overlay).startswith("..")
    base = root
    if outside.startswith(".."):
        base = overlay if inside else lane if lane is not None else root
    return os.path.relpath(manifest, base).replace(os.sep, "/")


if __name__ == "__main__":
    rows = json.load(open(sys.argv[1], encoding="utf8"))["rows"]
    print(json.dumps([relative(row["root"], row["manifest"], row["environment"]) for row in rows], ensure_ascii=False))
