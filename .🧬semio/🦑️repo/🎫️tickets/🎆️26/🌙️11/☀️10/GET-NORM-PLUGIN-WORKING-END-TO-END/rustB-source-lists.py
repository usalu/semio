"""🔎️ Replays, without cargo, the tests that hold lists about the source text of checks (EN 1990, EN 1991, EN 1992) against live."""
import glob, json, os, re

N = "✏️s/🔌️plugins/📕️norm/"
NDP = {e["id"]: e["recommended"] for e in json.load(open(N + "⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json", encoding="utf-8"))["entries"]}


def read(path):
    return open(path, encoding="utf-8").read()


def family(norm):
    return glob.glob(N + "🗿️artifacts/*" + norm + "/*/*/*/*/")[0]


def number(word):
    try:
        return float(word)
    except ValueError:
        return None


def words(text):
    return re.split(r"[^\w.]+", text)


def en1990():
    path = family("en1990") + "🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/"
    test = read(path + "🦀️.rs")
    block = test[test.index("fn no_check_holds_a_number_of_the_coded_tables"):]
    files = {name: os.path.normpath(path + file) for name, file in re.findall(r'let (\w+) = include_str!\("([^"]+)"\)', block[:block.index("for (source")])}
    rows = re.findall(r'\((\w+), "(\w+)", &\[([^\]]*)\], (true|false)\)', block[:block.index("for (source")])
    faults = []
    for source, function, prefixes, texts in rows:
        text = read(files[source])
        start = text.find(f"fn {function}(")
        if start < 0:
            faults.append(f"no function {function} in {files[source]}")
            continue
        body = text[start:start + text[start:].index("\n}\n")]
        held = {number(w.rstrip(".")) for w in words(" ".join(p for i, p in enumerate(body.split('"')) if texts == "true" or i % 2 == 0))}
        for key, value in NDP.items():
            if key.startswith(tuple(re.findall(r'"([^"]+)"', prefixes))) and value in held:
                faults.append(f"{function} holds {value} of {key}")
    return len(rows), faults


def en1991():
    path = family("en1991") + "🧬️schema/💡️inferences/🧪️tests/🔬️completion/"
    test = read(path + "🦀️.rs")
    block = test[test.index("fn limits_of_the_models_are_read_from_the_registry"):]
    block = block[:block.index("for (source, function, ids)")]
    files = dict(re.findall(r'const (\w+): &str = include_str!\("([^"]+)"\)', block))
    lists = {name: re.findall(r'"([^"]+)"', ids) for name, ids in re.findall(r"let (\w+) = \[([^\]]*)\];", block)}
    for names, a, b in re.findall(r"let \((\w+, \w+)\) = \(\[([^\]]*)\], \[([^\]]*)\]\);", block):
        lists.update(zip(names.split(", "), (re.findall(r'"([^"]+)"', a), re.findall(r'"([^"]+)"', b))))
    rows = re.findall(r'\((include_str!\("[^"]+"\)|[A-Z]+), "(\w+)", (&\[[^\]]*\]|&\w+)\)', block)
    faults = []
    for source, function, ids in rows:
        file = os.path.normpath(path + (re.search(r'"([^"]+)"', source)[1] if "include" in source else files[source]))
        text = read(file)
        start = text.find(f"fn {function}(")
        if start < 0:
            faults.append(f"no function {function} in {file}")
            continue
        body = text[start:]
        body = body[:min([body.find(m) for m in ("\n\n", "\n    ///", "\n///") if m in body] or [len(body)])]
        held = {number(w.removesuffix("_f64").replace("_", "")) for w in words(" ".join(body.split('"')[::2])) if w[:1].isdigit()}
        for key in re.findall(r'"([^"]+)"', ids) if ids.startswith("&[") else lists[ids[1:]]:
            if NDP["ndp.en1991." + key] in held:
                faults.append(f"{function} names the number of {key}")
    return len(rows), faults


def en1992():
    test = read(family("en1992") + "🧬️schema/🧪️tests/⚖️compliance/🦀️.rs")
    block = test[test.index("const REGISTRY_LIMITS"):]
    rows = re.findall(r'\("([^"]+)", "(\w+)", "(ndp\.[^"]+)", "([^"]+)"\)', block[:block.index("\n];")])
    faults = []
    for file, function, row, literal in rows:
        path = family("en1992") + f"🧬️schema/💡️inferences/⚖️checks/{file}/🦀️.rs"
        text = read(path)
        start = text.find(f"fn {function}(")
        if start < 0:
            faults.append(f"no function {function} in {file}")
            continue
        line = text[text.rfind("\n", 0, start) + 1:start]
        body = text[start:text.index("\n" + line[:len(line) - len(line.lstrip())] + "}", start)]
        if f'"{row}"' not in body:
            faults.append(f"{file} {function} does not read {row}")
        if re.search(rf"(?<![\d.]){re.escape(literal)}(?!\d)", body):
            faults.append(f"{file} {function} still carries {literal} of {row}")
    return len(rows), faults


for norm in (en1990, en1991, en1992):
    count, faults = norm()
    print(norm.__name__, "rows", count, "faults", len(faults), *faults, sep="\n  ")
