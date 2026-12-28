"""Builds one scratch view for `split-tests-run.sh`: the checkout's `🧰️framework` (cloned), the stages laid over it in order, their deletes applied last. Run: python3 split-tests-view.py <checkout> <out> <stage>..."""
import ctypes, json, os, shutil, sys

root, out, names = sys.argv[1], sys.argv[2], sys.argv[3:]
share = os.path.expanduser("~/.local/share/semio")


def clone(source, target):
    os.makedirs(os.path.dirname(target), exist_ok=True)
    if sys.platform == "darwin" and ctypes.CDLL(None, use_errno=True).clonefile(source.encode(), target.encode(), 0) == 0:
        return
    shutil.copytree(source, target, symlinks=True, dirs_exist_ok=True, ignore=shutil.ignore_patterns("node_modules", "target"))


clone(os.path.join(root, "🧰️framework"), os.path.join(out, "🧰️framework"))
for extra in ("✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json", "MODULE.bazel", "package.json", "Cargo.toml", "rust-toolchain.toml", "tsconfig.json", "bunfig.toml", "nx.json"):
    if os.path.isfile(os.path.join(root, extra)):
        os.makedirs(os.path.dirname(os.path.join(out, extra)), exist_ok=True)
        shutil.copyfile(os.path.join(root, extra), os.path.join(out, extra))
deleted = set()
for name in names:
    stage = os.path.join(share, name)
    tree = os.path.join(stage, "tree")
    deletes = json.load(open(os.path.join(stage, "stage.json"), encoding="utf8")).get("deletes") or []
    deleted |= set(deletes)
    for folder, _, files in os.walk(tree):
        for file in files:
            path = os.path.relpath(os.path.join(folder, file), tree)
            os.makedirs(os.path.dirname(os.path.join(out, path)), exist_ok=True)
            if os.path.lexists(os.path.join(out, path)):
                os.remove(os.path.join(out, path))
            shutil.copyfile(os.path.join(folder, file), os.path.join(out, path))
            deleted.discard(path)
library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
for base, table in (("🧰️framework/🔨️modules/🏃️process", "🧪️testing/🗂️suites/🔣️.json"), (library + "/⚡️caching", "🗂️suites/🔣️.json"), (library + "/🏗️build", "🗂️suites/🔣️.json")):
    for suite in json.load(open(os.path.join(out, base, table), encoding="utf8"))["suites"]:
        for file in suite.get("files", []) + ([suite["function"]["module"]] if "function" in suite else []):
            path = os.path.normpath(os.path.join(base, file))
            if not os.path.lexists(os.path.join(out, path)) and os.path.isfile(os.path.join(root, path)):
                os.makedirs(os.path.dirname(os.path.join(out, path)), exist_ok=True)
                shutil.copyfile(os.path.join(root, path), os.path.join(out, path))
for path in deleted:
    if os.path.lexists(os.path.join(out, path)):
        os.remove(os.path.join(out, path))
open(os.path.join(out, ".deleted.json"), "w", encoding="utf8").write(json.dumps(sorted(deleted), ensure_ascii=False))
for name in ("node_modules", ".cache"):
    if not os.path.lexists(os.path.join(out, name)):
        os.symlink(os.path.join(root, name), os.path.join(out, name))
