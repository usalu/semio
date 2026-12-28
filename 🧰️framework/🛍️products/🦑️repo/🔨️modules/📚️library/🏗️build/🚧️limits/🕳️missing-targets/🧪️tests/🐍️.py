"""Second implementation of the missing-target scan, used as the oracle of its TypeScript twin: `python3 🐍️.py <checkout>` prints the sorted findings as JSON. It shares no code with the twin and reads sources its own way."""

import json
import os
import posixpath
import re
import subprocess
import sys

SCRIPTS = (".ts", ".tsx", ".mts", ".cts", ".mjs", ".cjs", ".js")
FORMS = (".ts", ".tsx", ".mts", ".cts", ".mjs", ".cjs", ".js", ".json", ".d.ts", ".d.mts")
SWAPS = {".js": (".ts", ".tsx", ".mts"), ".mjs": (".mts", ".ts"), ".cjs": (".cts",), ".jsx": (".tsx",)}
ROOTS = ("🏢️semio-tech", "✏️s", "🌎️hub", "♻️mit-bestand", "🧰️framework", "🎓️teaching", "🧪️tests", ".config")
SKIPPED = {".git", ".cache", ".nx", ".venv", "node_modules", "target", "dist", "__pycache__", "🗑️generated", "🎫️tickets", "🧫️fixtures"}

SCRIPT_PIECES = re.compile(
    r"""(?P<comment>//[^\n]*|/\*.*?\*/)|(?P<string>"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`)|(?P<regex>(?<=[(,=:\[!&|?{};])\s*/(?![/*])(?:\\.|\[(?:\\.|[^\]\\\n])*\]|[^/\\\n\[])+/)""",
    re.S,
)
RUST_PIECES = re.compile(
    r"""(?P<comment>//[^\n]*|/\*(?:[^*/]|\*(?!/)|/(?!\*)|/\*.*?\*/)*\*/)|(?<![A-Za-z0-9_])[bc]?r(?P<hashes>#*)"(?P<raw>.*?)"(?P=hashes)|[bc]?"(?P<string>(?:\\.|[^"\\])*)"|(?P<char>'(?:\\u\{[0-9a-fA-F_]+\}|\\x..|\\.|[^\\'])')""",
    re.S,
)


def masked(pieces, text):
    """Returns the code with comments blanked and every string literal replaced by a numbered mark, and the strings."""
    strings = []

    def mark(match):
        if match.group("comment") is not None:
            return " "
        found = match.groupdict()
        if found.get("regex") is not None:
            return " 0 "
        if found.get("char") is not None:
            return " 0 "
        if found.get("raw") is not None:
            strings.append(found["raw"])
        elif pieces is RUST_PIECES:
            strings.append(unescape(found["string"]))
        else:
            strings.append(script_string(found["string"][1:-1]))
        return f'"{len(strings) - 1}"'

    return pieces.sub(mark, text), strings


def script_string(body):
    """The value of a JavaScript string literal body: code point, code unit and byte escapes, surrogate pairs joined."""
    def one(match):
        code = match.group(1) or match.group(2) or match.group(3)
        return chr(int(code, 16)) if code else match.group(4)

    decoded = re.sub(r"\\(?:u\{([0-9a-fA-F]+)\}|u([0-9a-fA-F]{4})|x([0-9a-fA-F]{2})|([\s\S]))", one, body)
    return decoded.encode("utf-16", "surrogatepass").decode("utf-16", "replace")


def unescape(body):
    def one(match):
        if match.group(1) or match.group(2):
            return chr(int((match.group(1) or match.group(2)).replace("_", ""), 16))
        return {"n": "\n", "r": "\r", "t": "\t", "0": "\0"}.get(match.group(3), match.group(3) or "")

    return re.sub(r"\\(?:u\{([0-9a-fA-F_]+)\}|x([0-9a-fA-F]{2})|\r?\n\s*|(.))", one, body)


def resolves(base):
    if os.path.isfile(base) or os.path.isdir(base):
        return True
    stem, extension = posixpath.splitext(base)
    if any(os.path.exists(stem + swap) for swap in SWAPS.get(extension, ())):
        return True
    return any(os.path.isfile(base + form) or os.path.isfile(posixpath.join(base, "index" + form)) for form in FORMS)


