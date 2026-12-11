"""🚪️ Independent judge of the managed bun entry: reads the shared fixture and the layout a test built, and prints the version the entry has to start (or the refusal) without running the shell script."""
import json, os, re, sys

def pin_of(root):
    with open(os.path.join(root, "package.json"), encoding="utf-8") as handle:
        return re.search(r'"packageManager"\s*:\s*"bun@([^"]+)"', handle.read()).group(1)

def find_root(start):
    here = os.path.abspath(start)
    for _ in range(32):
        marked = any(name.endswith("project.json") for name in os.listdir(here))
        if marked and os.path.exists(os.path.join(here, "package.json")) and '"workspaces"' in open(os.path.join(here, "package.json"), encoding="utf-8").read():
            return here
        parent = os.path.dirname(here)
        if parent == here:
            break
        here = parent
    return None

def decide(start, launcher):
    root = find_root(start)
    if root is None:
        return {"outcome": "path"}
    pin = pin_of(root)
    store = os.path.join(root, ".cache", "b", "t", "m", "bun")
    for name in sorted(os.listdir(store)) if os.path.isdir(store) else []:
        with open(os.path.join(store, name, "version"), encoding="utf-8") as handle:
            if handle.read().strip() == pin:
                return {"outcome": "pinned", "version": pin}
    return {"outcome": "launcher" if launcher else "refused", "version": pin}

if __name__ == "__main__":
    print(json.dumps(decide(sys.argv[1], sys.argv[2] == "1")))
