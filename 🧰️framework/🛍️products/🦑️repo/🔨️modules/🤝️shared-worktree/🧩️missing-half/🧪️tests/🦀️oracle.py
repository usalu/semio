"""🦀️ An independent reading of `🧫️fixtures/🦀️references.json`: a character scanner that drops comments and keeps strings apart from code."""
import json, pathlib, re, sys


def split(text):
    """🔪️ The code of a Rust source with every string literal replaced by its number, and the literals."""
    code, literals, i, n = [], [], 0, len(text)

    def word(c):
        return c.isalnum() or c == "_"

    while i < n:
        c = text[i]
        if text.startswith("//", i):
            end = text.find("\n", i)
            i = n if end < 0 else end
        elif text.startswith("/*", i):
            depth = 1
            i += 2
            while i < n and depth:
                if text.startswith("/*", i):
                    depth, i = depth + 1, i + 2
                elif text.startswith("*/", i):
                    depth, i = depth - 1, i + 2
                else:
                    i += 1
            code.append(" ")
        elif word(c):
            j = i
            while j < n and word(text[j]):
                j += 1
            name = text[i:j]
            k = j
            while k < n and text[k] == "#":
                k += 1
            if name in ("r", "br", "cr") and k < n and text[k] == '"':
                closing = '"' + "#" * (k - j)
                end = text.find(closing, k + 1)
                end = n if end < 0 else end
                code.append('"%d"' % len(literals))
                literals.append(text[k + 1 : end])
                i = end + len(closing)
            else:
                code.append(name)
                i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            code.append('"%d"' % len(literals))
            literals.append(text[i + 1 : j])
            i = j + 1
        elif c == "'":
            if i + 1 < n and text[i + 1] == "\\":
                i = text.index("'", i + 3) + 1
            elif i + 2 < n and text[i + 2] == "'":
                i += 3
            else:
                code.append(c)
                i += 1
        else:
            code.append(c)
            i += 1
    return "".join(code), literals


def references(text):
    code, literals = split(text)
    found = [m.group(1) for m in re.finditer(r'\binclude(?:_str|_bytes)?!\(\s*"(\d+)"', code)]
    stack, inside = [], []
    for at, c in enumerate(code):
        inside.append(any(stack))
        if c == "{":
            stack.append(re.search(r"\bmod\s+\w+\s*$", code[:at][-200:]) is not None)
        elif c == "}" and stack:
            stack.pop()
    found += [m.group(1) for m in re.finditer(r'#\[path\s*=\s*"(\d+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;', code) if not inside[m.start()]]
    return sorted(literals[int(index)] for index in found)


fixture = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🦀️references.json").read_text(encoding="utf-8"))
wrong = [(row["name"], references(row["text"])) for row in fixture["cases"] if references(row["text"]) != sorted(row["references"])]
print(json.dumps({"cases": len(fixture["cases"]), "wrong": wrong}, ensure_ascii=False))
sys.exit(1 if wrong else 0)
