"""🔢️ Argument counts of every function whose definition is new or changed against a base capture, checked at every call in the tree.
`python3 interim-arity.py <base capture> <tree>` reads only. It sees neither types nor borrows."""
import os, re, sys

base, tree = sys.argv[1:3]


def files(root):
    for top in ("🧰️framework", "✏️s", "🌎️hub"):
        for directory, names, members in os.walk(os.path.join(root, top)):
            names[:] = [name for name in names if name not in ("node_modules", "target", "🗑️generated", ".cache")]
            for member in members:
                if member.endswith(".rs"):
                    yield os.path.relpath(os.path.join(directory, member), root)


def clean(text):
    text = re.sub(r'r#+"(?:.|\n)*?"#+|"(?:\\.|[^"\\])*"', '""', text)
    text = re.sub(r"'(?:\\.|[^'\\])'", "' '", text)
    return re.sub(r"//[^\n]*|/\*(?:.|\n)*?\*/", "", text)


def split(text, start, opening="(", closing=")"):
    depth, angle, parts, current, index, bars = 0, 0, [], "", start, False
    while index < len(text):
        char = text[index]
        if char in "([{":
            depth += 1
        elif char in ")]}":
            depth -= 1
            if depth == 0:
                break
        if char == "<" and (current.rstrip().endswith("::") or opening == "fn"):
            angle += 1
        elif char == ">" and angle and text[index - 1] not in "-=":
            angle -= 1
        if char == "|" and depth == 1 and text[index + 1 : index + 2] != "|" and text[index - 1] != "|":
            bars = not bars
        if char == "," and depth == 1 and not angle and not bars:
            parts.append(current)
            current = ""
        elif not (depth == 1 and char == "(" and index == start):
            current += char
        index += 1
    parts.append(current)
    return [part for part in (p.strip() for p in parts) if part]


def definitions(text):
    found = {}
    for match in re.finditer(r"\bfn\s+([a-z_][a-z0-9_]*)\s*", text):
        index = match.end()
        if index < len(text) and text[index] == "<":
            depth = 0
            while index < len(text):
                depth += text[index] == "<"
                depth -= text[index] == ">" and text[index - 1] not in "-="
                index += 1
                if depth == 0:
                    break
        if index >= len(text) or text[index] != "(":
            continue
        depth, angle, count, current, i = 0, 0, 0, "", index
        parts = []
        while i < len(text):
            c = text[i]
            if c in "([{<":
                depth += 1
            elif c in ")]}" or (c == ">" and text[i - 1] not in "-="):
                depth -= 1
                if depth == 0:
                    break
            if c == "," and depth == 1:
                parts.append(current)
                current = ""
            elif i != index:
                current += c
            i += 1
        parts.append(current)
        parts = [p.strip() for p in parts if p.strip()]
        method = bool(parts) and re.match(r"&?\s*('\w+\s+)?(mut\s+)?self\b", parts[0]) is not None
        found.setdefault(match.group(1), set()).add((len(parts) - method, method))
    return found


everything = {path: clean(open(os.path.join(tree, path), encoding="utf-8", errors="replace").read()) for path in files(tree)}
changed = {}
for path, text in everything.items():
    before = os.path.join(base, path)
    old = clean(open(before, encoding="utf-8", errors="replace").read()) if os.path.isfile(before) else ""
    if old == text:
        continue
    had, has = definitions(old), definitions(text)
    for name, shapes in has.items():
        if had.get(name) != shapes:
            changed.setdefault(name, set()).update(shapes)
allowed = {}
for text in everything.values():
    for name, shapes in definitions(text).items():
        if name in changed:
            allowed.setdefault(name, set()).update(shapes)
bad = 0
for name in sorted(changed):
    for path, text in everything.items():
        for match in re.finditer(r"(?<![A-Za-z0-9_])" + name + r"\s*(?:::<[^()]*>)?\(", text):
            head = text[max(0, match.start() - 8) : match.start()]
            if re.search(r"\bfn\s+$", head):
                continue
            count = len(split(text, match.end() - 1))
            dotted = head.rstrip().endswith(".")
            path_call = head.rstrip().endswith("::")
            fits = any(count == n if dotted == method or not path_call else count in (n, n + method) for n, method in allowed[name])
            if not fits:
                bad += 1
                print(f"{path.split('🔨️modules/')[-1]}: {name}({count} args), defined with {sorted(n for n, _ in allowed[name])}")
print(f"{len(changed)} changed or new functions, {bad} call(s) with another argument count")
