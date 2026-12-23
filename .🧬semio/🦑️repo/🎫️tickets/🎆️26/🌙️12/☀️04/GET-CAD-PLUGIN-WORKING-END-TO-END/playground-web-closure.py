"""🌐️ Lists what the React bundle and the generators of `playground cad react` read, on the frozen base (ours live,
every other file as in the commit of consistent-stage.json) and reports the foreign files that differ from it and the
imports that do not resolve. Usage: python3 -I playground-web-closure.py <out.json>. Reads only.
"""
import json, os, re, subprocess, sys
from pathlib import Path

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
BASE = json.loads((TICKET / "consistent-stage.json").read_text())
EXTENSIONS = (".ts", ".tsx", ".js", ".mjs", ".cjs", ".mts", ".json", ".css", ".jsx")
KEPT = {"🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🟦️.tsx"}
SHARED = ("World3dHost/", "/🪟️Window/", "WindowSearch", "route-and-chrome", "engagement-keys")


def git(*arguments, data=None):
    return subprocess.run(["git", "--no-optional-locks", *arguments], cwd=ROOT, capture_output=True, check=True, input=data).stdout


def rows(*arguments):
    return [row for row in git(*arguments).decode().split("\0") if row]


TREE = {path: meta.split()[2] for meta, path in (row.split("\t", 1) for row in rows("ls-tree", "-r", "-z", BASE["commit"]))}
CHANGED = set(rows("diff", "--name-only", "-z", BASE["commit"]))
NEW = set(rows("ls-files", "-z", "--others", "--exclude-standard"))


def ours(path):
    return any(path == entry or entry.endswith("/") and path.startswith(entry) for entry in BASE["ours"]) or any(mark in path for mark in SHARED)


def live(path):
    file = ROOT / path
    return file.read_text("utf8", "replace") if file.is_file() else None


CACHE = {}


def frozen(path):
    if path not in CACHE:
        if ours(path) or path in KEPT or path not in CHANGED and path not in NEW:
            CACHE[path] = live(path)
        elif path in TREE:
            CACHE[path] = git("cat-file", "blob", TREE[path]).decode("utf8", "replace")
        else:
            CACHE[path] = live(path)
    return CACHE[path]


def document(text):
    try:
        return json.loads(re.sub(r"(?m)^\s*//.*$", "", text))
    except ValueError:
        return {}


def listed():
    return set(TREE) | NEW


PACKAGES = {}
for path in sorted(listed()):
    if path.endswith("package.json") and not path.startswith(".🧬semio/") and (text := frozen(path)):
        manifest = document(text)
        if isinstance(manifest, dict) and manifest.get("name"):
            PACKAGES.setdefault(manifest["name"], (os.path.dirname(path), manifest))


def target_of(value):
    if isinstance(value, str):
        return value
    if isinstance(value, dict):
        for key in ("browser", "import", "default", "types"):
            if key in value and (found := target_of(value[key])):
                return found
    return None


def file_of(path):
    path = os.path.normpath(path)
    for candidate in (path, *(path + extension for extension in EXTENSIONS), *(path + "/index" + extension for extension in EXTENSIONS)):
        if frozen(candidate) is not None:
            return candidate
    return None


def unescape(request):
    if "\\u" not in request:
        return request
    return json.loads('"' + request + '"').encode("utf-16", "surrogatepass").decode("utf-16")


def resolve(source, request):
    request = unescape(request).split("?")[0].split("#")[0]
    if request.startswith("."):
        return file_of(os.path.join(os.path.dirname(source), request)), True
    parts = request.split("/")
    name = "/".join(parts[:2]) if request.startswith("@") else parts[0]
    if name not in PACKAGES:
        return None, False
    folder, manifest = PACKAGES[name]
    sub = "./" + request[len(name) + 1:] if len(request) > len(name) else "."
    exports = manifest.get("exports")
    if isinstance(exports, str) or isinstance(exports, dict) and not any(key.startswith(".") for key in exports):
        exports = {".": exports}
    if exports:
        if sub in exports and (target := target_of(exports[sub])):
            return file_of(os.path.join(folder, target)), True
        for key, value in exports.items():
            if "*" in key:
                head, tail = key.split("*", 1)
                if sub.startswith(head) and sub.endswith(tail) and (target := target_of(value)):
                    return file_of(os.path.join(folder, target.replace("*", sub[len(head):len(sub) - len(tail)]))), True
        return None, True
    return file_of(os.path.join(folder, sub if sub != "." else manifest.get("module") or manifest.get("main") or "index")), True


STATIC = re.compile(r"""(?m)^[ \t]*(import|export)\s+(type\s+)?((?:[\w$*]+\s*,?\s*)?(?:\{[^}]*\}|\*(?:\s+as\s+[\w$]+)?)?)\s*from\s*["']([^"'\n]+)["']""")
BARE = re.compile(r"""(?m)^[ \t]*import\s*["']([^"'\n]+)["']""")
DYNAMIC = re.compile(r"""\b(?:import|require)\(\s*["']([^"'\n$]+)["']""")
ASSET = re.compile(r"""new URL\(\s*["'](\.[^"'\n$]+\.[a-z0-9]+)["']\s*,\s*import\.meta\.url""")
STYLE = re.compile(r"""@import\s+(?:url\()?["']([^"']+)["']""")


