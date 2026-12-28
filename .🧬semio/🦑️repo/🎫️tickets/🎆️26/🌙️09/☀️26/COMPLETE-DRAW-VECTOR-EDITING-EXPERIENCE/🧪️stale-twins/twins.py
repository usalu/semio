"""🪞️ Lists generated TypeScript twins whose content lags their Rust source: struct fields and enum variants the twin lacks.

Run: python3 -I -B twins.py [repository]. Reads only. Content, not file times: a twin can be rewritten today from an older source.
Heuristic: a type is matched to the Rust struct or enum of the same name that shares most names; macros and hand-renamed types are not followed.
"""
import collections, os, re, subprocess, sys, time

ROOT = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), *[".."] * 8))


def tracked(pattern):
    out = subprocess.run(["git", "-c", "core.quotepath=false", "-C", ROOT, "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", pattern], capture_output=True, check=True).stdout
    return [name for name in out.decode("utf-8").split("\0") if name and os.path.isfile(os.path.join(ROOT, name)) and "/🧪️" not in name and "/.🧬semio" not in "/" + name]


def twins():
    """Generated twins are not in git: every TypeScript file below the source folders, outside caches and packages."""
    for top_folder in ("🧰️framework", "✏️s"):
        for folder, folders, files in os.walk(os.path.join(ROOT, top_folder)):
            folders[:] = [name for name in folders if name not in ("node_modules", "target", ".cache", "dist", "🗑️generated") and not name.startswith("🧪️")]
            for name in files:
                if name.endswith(".ts"):
                    yield os.path.relpath(os.path.join(folder, name), ROOT)


def read(rel):
    with open(os.path.join(ROOT, rel), encoding="utf-8", errors="replace") as handle:
        return handle.read()


def balanced(text, start):
    depth = 0
    for at in range(start, len(text)):
        depth += {"{": 1, "(": 1, "[": 1, "}": -1, ")": -1, "]": -1}.get(text[at], 0)
        if depth == 0:
            return text[start + 1:at]
    return ""


def top(body):
    depth, part = 0, ""
    for char in body:
        depth += {"{": 1, "(": 1, "[": 1, "<": 1, "}": -1, ")": -1, "]": -1, ">": -1}.get(char, 0)
        if char == "," and depth <= 0:
            yield part
            part = ""
        else:
            part += char
    yield part


def camel(name):
    head, *rest = name.split("_")
    return head + "".join(word[:1].upper() + word[1:] for word in rest)


def rust_types():
    found = collections.defaultdict(list)
    for rel in tracked("*.rs"):
        text = re.sub(r"//[^\n]*", "", read(rel))
        for match in re.finditer(r"((?:#\[[^\n]*\]\s*)+)pub\s+(struct|enum)\s+(\w+)[^;{(]*\{", text):
            attributes, kind, name = match.group(1), match.group(2), match.group(3)
            if not re.search(r"Serialize|ToValue|TS\b|ts\(|serde", attributes):
                continue
            rule = re.search(r"rename_all\s*=\s*\"(\w+)\"", attributes)
            names = []
            for part in top(balanced(text, match.end() - 1)):
                if re.search(r"#\[(serde|ts|value)\([^\]]*\bskip\b(?!_)|flatten", part):
                    continue
                part_body = re.sub(r"#\[[^\]]*(?:\][^\]\n]*)?\]", "", part).strip()
                word = re.match(r"(?:pub(?:\([^)]*\))?\s+)?(\w+)", part_body)
                if not word:
                    continue
                renamed = re.search(r"\brename\s*=\s*\"([^\"]+)\"", part)
                value = word.group(1)
                if renamed:
                    value = renamed.group(1)
                elif kind == "struct" and rule and rule.group(1) == "camelCase":
                    value = camel(value)
                elif kind == "enum" and rule and rule.group(1) == "camelCase":
                    value = value[:1].lower() + value[1:]
                names.append(value)
            found[name].append((rel, names))
    return found


def main():
    types, stale = rust_types(), collections.defaultdict(list)
    for rel in twins():
        text = read(rel)
        header = text[:400]
        if "@generated" not in header:
            continue
        generator = re.search(r"`([^`]*(?:generate|typegen)[^`]*)`", header)
        plain = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
        for match in re.finditer(r"export type (\w+) =\s*(.*?)(?=\nexport |\Z)", plain, flags=re.S):
            name, body = match.group(1), match.group(2)
            if name not in types:
                continue
            present = set(re.findall(r"\b(\w+)\??\s*:", body)) | set(re.findall(r"\"([\w.-]+)\"", body))
            if not present:
                continue
            source, names = max(types[name], key=lambda entry: (len(present & set(entry[1])), -len(entry[1])))
            missing = [value for value in names if value not in present]
            if missing and len(present & set(names)) >= max(1, len(names) // 2):
                stale[(generator.group(1) if generator else "?", rel)].append((name, missing, source))
    for (generator, rel), rows in sorted(stale.items()):
        print(f"\n{rel}\n  generator: {generator}")
        for name, missing, source in rows:
            newer = time.strftime("%d.%m %H:%M", time.localtime(os.path.getmtime(os.path.join(ROOT, source))))
            print(f"  {name}: lacks {', '.join(missing)}  ({source}, changed {newer})")
    print(f"\n{sum(len(rows) for rows in stale.values())} types in {len(stale)} generated files lag their Rust source")


main()
