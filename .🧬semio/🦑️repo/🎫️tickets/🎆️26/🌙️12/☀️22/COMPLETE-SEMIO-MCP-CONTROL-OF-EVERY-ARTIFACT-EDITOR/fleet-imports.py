"""👯 Names every Rust file of a tree that imports one name twice at its top level: python3 fleet-imports.py <tree> [compiled tree]. Files equal to those of the compiled tree are left out. A hit is a hint: a module and a function, or a type and a derive macro, may share a name. Ends with 1 if anything is named."""
import os, re, sys

TREE = sys.argv[1].rstrip("/")
PROVEN = sys.argv[2].rstrip("/") if len(sys.argv) > 2 else None
SKIPPED = {"target", "node_modules", ".git", ".cache"}
NOISE = re.compile(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"', re.S)
TOKEN = re.compile(r"'[{}]'|[{}]|((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?\buse\s+([^;]+);")


def parts(text):
    depth, start = 0, 0
    for place, sign in enumerate(text):
        depth += (sign == "{") - (sign == "}")
        if sign == "," and depth == 0:
            yield text[start:place]
            start = place + 1
    yield text[start:]


def leaves(text, before=""):
    text = text.strip()
    if "{" in text:
        head = before + text[: text.index("{")]
        return [name for part in parts(text[text.index("{") + 1 : text.rindex("}")]) if part.strip() for name in leaves(part, head)]
    alias = re.search(r"\bas\s+(\w+)$", text)
    name = alias[1] if alias else text.split("::")[-1].strip()
    if name == "self":
        name = before.rstrip(": ").split("::")[-1].strip()
    return [] if name in ("*", "_", "") else [(name, re.sub(r"\s", "", before + text))]


def twice(path):
    source = NOISE.sub(lambda m: "\n" * m[0].count("\n") if m[0][0] == "/" else '""', open(path, encoding="utf8", errors="replace").read())
    depth, seen, found = 0, {}, []
    for token in TOKEN.finditer(source):
        if token[0] in "{}":
            depth += 1 if token[0] == "{" else -1
        elif token[2] and depth == 0 and "cfg" not in token[1]:
            line = source.count("\n", 0, token.start(2)) + 1
            for name, whole in leaves(token[2]):
                if name in seen:
                    found.append((name, seen[name], line))
                else:
                    seen[name] = line
    return found


def proven(path):
    other = PROVEN and PROVEN + path[len(TREE):]
    return bool(other) and os.path.isfile(other) and open(other, "rb").read() == open(path, "rb").read()


files = hits = 0
for folder, folders, names in os.walk(TREE):
    folders[:] = [name for name in folders if name not in SKIPPED]
    for name in names:
        if name.endswith(".rs"):
            files += 1
            path = os.path.join(folder, name)
            found = twice(path)
            if found and not proven(path):
                hits += 1
                print(path[len(TREE) + 1 :], "; ".join(f"{name} in lines {first} and {second}" for name, first, second in found))
print(f"{files} Rust files, {hits} with a name imported twice")
sys.exit(hits > 0)
