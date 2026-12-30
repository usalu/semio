"""🇩🇪️ Writes the decimal comma into the German format strings of one norm: `{x:.2}` becomes `german_number(format_args!("{x:.2}"))`.

`python3 -I german-decimals.py <norm> [--apply]` from the repository root, e.g. `en1995`; run it until it converts 0 calls (nested calls take a second pass). Without --apply nothing is written. Every place with a decimal
format that is left alone is listed, as are test and fixture lines that still hold a German number with a point.
"""
import os, re, sys

ROOT = os.getcwd()
HELPER = "semio_s_plugin_norm_compliance::german_number"
SIDES = {}
STRING = re.compile(r'//[^\n]*|/\*.*?\*/|b?r(#*)"(?:.*?)"\1|"(?:\\.|[^"\\])*"|\'(?:\\[^\']+|[^\\\'\n])\'', re.S)
HOLE = re.compile(r"\{\{|\}\}|\{([A-Za-z_0-9]*)(?::([^{}]*))?\}")
DECIMAL = re.compile(r"\.(?:\d*[1-9]\d*|\*|\w+\$)")
GERMAN = re.compile(r"[äöüÄÖÜß]|\b(?:der|das|den|dem|ein|eine|und|mit|bei|nicht|von|vom|je|oder|für|nach|über|unter|zur|zum|ist|sind|Nachweis\w*|Ausnutzung|Lasten|Breite|Dicke|Wert|Stab|Anzahl|Abstand|Teil|Tragfähigkeit|Personen|Bemessung\w*|Durchbiegung|Spannung|Feuer|Schnee)\b")
NUMBER = re.compile(r"(?<![\w.])(\d+)\.(\d+)(?![\w.])")
CLAUSE = re.compile(r"(?:EN|DIN|ISO|VDI|§|Abschnitt|Gl\.|Gleichung|Tabelle|Table|Bild|Anhang|Kapitel|Teil|Formel|clause|\()\s*$")


def masked(source):
    """🫥️ `source` with the inside of strings and comments blanked, so brackets and commas in them do not count."""
    return STRING.sub(lambda m: ('"' + "_" * (len(m.group(0)) - 2) + '"') if m.group(0)[0] in "\"'br" else " " * len(m.group(0)), source)


def groups(flat):
    """🌳️ Every bracket pair with the top-level comma spans inside it."""
    stack, found = [], []
    for i, c in enumerate(flat):
        if c in "([{":
            stack.append((i, []))
        elif c in ")]}" and stack:
            start, commas = stack.pop()
            cuts = [start] + commas + [i]
            found.append((start, i, [(a + 1, b) for a, b in zip(cuts, cuts[1:])]))
        elif c == "," and stack:
            stack[-1][1].append(i)
    return found


def literal(text):
    """🔤️ The first string literal of an expression, without its quotes."""
    found = re.search(r'"((?:\\.|[^"\\])*)"', text)
    return found.group(1) if found else None


def decimals(text):
    """🔢️ The number of decimal holes of a format string."""
    return sum(1 for m in HOLE.finditer(text or "") if m.group(2) and DECIMAL.search(m.group(2)))


def plain(text):
    """🔢️ The number of holes without a format spec."""
    return sum(1 for m in HOLE.finditer(text or "") if m.group(0) not in ("{{", "}}") and not m.group(2))


def kind(expression, before):
    """🔬️ 'float' or 'other' where the source of the enclosing function makes it certain, else None."""
    e = expression.strip().lstrip("&*")
    if HELPER in e or e.startswith('"') or re.search(r"(\.len\(\)|\.count\(\)|\bas\s+(?:usize|[ui]\d+)|\.(?:de|en|id|label_de|label_en)|_(?:de|en|id)|\.to_string\(\)|\.join\([^)]*\))$", e):
        return "other"
    if re.search(r"\bas\s+f(?:32|64)$", e) or re.fullmatch(r"[\w.\[\]]+(?:\(\))?\s*[*/]\s*\d[\d_]*(?:\.\d+|(?:\.\d+)?e-?\d+)", e):
        return "float"
    if re.fullmatch(r"\w+", e):
        typed = re.findall(rf"\b{e}\s*:\s*&?(?:'\w+\s+)?(\w+)\b", before)
        if typed:
            return "float" if typed[-1] in ("f64", "f32") else "other" if re.fullmatch(r"str|String|usize|[ui]\d+|bool|char", typed[-1]) else None
        if re.search(rf"\blet\s+(?:mut\s+)?{e}\s*=[^;{{}}]*\bas\s+f(?:32|64)\s*;", before):
            return "float"
    return None


