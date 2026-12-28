"""🗂️ One scratch copy with all layers: live, 5a8-1, round-record-5a8, b7-2 and (mode day) landings-day. Builds the import closure of the tests of all parts and the folders tests read by path, lays every file of every layer on top, removes the deleted ones and proves by digest that each is in the copy. Usage: python3 -I copy-landings-day.py <folder> day|below [--list]"""
import hashlib, json, os, re, shutil, sys

LIVE = "/Users/ueli/Documents/semio"
HOME = os.path.expanduser("~/.local/share/semio")
M = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
BUILD = M + "📚️library/🏗️build/"
LONG = {BUILD + "🚉️land/🧪️tests/🟦️.ts"}
LAYERS = ["check-b7-2-rebased-stage", "landings-day-stage"]
READ = [M + "📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget", BUILD + "📥️inputs", BUILD + "🏡️resident/🔭️watch", BUILD + "🏡️resident/📜️journal", BUILD + "🚉️land/🎭️stage-run", BUILD + "🚉️land/🪟️overlay", BUILD + "🫥️omitted", M + "🚀️launcher", "🧰️framework/🔨️modules/🏃️process/🧪️testing", "🧰️framework/🔨️modules/📁️filesystem"]


def meta(name):
    with open(HOME + "/" + name + "/stage.json", encoding="utf-8") as handle:
        return json.load(handle)


def tests():
    """The test files of all parts: every one a part writes, and the named ones that judge the parts."""
    found = {p for p in meta("landings-day-stage")["bases"] if "/🧪️tests/" in p and p.endswith(".ts")}
    land = BUILD + "🚉️land/"
    for name in ["⏹️early-stop", "🧵️live-dangling", "🗂️workspace-check", "🧰️tool-check", "🧯️brake", "🧬️native", "🤝️beside", "⏳️beside-gates", "🌊️drift", "🛑️fleet-circuit", "🧩️per-file", "⏩️fail-fast", "🛤️side-by-side", "⏳️gate-queue", "🚫️unanswered-test-file", "🩺️program-fault", "🩺️live-gaps", "🪞️sealed-read", "🩺️live-gaps/🪞️sealed"]:
        found.add(land + "🧪️tests/" + name + "/🟦️.ts")
    found.add(land + "🔬️gates/🧪️tests/🟦️.ts")
    found.add(M + "🤝️shared-worktree/🧩️change-group/🧰️tool-check/🧪️tests/🪞️sealed/🟦️.ts")
    found.add(M + "🤝️shared-worktree/🧩️change-group/🧰️tool-check/🧪️tests/🟦️.test.ts")
    found.add(BUILD + "🔬️test-file/🎯️affected/🧪️tests/🟦️.ts")
    for part in ("overlay-2-stage",):
        found |= {p for p in meta(part)["bases"] if "/🧪️tests/" in p and (p.endswith(".ts") and not p.endswith("👶️child.ts"))}
    found.add(land + "📖️live-read/🧪️tests/⚖️law/🟦️.ts")
    found.add(land + "🧪️tests/🧮️test-parts/🟦️.ts")
    found.add(land + "🎭️stage-run/🧪️tests/🟦️.ts")
    return sorted(found - LONG)


def main(out, mode):
    layers = [name for name in (LAYERS if mode == "day" else LAYERS[:-1]) if os.path.isfile(HOME + "/" + name + "/stage.json")]
    wanted = {}
    for name in layers:
        data = meta(name)
        for path in data.get("deletes", []):
            wanted[path] = None
        for folder, _, names in os.walk(HOME + "/" + name + "/tree"):
            for file in names:
                full = os.path.join(folder, file)
                wanted[os.path.relpath(full, HOME + "/" + name + "/tree")] = full

    def source(path):
        if path in wanted:
            return wanted[path]
        return LIVE + "/" + path if os.path.isfile(LIVE + "/" + path) else None

    def put(path):
        target = os.path.join(out, path)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        shutil.copyfile(source(path), target)

    spec = re.compile(r"""(?:from\s*|import\s*\(?\s*|require\s*\(\s*|new URL\(\s*|join\(import\.meta\.dir\s*,\s*|export\s+\*\s+from\s*)["'](\.{1,2}/[^"'?#]*|\.{1,2})["']""")
    queue = [p for p in tests()] + [LONG.copy().pop(), BUILD + "🚉️land/⌨️command/🟦️.ts", BUILD + "🚉️land/🎭️stage-run/⌨️command/🟦️.ts"]
    folders = READ + [os.path.dirname(p) for p in queue if "/🧪️tests/" in p]
    for folder in folders:
        for root in [LIVE] + [HOME + "/" + name + "/tree" for name in layers]:
            for here, dirs, names in os.walk(root + "/" + folder):
                dirs[:] = [d for d in dirs if d not in ("node_modules", "target")]
                queue += [os.path.relpath(os.path.join(here, n), root) for n in names]
    seen = set()
    while queue:
        path = queue.pop()
        if path in seen or source(path) is None:
            continue
        seen.add(path)
        put(path)
        if path.endswith((".ts", ".mjs", ".mts", ".tsx", ".js")):
            with open(source(path), encoding="utf-8") as handle:
                text = handle.read()
            for match in spec.finditer(text):
                target = os.path.normpath(os.path.join(os.path.dirname(path), match.group(1)))
                found = next((c for c in (target, target + ".ts", target + ".mjs", target + ".json", target + "/index.ts", re.sub(r"\.js$", ".ts", target)) if source(c)), None)
                if found:
                    queue.append(found)
    for path in list(seen):
        for extra in ("🔣️.json", "📖️texts/🔣️.json", "🧬️schema/🔣️.json", "🐍️.py", "🧬️.json"):
            candidate = os.path.join(os.path.dirname(path), extra)
            if candidate not in seen and source(candidate):
                put(candidate)
    for name in ("package.json", "tsconfig.json", "MODULE.bazel", "Cargo.toml", "📋️build-owners.json"):
        if source(name):
            put(name)
    for path, full in wanted.items():
        if full is None:
            if os.path.isfile(os.path.join(out, path)):
                os.unlink(os.path.join(out, path))
        else:
            put(path)
    for name in ("node_modules", ".cache"):
        if not os.path.lexists(os.path.join(out, name)):
            os.symlink(os.path.join(LIVE, name), os.path.join(out, name))
    with open(os.path.join(out, "bunfig.toml"), "w") as handle:
        handle.write("[test]\n")

    def digest(path):
        with open(path, "rb") as handle:
            return hashlib.sha256(handle.read()).hexdigest()

    wrong = [p for p, full in wanted.items() if (os.path.isfile(os.path.join(out, p)) if full is None else not os.path.isfile(os.path.join(out, p)) or digest(os.path.join(out, p)) != digest(full))]
    per = {name: sum(1 for p, full in wanted.items() if full and full.startswith(HOME + "/" + name + "/tree/")) for name in layers}
    print(mode, len(seen), "closure files;", sum(1 for f in wanted.values() if f), "layer files", per, "deletes", sum(1 for f in wanted.values() if f is None), "; wrong or missing:", len(wrong))
    for path in wrong[:10]:
        print("  ", path)
    sys.exit(1 if wrong else 0)


if "--list" in sys.argv:
    print("\n".join(tests()))
else:
    main(os.path.expanduser(sys.argv[1]), sys.argv[2])
