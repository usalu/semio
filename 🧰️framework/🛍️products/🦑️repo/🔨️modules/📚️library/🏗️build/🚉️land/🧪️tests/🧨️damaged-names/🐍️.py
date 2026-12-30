"""🐍️ Independent oracle of the damaged-name rule of a stage: reads the cases next to it and exits non-zero naming every case whose refused path or changes differ."""
import json, os, sys


def judge(case):
    """🧱️ Walks every listed or staged path in order: a deletion is a change whatever its name, an unchanged copy drops out, any other path with U+FFFD is refused."""
    changes = []
    for path in sorted(set(case["bases"]) | set(case["tree"]) | set(case["deletes"]), key=lambda value: value.encode("utf-16-be")):
        base, content = case["bases"].get(path), case["tree"].get(path)
        if path in case["deletes"]:
            changes.append(["delete", path])
        elif content is not None and base == content:
            continue
        elif "\ufffd" in path:
            return path, []
        elif content is not None:
            changes.append(["write", path])
    return None, changes


cases = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))["cases"]
bad = [case["name"] for case in cases if judge(case) != (case["refused"], case["changes"] if case["refused"] is None else [])]
print("\n".join(bad))
sys.exit(1 if bad else 0)