def side(source, found, at):
    """⚖️ 'de', 'en' or None: which language the format! call starting at `at` is written in."""
    before = source[max(0, at - 90):at]
    bound = re.search(r"\blet\s+(?:mut\s+)?(?:\w+_)?(en|de)\b\s*(?::[^=;]*)?=[^;]*$", source[max(0, at - 160):at])
    if bound:
        return bound.group(1)
    if re.search(r"(?:\b\w*_de|\bde)\s*(?::\s*\w+\s*)?(?:=|:|\.push_str\()\s*&?\s*$", before) or re.search(r"(?:Locale|Lang)::De\s*(?:=>|\{?\s*=>)\s*\{?\s*&?\s*$", before) or re.search(r"\bif\s+(?:de|german)\s*\{\s*&?\s*$", before) or re.search(r"\bif\s+(?:en|english)\s*\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\}\s*else\s*\{\s*&?\s*$", before):
        return "de"
    if re.search(r"(?:\b\w*_en|\ben)\s*(?:=|:|\.push_str\()\s*&?\s*$", before) or re.search(r"(?:Locale|Lang)::En\s*=>\s*\{?\s*&?\s*$", before) or re.search(r"\bif\s+(?:en|english)\s*\{\s*&?\s*$", before):
        return "en"
    for start, end, parts in sorted((g for g in found if g[0] < at < g[1]), key=lambda g: g[1] - g[0])[:3]:
        parts = [p for p in parts if source[p[0]:p[1]].strip()]
        own = next((k for k, (a, b) in enumerate(parts) if a <= at < b), None)
        called = re.search(r"((?:\w+::)*\w+)\s*$", source[max(0, start - 80):start])
        name = called.group(1) if called and source[start] == "(" else None
        if name:
            sides = SIDES.get("::".join(name.split("::")[-2:])) or SIDES.get(name.split("::")[-1])
            if sides and own in sides:
                return "de" if own == sides[1] else "en"
        elif source[start] == "(" and own is not None and len(parts) == 2:
            if re.search(r"(?i)\b\w*(?:german|comma|de_num|num_de)\w*\(", source[parts[1][0]:parts[1][1]]):
                return "de" if own else "en"
            a, b = (literal(source[x:y]) for x, y in parts)
            if a is not None and b is not None and GERMAN.search(b) and not GERMAN.search(a):
                return "de" if own else "en"
    return None


def signatures():
    """🪪️ Every callee whose parameters are known to be English and German, with their positions."""
    found = {"LocalizedCopy::new": (0, 1), "World3dText::new": (0, 1), "loc": (0, 1), "copy": (0, 1)}
    for d, ds, fs in os.walk(os.path.join(ROOT, "✏️s/🔌️plugins/📕️norm")):
        ds[:] = [x for x in ds if x not in ("node_modules", "target", "🗑️generated")]
        for f in fs:
            if not f.endswith(".rs"):
                continue
            for m in re.finditer(r"\bfn (\w+)(?:<[^>(]*>)?\(([^()]*)\)", open(os.path.join(d, f), encoding="utf-8").read()):
                names = [part.split(":")[0].strip() for part in m.group(2).split(",") if ":" in part]
                if "self" in m.group(2).split(",")[0] and names and names[0].endswith("self"):
                    names = names[1:]
                en = [k for k, n in enumerate(names) if n == "en" or n.endswith("_en")]
                de = [k for k, n in enumerate(names) if n == "de" or n.endswith("_de")]
                if len(en) == 1 and len(de) == 1:
                    found.setdefault(m.group(1), (en[0], de[0]))
    return found