def script(root, importer, text):
    code, strings = masked(SCRIPT_PIECES, text)
    for match in re.finditer(r'(?:(?<![.\w$])(?:import|require)\s*\(\s*"(\d+)"\s*[),]|(?<![.\w$])(?:from|import)\s*"(\d+)")', code):
        specifier = strings[int(match.group(1) or match.group(2))]
        if not specifier.startswith(("./", "../")) or "${" in specifier:
            continue
        target = posixpath.normpath(posixpath.join(posixpath.dirname(importer), re.split(r"[?#]", specifier)[0]))
        if not target.startswith("..") and not resolves(posixpath.join(root, target)):
            yield "import", target


def rust(root, importer, text, graph):
    code, strings = masked(RUST_PIECES, text)
    directory, stem = posixpath.dirname(importer), posixpath.basename(importer)[:-3]
    exists = lambda path: os.path.isfile(posixpath.join(root, path))
    stack, attribute = [], None
    code = re.sub(r'#\s*\[\s*(?:path\s*=\s*[^"\s\]][^\]]*|cfg_attr\b[^\]]*\bpath\b[^\]]*)\]', "#[unjudged]", code)
    token = re.compile(r'(#\[unjudged\])|#\s*\[\s*path\s*=\s*"(\d+)"\s*\]|(?<![\w$:])mod\s+(\w+)\s*([;{])|([{}])|(;)')
    for match in token.finditer(code):
        unjudged, path, name, boundary, brace, semicolon = match.groups()
        if unjudged:
            attribute = False
        elif path is not None:
            attribute = strings[int(path)]
        elif name is not None:
            inline = [segment for segment in stack if segment is not None]
            if boundary == "{":
                stack.append(attribute or name)
            elif attribute is not False:
                if attribute is None:
                    bases = [posixpath.join(directory, *inline), posixpath.join(directory, stem, *inline)]
                    candidates = [form for base in bases for form in (posixpath.join(base, name + ".rs"), posixpath.join(base, name, "mod.rs"))]
                else:
                    bases = [posixpath.join(directory, *inline)] + ([posixpath.join(directory, stem, *inline)] if inline else [])
                    candidates = [posixpath.join(base, attribute) for base in bases]
                candidates = [posixpath.normpath(one) for one in candidates]
                for one in candidates:
                    if exists(one):
                        graph["loaders"].setdefault(one, set()).add(importer)
                if not any(exists(one) for one in candidates):
                    yield "module", candidates[0]
            attribute = None
        elif brace == "{":
            stack.append(None)
        elif brace == "}":
            if stack:
                stack.pop()
        elif semicolon:
            attribute = None
    for match in re.finditer(r'(?<![\w$])include(?:_str|_bytes)?\s*!\s*[(\[{]\s*(?:"(\d+)"|concat\s*!\s*\(\s*env\s*!\s*\(\s*"(\d+)"\s*\)((?:\s*,\s*"\d+")+)\s*\))', code):
        if match.group(1) is not None:
            path = strings[int(match.group(1))]
            if path.startswith("/") or "$" in path:
                continue
            target = posixpath.normpath(posixpath.join(directory, path))
            if target.startswith(".."):
                continue
            if exists(target):
                if target.endswith(".rs"):
                    graph["loaders"].setdefault(target, set()).add(importer)
            else:
                yield "include", target
        elif strings[int(match.group(2))] == "CARGO_MANIFEST_DIR":
            graph["deferred"].append((importer, "." + "".join(strings[int(index)] for index in re.findall(r'"(\d+)"', match.group(3)))))


def manifest_includes(root, graph):
    for importer, path in graph["deferred"]:
        reached, todo, folders = {importer}, [importer], set()
        while todo:
            current = todo.pop()
            folders |= graph["roots"].get(current, set())
            for loader in graph["loaders"].get(current, ()):
                if loader not in reached:
                    reached.add(loader)
                    todo.append(loader)
        targets = [posixpath.normpath(posixpath.join(folder, path)) for folder in sorted(folders)]
        targets = [target for target in targets if not target.startswith("..")]
        if targets and not any(os.path.exists(posixpath.join(root, target)) for target in targets):
            yield "include", targets[0], importer


