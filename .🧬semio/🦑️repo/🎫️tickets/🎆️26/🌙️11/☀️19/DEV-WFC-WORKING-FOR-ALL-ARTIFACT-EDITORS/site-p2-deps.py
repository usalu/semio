"""🔎️ Finds code of the wfc component's dependency graph that wasm32-wasip2 compiles but that names a crate its manifest declares only for
other targets. Usage: site-p2-deps.py <cargo metadata of wasm32-wasip2> [--uses <crate_name::path>]
It follows `mod`, `#[path]` and `include!` from each library root and drops everything behind a `cfg` that is false on that target."""
import json
import os
import re
import sys

FLAGS = {"target_arch": "wasm32", "target_env": "p2", "target_os": "wasi", "target_family": "wasm", "target_pointer_width": "32",
         "target_endian": "little", "target_vendor": "unknown", "panic": "abort"}
TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|b?\'(?:\\.[^\']*|[^\\\'])\'', re.S)


def evaluate(text, features):
    tokens = re.findall(r'[A-Za-z_][A-Za-z0-9_]*|"[^"]*"|[(),=]', text)
    at = 0

    def term():
        nonlocal at
        name = tokens[at]
        at += 1
        if at < len(tokens) and tokens[at] == "(":
            at += 1
            values = []
            while tokens[at] != ")":
                values.append(term())
                if tokens[at] == ",":
                    at += 1
            at += 1
            return all(values) if name == "all" else not values[0] if name == "not" else any(values)
        if at < len(tokens) and tokens[at] == "=":
            value = tokens[at + 1].strip('"')
            at += 2
            return value in features if name == "feature" else FLAGS.get(name) == value
        return name == "wasm"

    return term()


def closing(code, start):
    depth = 0
    for at in range(start, len(code)):
        if code[at] in "([{":
            depth += 1
        elif code[at] in ")]}":
            depth -= 1
            if depth == 0:
                return at
    return len(code) - 1


def strip(source, features):
    """✂️ The source without comments and without items the target does not compile; line numbers are kept."""
    plain = TOKEN.sub(lambda m: re.sub(r"[^\n]", " ", m[0]) if m[0].startswith("/") else m[0], source)
    code = TOKEN.sub(lambda m: re.sub(r"[^\n]", "_", m[0]), source)
    out = list(plain)

    def blank(a, b):
        for at in range(a, b):
            if out[at] != "\n":
                out[at] = " "

    for match in re.finditer(r"#(!?)\[\s*cfg\s*\(", code):
        if out[match.start()] == " ":
            continue
        end = closing(code, match.start() + 1 + len(match[1]))
        opened = plain.index("(", match.start())
        if evaluate(plain[opened + 1:closing(code, opened)], features):
            continue
        if match[1]:
            return ""
        at = end + 1
        while True:
            at += len(code[at:]) - len(code[at:].lstrip())
            if code.startswith("#[", at):
                at = closing(code, at + 1) + 1
            else:
                break
        to_semicolon = re.match(r"(pub(\([^)]*\))?\s+)?(use|static|const|type|let)\b(?!\s+fn)", code[at:])
        item = to_semicolon or re.match(r'(pub(\([^)]*\))?\s+)?((unsafe|async|const|extern\s+"[^"]*"|extern)\s+)*(fn|impl|struct|enum|union|mod|trait|macro_rules)\b', plain[at:])
        depth = 0
        while at < len(code):
            char = code[at]
            if char in "([{":
                if char == "{" and depth == 0 and not to_semicolon:
                    at = closing(code, at)
                    break
                depth += 1
            elif char in ")]}":
                if depth == 0:
                    at -= 1
                    break
                depth -= 1
            elif depth == 0 and (char == ";" or (char == "," and not item)):
                break
            at += 1
        blank(match.start(), min(at + 1, len(code)))
    return "".join(out)


def sources(root, features):
    """🗂️ Every file of one library the target compiles, with its stripped text."""
    seen, todo = {}, [os.path.normpath(root)]
    while todo:
        path = todo.pop()
        if path in seen or not os.path.isfile(path):
            continue
        with open(path, encoding="utf-8") as handle:
            text = seen[path] = strip(handle.read(), features)
        folder, stem = os.path.dirname(path), os.path.splitext(os.path.basename(path))[0]
        for match in re.finditer(r'(?:#\[\s*path\s*=\s*"([^"]+)"\s*\]\s*(?:#\[[^\]]*\]\s*)*)?(?:pub(?:\([^)]*\))?\s+)?\bmod\s+([A-Za-z0-9_]+)\s*;', text):
            if match[1]:
                todo.append(os.path.normpath(os.path.join(folder, match[1])))
            else:
                todo.extend(os.path.join(folder, c) for c in (f"{match[2]}.rs", f"{match[2]}/mod.rs", f"{stem}/{match[2]}.rs"))
        for match in re.finditer(r'\binclude!\s*\(\s*"([^"]+\.rs)"', text):
            todo.append(os.path.normpath(os.path.join(folder, match[1])))
    return seen


def main():
    meta = json.load(open(sys.argv[1], encoding="utf-8"))
    wanted = sys.argv[3] if len(sys.argv) > 3 and sys.argv[2] == "--uses" else None
    by = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    seen, todo = set(), [i for i, p in by.items() if p["name"] == "semio-hub-wfc-component"]
    while todo:
        i = todo.pop()
        if i not in seen:
            seen.add(i)
            todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] != "dev" for k in d["dep_kinds"])]
    found = files = 0
    for i in sorted(seen, key=lambda i: by[i]["name"]):
        package, features = by[i], set(nodes[i]["features"])
        if package["source"]:
            continue
        libraries = [t["src_path"] for t in package["targets"] if set(t["kind"]) & {"lib", "rlib", "cdylib", "proc-macro"}]
        if not libraries:
            continue
        here, elsewhere = set(), set()
        for dependency in package["dependencies"]:
            alias = (dependency["rename"] or dependency["name"]).replace("-", "_")
            if dependency["kind"] is None:
                target = dependency["target"]
                active = target is None or (target.startswith("cfg(") and evaluate(target[4:-1], set()))
                (here if active else elsewhere).add(alias)
        missing = elsewhere - here
        if not missing and not wanted:
            continue
        for path, text in sources(libraries[0], features).items():
            files += 1
            for number, line in enumerate(text.split("\n"), 1):
                if wanted:
                    if wanted in line:
                        found += 1
                        print(f"{package['name']}: {path}:{number}: {line.strip()[:160]}")
                    continue
                for alias in missing:
                    if re.search(rf"(?<![A-Za-z0-9_:]){alias}::|\buse\s+(?:::)?{alias}\b|(?<![A-Za-z0-9_])::{alias}::", line):
                        found += 1
                        print(f"{package['name']}: {alias}: {path}:{number}: {line.strip()[:160]}")
    print(f"{found} lines in {files} files read", file=sys.stderr)


main()