def arguments(flat, source, found, open_at):
    """📥️ The end of the macro call and the texts of its arguments."""
    start, end, parts = next(g for g in found if g[0] == open_at)
    return end, [source[a:b].strip() for a, b in parts if source[a:b].strip()]


def converted(args, before, doubts):
    """🔁️ The call with every decimal and certain float hole written through the helper and a semicolon between two numbers, or the reason it stays."""
    text = args[0]
    if not text.startswith('"'):
        return None, "format string is not a plain literal"
    body = text[1:-1]
    rest = args[1:]
    named = [a for a in rest if re.match(r"[A-Za-z_]\w*\s*=[^=]", a)]
    positional = [a for a in rest if a not in named]
    out, last, taken, result, numbers = [], 0, 0, list(positional), []
    for m in HOLE.finditer(body):
        if m.group(0) in ("{{", "}}"):
            continue
        name, spec = m.group(1), m.group(2)
        here = taken
        if not name:
            taken += 1
        if not spec:
            expression = name or (result[here] if here < len(result) else "")
            certain = kind(expression, before)
            if HELPER in expression:
                numbers.append((m.start(), m.end()))
            elif certain is None:
                doubts.append(f"plain hole {m.group(0)} of {expression[:60]!r}")
            if certain != "float":
                continue
        elif not DECIMAL.search(spec):
            continue
        spec = spec or ""
        if "*" in spec or "$" in spec or name.isdigit() or any(a.split("=")[0].strip() == name for a in named):
            return None, f"hole {m.group(0)} needs a hand"
        hole = f"{name}:{spec}" if spec else name
        numbers.append((m.start(), m.end()))
        if name:
            result.insert(here, f'{HELPER}(format_args!("{{{hole}}}"))')
            taken += 1
        else:
            if here >= len(result):
                return None, "arguments do not match the holes"
            result[here] = f'{HELPER}(format_args!("{{{':' + spec if spec else ''}}}", {result[here]}))'
        out.append(body[last:m.start()] + "{}")
        last = m.end()
    new = "".join(out) + body[last:]
    pairs = [(a[1], b[0]) for a, b in zip(numbers, numbers[1:]) if body[a[1]:b[0]] == ", "]
    holes = [m for m in HOLE.finditer(new) if m.group(0) not in ("{{", "}}")]
    for x, y in reversed(list(zip(holes, holes[1:]))):
        k = holes.index(x)
        if pairs and new[x.end():y.start()] == ", " and k < len(result) and HELPER in result[k] and HELPER in result[k + 1]:
            new = new[:x.end()] + "; " + new[y.start():]
    if new == body:
        return text and ("format!(" + ", ".join(args) + ")"), None
    if new == "{}" and len(result) == 1 and not named:
        return result[0], None
    return "format!(" + ", ".join([f'"{new}"'] + result + named) + ")", None


def rust(path, left):
    """✍️ The new source of one file and the number of calls converted."""
    source = open(path, encoding="utf-8").read()
    flat = masked(source)
    found = groups(flat)
    edits = []
    for m in re.finditer(r"\b(\w+)!\s*[(\[]", flat):
        open_at = m.end() - 1
        end, args = arguments(flat, source, found, open_at)
        at = m.start()
        index = 1 if m.group(1) in ("write", "writeln") else 0
        if m.group(1) == "format_args" or len(args) <= index or not (decimals(literal(args[index])) or plain(literal(args[index]))):
            continue
        line = source.count("\n", 0, at) + 1
        language = side(source, found, at)
        if language is None and GERMAN.search(literal(args[index]) or ""):
            language = "de"
        explicit = decimals(literal(args[index]))
        if language == "en" or not explicit and language is None:
            continue
        where = f"{os.path.relpath(path, ROOT).split('✳️any/')[-1]}:{line}"
        if language is None or m.group(1) != "format":
            left.append(f"{where} {'no language seen' if language is None else m.group(1) + '!'}: {(literal(args[index]) or '')[:90]}")
            continue
        doubts = []
        new, reason = converted(args, source[source.rfind("fn ", 0, at):at], doubts)
        left.extend(f"{where} {doubt}: {args[0][:70]}" for doubt in doubts)
        if re.search(r"\}, \{", literal(args[0]) or "") or re.search(r'\.join\(", "\)', " ".join(args)):
            left.append(f"{where} numbers listed with a comma need a semicolon if both are numbers: {args[0][:70]}")
        if new is None:
            left.append(f"{where} {reason}: {args[0][:90]}")
            continue
        if new == "format!(" + ", ".join(args) + ")":
            continue
        edits.append((at, end + 1, new))
    kept, edge = [], len(source) + 1
    for a, b, new in sorted(edits, reverse=True):
        if b <= edge:
            kept.append((a, b, new))
            edge = a
        else:
            left.append(f"{os.path.relpath(path, ROOT).split('✳️any/')[-1]}: nested format! near offset {a}")
    for a, b, new in kept:
        source = source[:a] + new + source[b:]
    return source, len(kept)


