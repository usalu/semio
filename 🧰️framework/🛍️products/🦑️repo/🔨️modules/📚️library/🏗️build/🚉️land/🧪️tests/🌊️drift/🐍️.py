"""🌊️ Independent oracle of the scoped recheck after a live drift: reads the fixture next to it and exits non-zero naming every row whose stale gates differ."""
import json, os, sys


def stale(inputs, live, staged):
    """Re-derives the gates to run again: nothing moved, nothing stale; else the latency check, every gate with an input among the moved files (or a Rust gate), the dangling-import check beside the type check and the `tests` gate beside a test file."""
    moved = set(live) | set(staged)
    if not moved:
        return []
    out = {"bench"}
    for key, files in inputs.items():
        if "*" in files or moved & set(files):
            out.add(key)
            if key == "typecheck":
                out.add("dangling-imports")
            if key.startswith("test:"):
                out.add("tests")
    return sorted(out)


rows = json.load(open(os.path.join(os.path.dirname(__file__), "🔣️.json"), encoding="utf-8"))["scopes"]
bad = [row["name"] for row in rows if stale(row["inputs"], row["live"], row["staged"]) != row["stale"]]
print("\n".join(bad))
sys.exit(1 if bad else 0)
