"""🦉️ Independent oracle of the fixture update mode: the switch, the mismatch summary and the guard scan of test sources.

Python files are lexed with the standard `tokenize` module; scripts and Rust with a lexer written here apart from the TypeScript one.
Usage: `python3 -I 🐍️.py <policy.json> <corpus.json>` prints the corpus answers; `python3 -I 🐍️.py <policy.json> --tree <root>` prints the findings of a checkout.
@see ../🔣️.json
@see https://docs.python.org/3/library/tokenize.html
"""
import bisect
import hashlib
import io
import json
import os
import re
import sys
import tokenize

FLAGS = re.M | re.A
OPEN, CLOSE = "([{", ")]}"
RAW = re.compile(r"b?r(#*)\"")
CHAR = re.compile(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^\\'\n])'")


def mode(policy, environment):
    switch = policy["definitions"]["Switch"]["const"]
    return "update" if environment.get(switch["environment"]) == switch["enabled"] else "normal"


def lines_of(text):
    return 0 if text == "" else text.count("\n") + (0 if text.endswith("\n") else 1)


def mismatch(policy, path, expected, actual):
    limit = policy["definitions"]["Switch"]["const"]["excerptCharacters"]
    short = lambda value: hashlib.sha256(value.encode("utf-8")).hexdigest()[:12]
    cut = lambda value: value if len(value) <= limit else value[:limit] + "…"
    row = {"path": path, "kind": "missing" if expected is None else "changed", "expectedBytes": None if expected is None else len(expected.encode("utf-8")), "actualBytes": len(actual.encode("utf-8")), "expectedLines": None if expected is None else lines_of(expected), "actualLines": lines_of(actual), "expectedSha256": None if expected is None else short(expected), "actualSha256": short(actual), "line": None, "expectedLine": None, "actualLine": None}
    if expected is not None:
        left, right = expected.split("\n"), actual.split("\n")
        for index in range(max(len(left), len(right))):
            a = left[index] if index < len(left) else None
            b = right[index] if index < len(right) else None
            if a != b:
                row.update(line=index + 1, expectedLine=None if a is None else cut(a), actualLine=None if b is None else cut(b))
                break
    return row


def blank(text, start, end, out):
    for index in range(start, end):
        if text[index] != "\n":
            out[index] = " "


def lex_script(text):
    out, n = list(text), len(text)

    def code(i, until):
        depth, last = 0, ""
        while i < n:
            c = text[i]
            if c == "/" and text.startswith("//", i):
                j = text.find("\n", i)
                j = n if j < 0 else j
                blank(text, i, j, out)
                i = j
                continue
            if c == "/" and text.startswith("/*", i):
                j = text.find("*/", i + 2)
                j = n if j < 0 else j + 2
                blank(text, i, j, out)
                i = j
                continue
            if c in "'\"":
                j = i + 1
                while j < n and text[j] != c and text[j] != "\n":
                    j += 2 if text[j] == "\\" else 1
                j = min(j + 1, n)
                blank(text, i, j, out)
                i, last = j, "a"
                continue
            if c == "`":
                j = template(i + 1)
                blank(text, i, j, out)
                i, last = j, "a"
                continue
            if c == "/" and regex_start(i, last):
                j, klass = i + 1, False
                while j < n and text[j] != "\n":
                    if text[j] == "\\":
                        j += 2
                        continue
                    if text[j] == "[":
                        klass = True
                    elif text[j] == "]":
                        klass = False
                    elif text[j] == "/" and not klass:
                        break
                    j += 1
                j = min(j + 1, n)
                while j < n and (text[j].isalnum() or text[j] == "_"):
                    j += 1
                blank(text, i, j, out)
                i, last = j, "a"
                continue
            if c == "{":
                depth += 1
            elif c == "}":
                if depth == 0 and until:
                    return i + 1
                depth -= 1
            if not c.isspace():
                last = c if not (c.isalnum() or c in "_$") else word_end(i)
            i += 1
        return n

    def word_end(i):
        j = i
        while j >= 0 and (text[j].isalnum() or text[j] in "_$"):
            j -= 1
        return text[j + 1:i + 1]

    def regex_start(i, last):
        if text.startswith("//", i) or text.startswith("/*", i):
            return False
        if last == "":
            return True
        if len(last) == 1 and not (last.isalnum() or last in "_$"):
            return last in "(,=:[!&|?{};+-*%<>~^"
        return last in ("return", "typeof", "case", "in", "of", "new", "delete", "void", "throw", "yield", "await", "instanceof", "else", "do")

    def template(i):
        while i < n:
            if text[i] == "\\":
                i += 2
                continue
            if text[i] == "`":
                return i + 1
            if text.startswith("${", i):
                i = code(i + 2, True)
                continue
            i += 1
        return n

    code(0, False)
    return "".join(out)


def lex_rust(text):
    out, n, i = list(text), len(text), 0
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            blank(text, i, j, out)
            i = j
            continue
        if text.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            blank(text, i, j, out)
            i = j
            continue
        raw = RAW.match(text, i) if c in "br" else None
        if raw and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
            close = "\"" + raw.group(1)
            j = text.find(close, raw.end())
            j = n if j < 0 else j + len(close)
            blank(text, i, j, out)
            i = j
            continue
        if c == "\"" or (c == "b" and text.startswith("b\"", i) and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_"))):
            j = i + (2 if c == "b" else 1)
            while j < n and text[j] != "\"":
                j += 2 if text[j] == "\\" else 1
            j = min(j + 1, n)
            blank(text, i, j, out)
            i = j
            continue
        if c == "'":
            char = CHAR.match(text, i)
            if char:
                blank(text, i, char.end(), out)
                i = char.end()
                continue
        i += 1
    return "".join(out)


def lex_python(text):
    out = list(text)
    starts = [0]
    for line in text.split("\n"):
        starts.append(starts[-1] + len(line) + 1)
    offset = lambda position: starts[position[0] - 1] + position[1]
    try:
        for token in tokenize.generate_tokens(io.StringIO(text).readline):
            if token.type in (tokenize.STRING, tokenize.COMMENT):
                blank(text, offset(token.start), offset(token.end), out)
    except (tokenize.TokenError, IndentationError, SyntaxError):
        pass
    return "".join(out)


LEXERS = {"script": lex_script, "rust": lex_rust, "python": lex_python}


def matching(blanked, i):
    depth, n = 0, len(blanked)
    while i < n:
        c = blanked[i]
        if c in OPEN:
            depth += 1
        elif c in CLOSE:
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return n - 1


def arguments(blanked, text, open_index):
    end = matching(blanked, open_index)
    parts, depth, start = [], 0, open_index + 1
    for i in range(open_index + 1, end):
        c = blanked[i]
        if c in OPEN:
            depth += 1
        elif c in CLOSE:
            depth -= 1
        elif c == "," and depth == 0:
            parts.append((start, i))
            start = i + 1
    parts.append((start, end))
    return [(a, b) for a, b in parts if text[a:b].strip()]


def receiver(blanked, dot):
    i = dot - 1
    while i >= 0 and blanked[i] in " \t":
        i -= 1
    end = i + 1
    while i >= 0:
        c = blanked[i]
        if c in CLOSE:
            depth = 0
            while i >= 0:
                if blanked[i] in CLOSE:
                    depth += 1
                elif blanked[i] in OPEN:
                    depth -= 1
                    if depth == 0:
                        break
                i -= 1
            i -= 1
            continue
        if c.isalnum() or c in "_.":
            i -= 1
            continue
        break
    return i + 1, end


def statement_end(language, blanked, i):
    depth, n = 0, len(blanked)
    while i < n:
        c = blanked[i]
        if c in OPEN:
            depth += 1
        elif c in CLOSE:
            if depth == 0:
                return i
            depth -= 1
        elif depth == 0 and (c == ";" or (language != "rust" and c == "\n") or (language == "script" and c == ",")):
            return i
        i += 1
    return n


def function_body(language, blanked, i):
    if language == "python":
        line_start = blanked.rfind("\n", 0, i) + 1
        indent = len(blanked[line_start:i]) - len(blanked[line_start:i].lstrip(" \t"))
        head = blanked.find("\n", i)
        if head < 0:
            return len(blanked), len(blanked)
        j = head
        while j >= 0 and j + 1 < len(blanked):
            following = blanked.find("\n", j + 1)
            line = blanked[j + 1:following if following >= 0 else len(blanked)]
            if line.strip() and len(line) - len(line.lstrip(" \t")) <= indent:
                return head, j
            j = following
        return head, len(blanked)
    close = matching(blanked, blanked.index("(", i))
    j = close + 1
    while j < len(blanked) and blanked[j] not in "{;":
        j += 1
    if j >= len(blanked) or blanked[j] == ";":
        return j, j
    return j + 1, matching(blanked, j)


IDENTIFIER = re.compile(r"(?<![\w$.])[A-Za-z_$][\w$]*", FLAGS)
RETURN = re.compile(r"(?<![\w$.])return\b", FLAGS)
ARROW = re.compile(r"\s*(?:async\s+)?(?:\([^()]*\)|[A-Za-z_$][\w$]*)\s*(?::[^=;]*)?=>\s*\{", FLAGS)


def values(language, blanked, start, end):
    spans = [(m.end(), min(statement_end(language, blanked, m.end()), end)) for m in RETURN.finditer(blanked, start, end)]
    if language == "rust":
        depth, last = 0, start - 1
        for index in range(start, end):
            c = blanked[index]
            if c in OPEN:
                depth += 1
            elif c in CLOSE:
                depth -= 1
                if depth == 0 and c == "}":
                    last = index
            elif c == ";" and depth == 0:
                last = index
        if blanked[last + 1:end].strip():
            spans.append((last + 1, end))
    return spans


def binding_values(language, blanked, start, end):
    arrow = ARROW.match(blanked, start) if language == "script" else None
    if arrow and arrow.end() <= end:
        brace = arrow.end() - 1
        return values(language, blanked, brace + 1, matching(blanked, brace))
    return [(start, end)]


def scan(policy, path, text):
    guard = policy["definitions"]["Guard"]["const"]
    switch = policy["definitions"]["Switch"]["const"]
    language = next((name for name, rules in guard["languages"].items() if any(path.endswith(ext) for ext in rules["extensions"])), None)
    if language is None:
        return []
    rules = guard["languages"][language]
    if not any(re.search(w["call"], text, FLAGS) for w in rules["writes"]) and not any(re.search(p, text, FLAGS) for p in rules["switches"]) and not any(flag in text for flag in guard["flags"]):
        return []
    for rewrite in rules["rewrites"]:
        text = re.sub(rewrite["pattern"], lambda _: rewrite["token"], text, flags=FLAGS)
    blanked = LEXERS[language](text)
    anchors = [re.compile(p, FLAGS) for p in rules["anchors"]]
    temporary = [re.compile(p, FLAGS) for p in rules["temporary"]]
    contents = [re.compile(p, FLAGS) for p in rules["contents"]]
    bindings = {}
    depths, depth = [], 0
    for c in blanked:
        depths.append(depth)
        depth += 1 if c in OPEN else -1 if c in CLOSE else 0
    local = lambda at, group: group if rules["localValues"] or depths[at] == 0 else []

    def block_end(at):
        for index in range(at, len(blanked)):
            if depths[index] < depths[at]:
                return index
        return len(blanked)

    following = re.compile(rules["declarators"], FLAGS) if rules["declarators"] else None
    for pattern in rules["bindings"]:
        for match in re.finditer(pattern, blanked, FLAGS):
            name, at, start = match.group(1), match.start(), match.end()
            while True:
                end = statement_end(language, blanked, start)
                bindings.setdefault(name, []).append((at, local(at, binding_values(language, blanked, start, end)), block_end(at)))
                chained = following.match(blanked, end + 1) if following and end < len(blanked) and blanked[end] == "," else None
                if chained is None:
                    break
                name, at, start = chained.group(1), chained.start(), chained.end()
    for pattern in rules["functions"]:
        for match in re.finditer(pattern, blanked, FLAGS):
            bindings.setdefault(match.group(1), []).append((match.start(), local(match.start(), values(language, blanked, *function_body(language, blanked, match.start()))), block_end(match.start())))
    for declaration in rules["declarations"]:
        names = re.compile(declaration["names"], FLAGS)
        for match in re.finditer(declaration["pattern"], blanked, FLAGS):
            scope = {"block": lambda: block_end(match.start()), "statement": lambda: statement_end(language, blanked, match.end()), "body": lambda: function_body(language, blanked, match.start())[1]}[declaration["scope"]]()
            for name in names.finditer(match.group(1)):
                bindings.setdefault(name.group(1) if names.groups else name.group(0), []).append((match.start(), [], scope))
    for rows in bindings.values():
        rows.sort(key=lambda row: row[0])
    memo = {}

    def resolve(name, at):
        rows = bindings[name]
        visible = [row for row in rows if row[0] < at <= row[2]]
        later = [row for row in rows if row[0] >= at]
        return visible[-1] if visible else later[0] if later else None

    def bound(row):
        if row is None:
            return False
        key = id(row)
        if key not in memo:
            memo[key] = False
            memo[key] = bool(row[1]) and all(anchored(a, b, True) for a, b in row[1])
        return memo[key]

    def anchored(start, end, data):
        code, raw = blanked[start:end], text[start:end]
        if any(p.search(raw) for p in temporary) or (data and any(p.search(raw) for p in contents)):
            return False
        if any(p.search(code) for p in anchors):
            return True
        return any(bound(resolve(m.group(0), start)) for m in IDENTIFIER.finditer(code) if m.group(0) in bindings)

    breaks = [m.start() for m in re.finditer("\n", text)]
    line = lambda index: bisect.bisect_left(breaks, index) + 1
    findings = []
    for write in rules["writes"]:
        for match in re.finditer(write["call"], blanked, FLAGS):
            if write["target"] == -1:
                start, end = receiver(blanked, match.start())
            else:
                parts = arguments(blanked, text, match.end() - 1)
                if len(parts) <= write["target"]:
                    continue
                if "mode" in write and (len(parts) <= write["mode"] or not re.search(r"[wax+]", text[parts[write["mode"]][0]:parts[write["mode"]][1]].strip().strip("\"'rbRB"))):
                    continue
                start, end = parts[write["target"]]
            if anchored(start, end, False):
                findings.append({"path": path, "line": line(match.start()), "kind": "write", "detail": re.sub(r"\s+", "", match.group(0)).rstrip("(")})
    name_rule = re.compile(guard["switchName"], FLAGS)
    for pattern in rules["switches"]:
        for match in re.finditer(pattern, text, FLAGS):
            name = next(g for g in match.groups() if g)
            if name != switch["environment"] and name_rule.search(name):
                findings.append({"path": path, "line": line(match.start()), "kind": "switch", "detail": name})
    if any(row["kind"] == "write" for row in findings) and re.search(rules["arguments"], blanked, FLAGS):
        for flag in guard["flags"]:
            for match in re.finditer("[\"']" + re.escape(flag) + "[\"']", text, FLAGS):
                findings.append({"path": path, "line": line(match.start()), "kind": "switch", "detail": flag})
    return sorted(findings, key=lambda row: (row["line"], row["kind"], row["detail"]))


def is_test(guard, rel):
    parts = rel.split("/")
    return any(part in guard["testSegments"] for part in parts[:-1]) or re.search(guard["testNames"], parts[-1]) is not None


def tree(policy, root):
    guard = policy["definitions"]["Guard"]["const"]
    findings = []
    for top in guard["roots"]:
        for directory, folders, files in os.walk(os.path.join(root, top)):
            folders[:] = sorted(f for f in folders if f not in guard["excludedSegments"])
            for name in sorted(files):
                full = os.path.join(directory, name)
                rel = os.path.relpath(full, root).replace(os.sep, "/")
                if rel in guard["sanctioned"] or not is_test(guard, rel) or os.path.islink(full) or os.path.getsize(full) > guard["maximumBytes"]:
                    continue
                if not any(rel.endswith(ext) for rules in guard["languages"].values() for ext in rules["extensions"]):
                    continue
                try:
                    text = open(full, encoding="utf-8", newline="").read()
                except (UnicodeDecodeError, OSError):
                    continue
                findings.extend(scan(policy, rel, text))
    return sorted(findings, key=lambda row: (row["path"].encode("utf-8"), row["line"], row["kind"], row["detail"]))


def main():
    policy = json.load(open(sys.argv[1], encoding="utf-8"))
    if sys.argv[2] == "--tree":
        print(json.dumps(tree(policy, sys.argv[3]), ensure_ascii=False))
        return
    corpus = json.load(open(sys.argv[2], encoding="utf-8"))
    print(json.dumps({
        "switches": [mode(policy, row["environment"]) for row in corpus["switches"]],
        "mismatches": [mismatch(policy, row["path"], row["expected"], row["actual"]) for row in corpus["mismatches"]],
        "scans": [scan(policy, row["path"], row["text"]) for row in corpus["scans"]],
        "tests": [is_test(policy["definitions"]["Guard"]["const"], row["path"]) for row in corpus["tests"]],
    }, ensure_ascii=False))


main()