def imports(source, text):
    if source.endswith(".json"):
        return
    text = re.sub(r"(?ms)^[ \t]*/\*.*?\*/", "", text)
    text = re.sub(r"(?m)^[ \t]*//.*$", "", text)
    if source.endswith(".css"):
        for request in STYLE.findall(text):
            yield request, False, ()
        return
    for _, kind, clause, request in STATIC.findall(text):
        names = []
        if braces := re.search(r"\{([^}]*)\}", clause):
            for entry in braces.group(1).split(","):
                entry = entry.strip()
                if entry and not entry.startswith("type "):
                    names.append(entry.split(" as ")[0].strip())
        typed = bool(kind) or bool(re.search(r"\{", clause)) and not names and not clause.strip().startswith("*")
        yield request, typed, () if typed else tuple(names)
    for pattern in (BARE, DYNAMIC, ASSET):
        for request in pattern.findall(text):
            yield request, False, ()


def exported(path, seen=None):
    seen = seen or set()
    if path in seen:
        return set()
    seen.add(path)
    text = frozen(path) or ""
    names = set(re.findall(r"\bexport\s+(?:declare\s+)?(?:default\s+)?(?:abstract\s+)?(?:async\s+)?(?:(?:const\s+enum|const|let|var|class|type|interface|enum|namespace)\s+|function\s*\*\s*|function\s+)([\w$]+)", text))
    names |= set(re.findall(r"\bexport\s+\*\s+as\s+([\w$]+)", text))
    for body in re.findall(r"\bexport\s*(?:type\s+)?\{([^}]*)\}", text):
        names |= {entry.split(" as ")[-1].strip().removeprefix("type ") for entry in body.split(",") if entry.strip()}
    for line in re.findall(r"(?m)^export\s+(?:const|let|var)\s+(.*)$", text):
        names |= set(re.findall(r"(?:^|,)\s*([\w$]+)\s*(?::[^=,]+)?=(?!>)", line))
    for body in re.findall(r"\bexport\s+(?:const|let|var)\s+[\{\[]([^}\]]*)[\}\]]", text):
        names |= {entry.split(":")[-1].strip() for entry in body.split(",")}
    for request in re.findall(r"""\bexport\s+(?:type\s+)?\*\s+from\s*["']([^"']+)["']""", text):
        found, _ = resolve(path, request)
        if found:
            names |= exported(found, seen)
    return names


def closure(roots):
    seen, missing, names, queue = {}, [], [], [(root, None) for root in roots]
    while queue:
        source, parent = queue.pop()
        if source in seen or (text := frozen(source)) is None:
            continue
        seen[source] = parent
        for request, typed, wanted in imports(source, text):
            found, local = resolve(source, request)
            if found is None:
                if local and not typed:
                    missing.append([source, request])
                continue
            queue.append((found, source))
            if wanted and not found.endswith((".json", ".css")) and (found in CHANGED | NEW or source in CHANGED | NEW):
                absent = [name for name in wanted if name != "default" and name not in exported(found)]
                if absent:
                    names.append([source, found, absent])
    return seen, missing, names


VARIANT = "✏️s/🧑‍💻dev/🎭️variants/📐️cad/"
BUNDLE = [VARIANT + "🚀️entry/🟦️.ts"] + sorted(path for path in listed() if path.startswith("✏️s/🔌️plugins/📐️cad/") and "/🧩️extensions/" in path and path.endswith("/🟦️.ts") and "🧪️tests" not in path)
TOOLING = [VARIANT + "🏗️builder/🌐️vite/🟦️.ts", "📜️script.ts", "✏️s/🧑‍💻dev/📜️script.ts", "✏️s/🧑‍💻dev/📐️cad/🏗️build/📜️script.ts", "✏️s/🧑‍💻dev/🧩️catalog/🧊️wgpu/🟦️.ts",
           "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/📜️script.ts"]


def settled(roots):
    """🧷️ Keeps live every frozen foreign file that an import on the frozen base needs in its newer form."""
    while True:
        CACHE.clear()
        seen, missing, names = closure(roots)
        newer = {found for _, found, _ in names if found in CHANGED and not ours(found) and found not in KEPT}
        for source, request in missing:
            if source in CHANGED and not ours(source) and source not in KEPT:
                newer.add(source)
        if not newer:
            return seen, missing, names
        KEPT.update(newer)


result = {"absentRoots": [root for root in BUNDLE + TOOLING if frozen(root) is None]}
for label, roots in (("bundle", BUNDLE), ("tooling", TOOLING)):
    seen, missing, names = settled(roots) if label == "bundle" else closure(roots)
    foreign = sorted(path for path in seen if path in CHANGED and not ours(path) and path not in KEPT)
    result[label] = {
        "files": len(seen),
        "foreignFromCommit": [path for path in foreign if path in TREE and (ROOT / path).is_file()],
        "keptLive": sorted(path for path in KEPT if path in seen),
        "foreignNew": sorted(path for path in seen if path in NEW and not ours(path)),
        "oursChanged": sorted(path for path in seen if path in CHANGED | NEW and ours(path)),
        "missing": sorted(missing),
        "missingNames": sorted(names),
    }
CACHE.clear()
frozen = live
for label, roots in (("live-bundle", BUNDLE), ("live-tooling", TOOLING)):
    _, missing, names = closure(roots)
    result[label] = {"missing": sorted(missing), "missingNames": sorted(names)}
staged = result["bundle"]["foreignFromCommit"]
Path(sys.argv[1]).write_text(json.dumps(result, ensure_ascii=False, indent=1))
(TICKET / "web-stage.json").write_text(json.dumps({"commit": BASE["commit"], "ours": [*BASE["ours"], *result["bundle"]["oursChanged"]], "staged": staged}, ensure_ascii=False, indent=1))
for label, value in result.items():
    if label != "absentRoots":
        print(label, {key: entry if isinstance(entry, int) else len(entry) for key, entry in value.items()})
print("union with consistent-stage.json", len(set(BASE["staged"]) | set(staged)), "rust stage", len(BASE["staged"]))