def comma(text):
    """🔟️ A German sentence with the decimal comma; clause numbers and names stay."""
    return NUMBER.sub(lambda m: m.group(0) if CLAUSE.search(text[:m.start()]) else f"{m.group(1)},{m.group(2)}", text)


def audit(folder):
    """🕵️ Every converted call that is not known to be German."""
    for d, ds, fs in os.walk(folder):
        ds[:] = [x for x in ds if x not in ("node_modules", "target", "🗑️generated", "🧪️tests", "🔮️oracles")]
        for f in fs:
            if not f.endswith(".rs"):
                continue
            path = os.path.join(d, f)
            source = open(path, encoding="utf-8").read()
            flat = masked(source)
            found = groups(flat)
            for m in re.finditer(r"\b(format|write|writeln)!\s*\(", flat):
                end, args = arguments(flat, source, found, m.end() - 1)
                if HELPER not in source[m.start():end] or side(source, found, m.start()) == "de":
                    continue
                text = literal(args[0]) or ""
                if side(source, found, m.start()) is None and GERMAN.search(text):
                    continue
                print(f"  audit {os.path.relpath(path, folder).split('✳️any/')[-1]}:{source.count(chr(10), 0, m.start()) + 1} {side(source, found, m.start()) or 'side unknown'}: {text[:90]}")


def main():
    norm, apply = sys.argv[1], "--apply" in sys.argv
    home = os.path.join(ROOT, "✏️s/🔌️plugins/📕️norm/🗿️artifacts")
    folder = os.path.join(home, next(n for n in os.listdir(home) if n.endswith(norm)))
    if "--audit" in sys.argv:
        return audit(folder)
    left, expected, total, files = [], [], 0, []
    for d, ds, fs in os.walk(folder):
        ds[:] = [x for x in ds if x not in ("node_modules", "target", "🗑️generated", "🔮️oracles")]
        for f in fs:
            path = os.path.join(d, f)
            test = "/🧪️tests" in path
            if f.endswith(".rs") and not test:
                new, count = rust(path, left)
                if count:
                    total += count
                    files.append(os.path.relpath(path, folder))
                    if apply:
                        open(path, "w", encoding="utf-8").write(new)
            elif test and f.endswith((".rs", ".json", ".feature", ".py", ".ts")):
                for n, line in enumerate(open(path, encoding="utf-8"), 1):
                    for text in re.findall(r'"((?:\\.|[^"\\])*)"', line):
                        if GERMAN.search(text) and comma(text) != text:
                            expected.append(f"{os.path.relpath(path, folder).split('✳️any/')[-1]}:{n} {text[:100]}")
    print(f"{'converted' if apply else 'would convert'} {total} calls in {len(files)} files")
    for f in files:
        print("  file", f.split("✳️any/")[-1])
    print(f"left alone: {len(left)}")
    for line in left:
        print("  left", line)
    print(f"test and fixture texts with a German point: {len(expected)}")
    for line in expected:
        print("  test", line)


SIDES.update(signatures())
main()
