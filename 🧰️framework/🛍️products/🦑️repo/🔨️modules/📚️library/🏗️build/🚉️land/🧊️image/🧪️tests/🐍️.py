import hashlib
import json
import sys

SKIPPED = {"node_modules", "dist", "target", ".cache", "🤖️generated", "🗑️generated"}
LOADERS = {".ts", ".mts", ".tsx", ".js", ".mjs", ".json"}
EXTENSIONS = [".ts", ".mts", ".tsx", ".js", ".mjs", ".json"]
REWRITES = {".js": ".ts", ".mjs": ".mts"}


def literals(text):
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
        elif c in "\"'":
            j = i + 1
            while j < n and text[j] != c and text[j] != "\n":
                j += 2 if text[j] == "\\" else 1
            out.append((i, text[i + 1:j], text[:i]))
            i = j + 1
        elif c == "`":
            j = i + 1
            while j < n and text[j] != "`":
                j += 2 if text[j] == "\\" else 1
            out.append((i, text[i + 1:j], text[:i]))
            i = j + 1
        else:
            i += 1
    return out


def specifiers(text):
    found = []
    for _at, value, before in literals(text):
        tail = before.rstrip()
        if tail.endswith("from") or tail.endswith("import") or tail.endswith("import(") or tail.endswith("require(") or tail.endswith("import (") or tail.endswith("require ("):
            if value.startswith("."):
                found.append(value)
    return found


def ext(path):
    name = path.rsplit("/", 1)[-1]
    return name[name.rfind("."):] if "." in name else ""


def normalize(parts):
    out = []
    for part in parts:
        if part == "..":
            out.append(None) if not out else out.pop()
        elif part not in ("", "."):
            out.append(part)
    return out


def resolve(files, source, specifier):
    base = normalize(source.split("/")[:-1] + specifier.split("/"))
    path = "/".join(base)
    stem = path[: len(path) - len(ext(path))] if ext(path) else path
    candidates = [path] + [path + e for e in EXTENSIONS]
    if ext(path) in REWRITES:
        candidates.append(stem + REWRITES[ext(path)])
    candidates += [path + "/index" + e for e in EXTENSIONS]
    return next((c for c in candidates if c in files), None)


def eligible(path, root):
    parts = path.split("/")
    return parts[0] == root and not any(p in SKIPPED for p in parts[:-1]) and ext(path) in LOADERS


def closure(case, root):
    files = case["files"]
    seen, todo = set(), [case["entry"]]
    while todo:
        path = todo.pop()
        if path in seen or path not in files or not eligible(path, root):
            continue
        seen.add(path)
        if ext(path) != ".json":
            for specifier in specifiers(files[path]):
                target = resolve(files, path, specifier)
                if target is not None:
                    todo.append(target)
    return sorted(seen, key=lambda p: p.encode("utf8"))


def digest(case, paths):
    lines = "".join(p + "\t" + hashlib.sha256(case["files"][p].encode("utf8")).hexdigest() + "\n" for p in sorted(paths, key=lambda p: p.encode("utf8")))
    return hashlib.sha256(lines.encode("utf8")).hexdigest()


if __name__ == "__main__":
    fixture = json.load(open(sys.argv[1], encoding="utf8"))
    rows = []
    for case in fixture["cases"]:
        paths = closure(case, fixture["root"])
        rows.append({"name": case["name"], "closure": paths, "digest": digest(case, paths)})
    print(json.dumps(rows, ensure_ascii=False))