def manifest(root, importer, text, graph):
    section = ""
    folder = posixpath.dirname(importer)
    package = re.search(r"(?m)^\[package\]", text) is not None
    if package:
        for source in ("src/lib.rs", "src/main.rs", "build.rs"):
            graph["roots"].setdefault(posixpath.normpath(posixpath.join(folder, source)), set()).add(folder)
    for line in text.splitlines():
        line = re.sub(r'("(?:\\.|[^"\\])*"|\'[^\']*\')|#.*', lambda match: match.group(1) or "", line).strip()
        header = re.match(r"\[\[?\s*([^\]]+?)\s*\]\]?$", line)
        if header:
            section = header.group(1)
            continue
        named = []
        dependencies = re.search(r"(^|[.-])(dependencies|patch|replace)($|\.)", section)
        if dependencies:
            found = re.search(r'(?:\{|,)\s*path\s*=\s*"([^"]+)"', line) or (re.match(r'path\s*=\s*"([^"]+)"', line) if "." in section else None)
            if found:
                named.append(posixpath.join(found.group(1), "Cargo.toml"))
        elif section in ("lib", "bin", "test", "bench", "example"):
            found = re.match(r'path\s*=\s*"([^"]+)"', line)
            if found:
                named.append(found.group(1))
        elif section == "package":
            found = re.match(r'build\s*=\s*"([^"]+)"', line)
            if found:
                named.append(found.group(1))
        if package and (section in ("lib", "bin", "test", "bench", "example", "package")):
            for path in named:
                graph["roots"].setdefault(posixpath.normpath(posixpath.join(folder, path)), set()).add(folder)
        for path in named:
            target = posixpath.normpath(posixpath.join(posixpath.dirname(importer), path))
            if not path.startswith("/") and not target.startswith("..") and not os.path.exists(posixpath.join(root, target)):
                yield "manifest", target


def files(root):
    wanted = lambda name: name.endswith(".rs") or name == "Cargo.toml" or name.endswith(SCRIPTS)
    for name in os.listdir(root):
        if wanted(name) and os.path.isfile(os.path.join(root, name)):
            yield name
    for top in ROOTS:
        for folder, folders, names in os.walk(os.path.join(root, top)):
            folders[:] = [name for name in folders if name not in SKIPPED]
            for name in names:
                if wanted(name) and not os.path.islink(os.path.join(folder, name)):
                    yield os.path.relpath(os.path.join(folder, name), root).replace(os.sep, "/")


def scan(root):
    found = []
    graph = {"loaders": {}, "roots": {}, "deferred": []}
    for importer in files(root):
        if importer.endswith((".d.ts", ".d.mts", ".d.cts")):
            continue
        reader = rust if importer.endswith(".rs") else manifest if posixpath.basename(importer) == "Cargo.toml" else script
        try:
            with open(os.path.join(root, importer), encoding="utf-8", errors="replace") as source:
                text = source.read()
        except OSError:
            continue
        extra = () if reader is script else (graph,)
        found.extend((kind, target, importer) for kind, target in reader(root, importer, text, *extra))
    found.extend(manifest_includes(root, graph))
    paths = sorted({path for _, target, importer in found for path in (target, importer)})
    ignored = set()
    if paths:
        run = subprocess.run(["git", "check-ignore", "--no-index", "-z", "--stdin"], cwd=root, input="\0".join(paths).encode() + b"\0", capture_output=True, check=False)
        if run.returncode not in (0, 1):
            raise RuntimeError(run.stderr.decode())
        ignored = set(run.stdout.decode().split("\0"))
    grouped = {}
    for kind, target, importer in found:
        if target not in ignored and importer not in ignored:
            grouped.setdefault((kind, target), set()).add(importer)
    return [{"kind": kind, "target": target, "importers": sorted(importers)} for (kind, target), importers in sorted(grouped.items())]


if __name__ == "__main__":
    json.dump(scan(os.path.abspath(sys.argv[1])), sys.stdout, ensure_ascii=False)
