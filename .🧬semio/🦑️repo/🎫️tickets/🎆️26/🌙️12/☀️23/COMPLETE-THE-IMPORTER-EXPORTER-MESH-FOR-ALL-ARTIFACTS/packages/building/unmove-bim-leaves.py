"""↩️ Reverses the directory move of move-bim-leaves.py (all but the diagnostics rename); the leaves are thin files instead, so their library code stays out of the leaf folders."""
import os, re, sys

ROOT = sys.argv[1]
APPLY = "--apply" in sys.argv
PLUGIN = os.path.join(ROOT, "✏️s/🔌️plugins/🏙️bim")
ANY = os.path.join(PLUGIN, "🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
IO = os.path.join(ANY, "🚪️io")
OUT = "📤️export/🧵️serializers/🗿️artifacts"
IN = "📥️import/🧩️deserializers/🗿️artifacts"
MOVES = {
    "📤️export/🏗️ifc": f"{OUT}/🏗️ifc/🔖️4/✳️any",
    "📥️import/🏗️ifc": f"{IN}/🏗️ifc/🔖️4/✳️any",
    "📤️export/🌿️gbxml": f"{OUT}/📰️xml/🔖️1.0/✳️any",
    "📤️export/🎨️svg": f"{OUT}/🎨️svg/🔖️1.1/✳️any",
    "📤️export/📄️sheets": f"{OUT}/📖️pdf/🔖️1.7/✳️any",
    "📤️export/🧊️gltf": f"{OUT}/🧊️gltf/🔖️2.0/✳️any",
    "📤️export/📊️csv": f"{OUT}/📊️csv/🔖️rfc4180/✳️any",
    "📤️export/🧾️json": "📤️export/⚠️diagnostics",
}
MOVES.pop("📤️export/🧾️json")
MOVES = {os.path.join(IO, v): os.path.join(IO, k) for k, v in MOVES.items()}
EXTERNAL = ["📋️build-owners.json", "🔒️dependencies.json", "✏️s/🔌️plugins/🧪️tests/📁fixture-placement/🧫️fixtures/🔣️.json", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🏷️package-source-classification/🧫️fixtures/🔣️.json"]
TEXT = (".rs", ".toml", ".json", ".ts", ".py", ".feature", ".md", ".bazel", ".mjs")
SKIP = {"target", "node_modules", "🗑️generated", "__pycache__"}

def moved(path):
    for old, new in MOVES.items():
        if path == old or path.startswith(old + os.sep):
            return new + path[len(old):]
    return path

def files():
    for base, dirs, names in os.walk(PLUGIN):
        dirs[:] = [d for d in dirs if d not in SKIP]
        for name in names:
            if name.endswith(TEXT):
                yield os.path.join(base, name)
    for name in EXTERNAL:
        path = os.path.join(ROOT, name)
        if os.path.exists(path):
            yield path

SEGMENTS = [(os.path.relpath(old, ANY), os.path.relpath(new, ANY)) for old, new in MOVES.items()]
TOKEN = re.compile(r'"((?:\.\./|\./)*[^"\n]*?)"')

def rewrite(path, text):
    here = os.path.dirname(path)
    there = os.path.dirname(moved(path))
    def relative(match):
        value = match.group(1)
        if "/" not in value and value != ".." or value.startswith("/") or "\\" in value or "://" in value or " " in value or "*" in value:
            return match.group(0)
        target = os.path.normpath(os.path.join(here, value))
        if not os.path.exists(target):
            return match.group(0)
        new_target = moved(target)
        if new_target == target and there == here:
            return match.group(0)
        out = os.path.relpath(new_target, there)
        if os.path.normpath(os.path.join(there, value)) == new_target:
            return match.group(0)
        if value.startswith("./"):
            out = "./" + out
        if value.endswith("/"):
            out += "/"
        return f'"{out}"'
    out = TOKEN.sub(relative, text)
    for old, new in SEGMENTS:
        out = re.sub(re.escape("✳️any/" + old) + r"(?=[/\"'`\s)\]]|$)", "✳️any/" + new, out) if "🏙️bim" in out or path.startswith(PLUGIN) else out
    return out

changes = {}
for path in files():
    try:
        text = open(path, encoding="utf-8").read()
    except (UnicodeDecodeError, OSError):
        continue
    out = rewrite(path, text) if path.startswith(PLUGIN) else text
    if not path.startswith(PLUGIN):
        for old, new in MOVES.items():
            a, b = os.path.relpath(old, ROOT), os.path.relpath(new, ROOT)
            out = re.sub(re.escape(a) + r"(?=[/\"'`\s)\]]|$)", b, out)
    if out != text:
        changes[path] = out

print(len(changes), "files to rewrite")
for path in sorted(changes):
    print("  ", os.path.relpath(path, ROOT))
if APPLY:
    for path, out in changes.items():
        open(path, "w", encoding="utf-8").write(out)
    for old, new in MOVES.items():
        os.makedirs(os.path.dirname(new), exist_ok=True)
        os.rename(old, new)
    print("moved", len(MOVES))
