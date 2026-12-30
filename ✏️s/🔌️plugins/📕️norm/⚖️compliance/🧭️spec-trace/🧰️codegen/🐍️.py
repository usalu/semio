# 🧭️ Spec-trace twin generator and verifier. `python -I 🐍️.py` validates every artifact `🧭️spec-trace/🔣️.json` against the shared schema (third-party `jsonschema`), checks spec order, completeness and that every check fragment occurs in the artifact sources, and fails when a `🦀️.rs` twin is stale; `--write` regenerates the twins. It also counts the check ids of the sources that no row names (`unnamed`), those whose family is a variable (`open`) and those about the input itself (`input`); `--unnamed` lists them. `inputChecks` of a trace accounts for checks that judge only the input, an entry without a check fails; `"complete": true` makes every unnamed check fail. `--only=<norm>` (repeatable) limits the run, `--write` included. `loose` counts row fragments that match several check families, a warning only. Inline test modules are cut out, and a slot fed by a `for` loop over a literal list is read as its values.
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
NORM = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
ART = os.path.join(NORM, "🗿️artifacts")
SCHEMA = os.path.join(HERE, "..", "🧬️schema", "🔣️.json")
ANY = "🏅️standards/🔖️1/🪆️subsets/✳️any"
FOLDERS = {"en1990": "⚖️en1990", "en1991": "🏋️en1991", "en1992": "🏛️en1992", "en1993": "🔩️en1993", "en1994": "🧩️en1994", "en1995": "🪵️en1995", "en1996": "🪨️en1996", "en1997": "🌍️en1997", "en1998": "🫨️en1998", "en1999": "🪶️en1999", "din4108": "🧱️din4108", "din16798": "🌬️din16798", "din18599": "⚡️din18599", "iso16757": "📇️iso16757", "vdi3805": "🏭️vdi3805"}
SKIP = re.compile(r"🧬️mutations|/target/|🧪️tests|/tests/|🔮️|🧫️|🧰️|🥒️|(^|/)(🎬️[^/]*|✏️editor|👁️viewer|🚪️io|🖼️assets|📚️examples|🏷️field-meta|🌱️demo|🧭️spec-trace)/")
ENTRY = re.compile(r'(?:\bEntry\s*\{\s*id:|\bentry_of\(|\bentry\()\s*"([A-Za-z][A-Za-z0-9]*-[A-Za-z0-9.]+)"')
LITERAL = re.compile(r'"((?:[^"\\\n]|\\.)*)"')
ENTRY_SHAPE = re.compile(r"[a-z]{1,4}-\d+[a-z]?")
SLOT = re.compile(r"\{[^{}]*\}")
OPAQUE = re.compile(r"""//[^\n]*|/\*.*?\*/|\bb?r(#*)".*?"\1|"(?:[^"\\]|\\.)*"|'(?:[^'\\\n]|\\[^\n][^'\n]*)'""", re.S)
LOOP = re.compile(r"\bfor\s+([^{};<]+?)\s+in\s+")
LIST = re.compile(r"&?(?:\[|([A-Z][A-Z0-9_]*)\b)")
AFTER_LIST = re.compile(r"(?:\s*\.(?:iter|into_iter)\(\))?\s*\{")
INLINE_TESTS = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([a-z]+\))?\s+)?mod\s+\w+\s*\{")
DOCUMENT_KINDS = {"diff", "document", "op", "pack", "spr"}
INPUT_FAMILIES = {"cancelled", "empty", "input", "integrity", "link", "na", "none"}


def trace_dir(code):
    return os.path.join(ART, FOLDERS[code], ANY, "🧭️spec-trace")


def lit(text):
    return json.dumps(text, ensure_ascii=False)


def text_rust(t):
    return f"SpecText::new({lit(t['en'])}, {lit(t['de'])})"


def realisation_rust(r):
    k = r["kind"]
    if k == "check":
        return "Realisation::Check(&[" + ", ".join(lit(c) for c in r["checks"]) + "])"
    if k == "data":
        return "Realisation::Data(" + lit(r["path"]) + ")"
    if k == "design-case":
        return "Realisation::DesignCase(" + lit(r["entry"]) + ")"
    if k == "out-of-scope":
        return "Realisation::OutOfScope { edition: " + lit(r["edition"]) + ", source: " + lit(r["source"]) + ", reason: " + text_rust(r["reason"]) + " }"
    if k == "not-modelled":
        return "Realisation::NotModelled(" + text_rust(r["reason"]) + ")"
    raise ValueError(f"Unknown realisation kind: {k}")


def trace_sections(doc):
    declared = set(doc["specIds"])
    section_ids = set()
    covered = set()
    for section in doc["sections"]:
        key = section["id"]
        if key in section_ids:
            raise ValueError(f"{doc['code']}: repeated section {key}")
        section_ids.add(key)
        members = set(section["specIds"])
        if members - declared:
            raise ValueError(f"{doc['code']}: section {key} has unknown rows {sorted(members - declared)}")
        if len(members) != len(section["specIds"]):
            raise ValueError(f"{doc['code']}: section {key} repeats a row")
        if section["title"]["en"] == section["title"]["de"]:
            raise ValueError(f"{doc['code']}: section {key} has identical language titles")
        covered.update(members)
    if covered != declared:
        raise ValueError(f"{doc['code']}: sections omit {sorted(declared - covered)}")
    return doc["sections"]


def render_rust(doc):
    out = [
        "//! 🧭️ Generated from `🔣️.json` by `⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py`: edit the JSON, never this file. See [`semio_s_plugin_norm_compliance::spec_trace`].",
        "",
        "use semio_s_plugin_norm_compliance::spec_trace::{Realisation, SpecText, SpecTrace, SpecTraceSection, SpecTraceTable};",
        "",
        f"/// 🧭️ Traceability of the {doc['standard']} target spec: {len(doc['items'])} ids, each with its clause, entity and realisation.",
        f"pub const TABLE: SpecTraceTable = SpecTraceTable {{ code: {lit(doc['code'])}, standard: {lit(doc['standard'])}, spec: {lit(doc['spec'])}, spec_ids: SPEC_IDS, items: ITEMS }};",
        "",
        "const SPEC_IDS: &[&str] = &[" + ", ".join(lit(i) for i in doc["specIds"]) + "];",
        "",
        "const ITEMS: &[SpecTrace] = &[",
    ]
    for it in doc["items"]:
        out.append(f"    SpecTrace::new({lit(it['id'])}, {lit(it['clause'])}, {lit(it['entity'])}, {realisation_rust(it['realisation'])}, {text_rust(it['description'])}),")
    out.extend(["];", "", "/// 📑️ Ordered overview sections and their associated trace rows.", "pub const SECTIONS: &[SpecTraceSection] = &["])
    index = {item["id"]: i for i, item in enumerate(doc["items"])}
    for section in trace_sections(doc):
        part = section.get("part")
        designation = f'Some({lit(doc["standard"] + "-" + part)})' if part else "None"
        rows = ", ".join(str(index[key]) for key in section["specIds"])
        out.append(f'    SpecTraceSection {{ id: {lit("spec-trace-" + section["id"])}, designation: {designation}, title: {text_rust(section["title"])}, rows: &[{rows}] }},')
    out.append("];")
    return "\n".join(out) + "\n"


def files(code):
    root = os.path.join(ART, FOLDERS[code])
    found = []
    for dp, dn, fn in os.walk(root):
        if SKIP.search(os.path.relpath(dp, ART) + "/"):
            continue
        for f in fn:
            if f.endswith(".rs"):
                found.append(open(os.path.join(dp, f), encoding="utf-8", errors="replace").read())
    return found


def sources(code):
    return "\n".join(files(code))


def catalogue(text):
    return {m.upper() for m in ENTRY.findall(text)}


def bridge_wired(code, text):
    return re.search(r'format!\("' + code + r'\.\{\}\.[^"]*",\s*e\.id\.to_ascii_lowercase\(\)', text) is not None and "CaseCatalogue for" in text


def literals(text):
    return LITERAL.findall(text)


def token(tok, lits):
    pattern = re.compile(r"(?<![A-Za-z0-9])" + re.escape(tok) + r"(?![A-Za-z0-9])")
    return any(pattern.search(lit) for lit in lits)


def composed(code, c, texts):
    parts = c.rstrip(".").split(".")
    tail, mid = ".".join(parts[1:]), ".".join(parts[1:-1])
    for text in texts:
        lits = literals(text)
        if any(c.rstrip(".") in lit for lit in lits) or token(tail, lits):
            return True
        if token(parts[-1], lits) and (not mid or token(mid, lits)):
            return True
    return False


def emitted(code, c, text, texts=None):
    if "*" in c:
        slot = r"\{[^{}]*\}(?:\.\{[^{}]*\})*"
        template = re.compile(slot.join(map(re.escape, c.split("*"))))
        return any(template.fullmatch(value) for value in literals(text))
    parts = c.rstrip(".").split(".")
    entries = catalogue(text)
    for at in (0, 1):
        if len(parts) > at and (at == 0 or parts[0] == code) and (parts[at].upper() in entries or ENTRY_SHAPE.fullmatch(parts[at])):
            rest = parts[at + 1:]
            return parts[at].upper() in entries and bridge_wired(code, text) and all(f'"{seg}"' in text for seg in rest)
    return composed(code, c, [text] if texts is None else texts)


def masked(text):
    return OPAQUE.sub(lambda m: " " * len(m.group()), text)


def closing(mask, start):
    depth = 0
    for at in range(start, len(mask)):
        depth += (mask[at] in "([{") - (mask[at] in ")]}")
        if depth == 0:
            return at + 1
    return len(mask)


def without_tests(text):
    mask, out, at = masked(text), [], 0
    for m in INLINE_TESTS.finditer(mask):
        if m.start() >= at:
            out.append(text[at:m.start()])
            at = closing(mask, m.end() - 1)
    return "".join(out) + text[at:]


def split_list(text, mask, start, end):
    parts, at = [], start + 1
    while at < end - 1:
        stop = at
        while stop < end - 1 and mask[stop] != ",":
            stop = closing(mask, stop) if mask[stop] in "([{" else stop + 1
        parts.append((at, stop))
        at = stop + 1
    return [(a, b) for a, b in parts if text[a:b].strip()]


def rows_of(text, mask, pattern, at):
    head = LIST.match(mask, at)
    if head is None or re.fullmatch(r"\([\w\s,&]*\)|&?\w+", pattern) is None:
        return []
    start, after = head.end() - 1, head.end()
    if head.group(1):
        const = re.search(r"\bconst\s+" + head.group(1) + r"\s*:[^=]*=\s*&?\[", mask)
        if const is None:
            return []
        start = const.end() - 1
    stop = closing(mask, start)
    if AFTER_LIST.match(mask, after if head.group(1) else stop) is None:
        return []
    names, rows = [name.strip(" &\n") for name in pattern.strip("()").split(",")], []
    for a, b in split_list(text, mask, start, stop):
        cells = [(a, b)]
        if pattern.startswith("("):
            opening = a + len(text[a:b]) - len(text[a:b].lstrip())
            cells = split_list(text, mask, opening, closing(mask, opening)) if mask[opening] == "(" else []
        values = [LITERAL.fullmatch(text[x:y].strip()) for x, y in cells]
        rows.append({name: value.group(1) for name, value in zip(names, values) if value})
    known = set(names).intersection(*rows) if rows else set()
    return [{name: row[name] for name in known} for row in rows]


def loops(text, mask):
    found = []
    for m in LOOP.finditer(mask):
        at = m.end()
        while at < len(mask) and mask[at] not in "{;":
            at = closing(mask, at) if mask[at] in "([" else at + 1
        if at < len(mask) and mask[at] == "{":
            found.append((at, closing(mask, at), set(re.findall(r"\w+", m.group(1))), rows_of(text, mask, m.group(1), m.end())))
    return found


def expanded(template, at, bindings, mask):
    def scope(slot):
        return max((loop for loop in bindings if loop[0] < at < loop[1] and slot in loop[2]), default=None, key=lambda loop: loop[0])

    for slot in re.findall(r"\{(\w+)\}", template):
        loop = scope(slot)
        if loop is None or not loop[3] or slot not in loop[3][0] or re.search(r"\blet\s+(?:mut\s+)?" + slot + r"\b|\|[^|\n]*\b" + slot + r"\b[^|\n]*\|", mask[loop[0]:at]):
            continue
        filled = [re.sub(r"\{(\w+)\}", lambda m: row.get(m.group(1), m.group()) if scope(m.group(1)) is loop else m.group(), template) for row in loop[3]]
        return [value for one in filled for value in expanded(one, at, bindings, mask)]
    return [template]


def check_templates(code, texts):
    head = re.compile(re.escape(code) + r"[.-][^\s/\\]+")
    found = set()
    for text in map(without_tests, texts):
        mask, bindings = masked(text), None
        for m in LITERAL.finditer(text):
            if head.fullmatch(m.group(1)):
                bindings = loops(text, mask) if bindings is None else bindings
                found.update(expanded(m.group(1), m.start(), bindings, mask))
    return sorted(value for value in found if "." in value and value[-1] not in ".-" and value[len(code) + 1:] not in DOCUMENT_KINDS)


def covers(pattern, template):
    slot = r"\{[^{}]*\}(?:\.\{[^{}]*\})*"
    return re.fullmatch(slot.join(map(re.escape, pattern.split("*"))), template) is not None


def names(selector, template):
    return covers(selector, template) if "*" in selector else selector in template or selector == template + "."


def may_name(selector, template):
    pieces = [("{}", True) if SLOT.fullmatch(piece) else (piece, False) for piece in re.split(r"(\{[^{}]*\})", template) if piece]
    cells = [cell for piece, variable in pieces for cell in ([None] if variable else piece)]
    wanted = selector.replace("*", "\0")
    for start in range(len(cells)):
        states = {(start, False)}
        for char in wanted:
            step = set()
            for at, literal in states:
                while at < len(cells):
                    cell = cells[at]
                    if cell is None:
                        if char != ".":
                            step.add((at, literal))
                        at += 1
                        continue
                    if cell == char:
                        step.add((at + 1, literal or cell.isalnum()))
                    break
            states = step
        if any(literal for _, literal in states):
            return True
    return False


def coverage(code, doc, texts):
    rows = [(it["id"], c) for it in doc["items"] if it["realisation"]["kind"] == "check" for c in it["realisation"]["checks"]]
    selectors = [selector for _, selector in rows]
    inputs = [entry["pattern"] for entry in doc.get("inputChecks", [])]
    templates = check_templates(code, texts)
    found = {"named": [], "open": [], "input": [], "unnamed": [], "loose": [], "stale": []}
    for template in templates:
        fixed = SLOT.sub("", template[len(code) + 1:])
        variable = SLOT.search(template) is not None and re.search(r"[A-Za-z]", fixed) is None
        if any(names(selector, template) for selector in selectors):
            kind = "named"
        elif INPUT_FAMILIES & set(template.split(".")) or any(covers(pattern, template) for pattern in inputs):
            kind = "input"
        elif variable or any(may_name(selector, template) for selector in selectors):
            kind = "open"
        else:
            kind = "unnamed"
        found[kind].append(template)
    found["stale"] = [pattern for pattern in inputs if not any(covers(pattern, template) for template in found["input"])]
    for row, selector in rows:
        families = {re.sub(r"\{[^{}]*\}(?:\.\{[^{}]*\})*", "*", template) for template in templates if "*" not in selector and selector in template}
        if len(families) > 1:
            found["loose"].append(f"{row} {selector}: {', '.join(sorted(families))}")
    return found


def accounting(doc, found):
    problems = [f"input check {pattern} matches no check without a row" for pattern in found["stale"]]
    if doc.get("complete"):
        problems += [f"check {template} has no row" for template in found["unnamed"]]
    for entry in doc.get("inputChecks", []):
        if entry["reason"]["en"] == entry["reason"]["de"]:
            problems.append(f"input check {entry['pattern']}: en and de reason are identical")
        if any(len(entry["reason"][k].strip()) < 20 for k in ("en", "de")):
            problems.append(f"input check {entry['pattern']}: reason shorter than 20 characters")
    return problems


def verify(code, doc, text=None):
    import jsonschema
    schema = json.load(open(SCHEMA, encoding="utf-8"))
    jsonschema.Draft7Validator(schema).validate(doc)
    problems = []
    try:
        trace_sections(doc)
    except ValueError as error:
        problems.append(str(error))
    ids = [i["id"] for i in doc["items"]]
    if ids != [i for i in doc["specIds"] if i in set(ids)]:
        problems.append("items are not in spec order")
    if sorted(ids) != sorted(doc["specIds"]):
        problems.append(f"untraced {sorted(set(doc['specIds']) - set(ids))} unknown {sorted(set(ids) - set(doc['specIds']))}")
    for it in doc["items"]:
        for t in [it["description"]] + ([it["realisation"]["reason"]] if it["realisation"]["kind"] in ("not-modelled", "out-of-scope") else []):
            if t["en"] == t["de"]:
                problems.append(f"{it['id']}: en and de text are identical")
        r = it["realisation"]
        if r["kind"] in ("not-modelled", "out-of-scope") and any(len(r["reason"][k].strip()) < 20 for k in ("en", "de")):
            problems.append(f"{it['id']}: reason shorter than 20 characters")
    texts = files(code)
    text = "\n".join(texts) if text is None else text
    source_literals = set(literals(text))
    for it in doc["items"]:
        r = it["realisation"]
        if r["kind"] == "check":
            for c in r["checks"]:
                if not emitted(code, c, text, texts):
                    problems.append(f"{it['id']}: fragment {c} not in the artifact sources")
        elif r["kind"] == "design-case" and r["entry"] not in source_literals:
            problems.append(f"{it['id']}: design-case entry {r['entry']} not in the artifact sources")
    return problems


def write(code, doc):
    d = trace_dir(code)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
        f.write("\n")
    with open(os.path.join(d, "🦀️.rs"), "w", encoding="utf-8") as f:
        f.write(render_rust(doc))


if __name__ == "__main__":
    only = [argument.split("=", 1)[1] for argument in sys.argv[1:] if argument.startswith("--only=")]
    if set(only) - set(FOLDERS):
        sys.exit(f"--only: unknown norm {sorted(set(only) - set(FOLDERS))}, known {list(FOLDERS)}")
    bad = 0
    for code in only or FOLDERS:
        p = os.path.join(trace_dir(code), "🔣️.json")
        if not os.path.exists(p):
            print(code, "missing")
            bad += 1
            continue
        doc = json.load(open(p, encoding="utf-8"))
        problems = verify(code, doc)
        if "--write" in sys.argv:
            write(code, doc)
        elif open(os.path.join(trace_dir(code), "🦀️.rs"), encoding="utf-8").read() != render_rust(doc):
            problems.append("🦀️.rs twin is stale")
        found = coverage(code, doc, files(code))
        problems += accounting(doc, found)
        print(code, len(doc["items"]), "ok" if not problems else problems, " ".join(f"{kind}={len(ids)}" for kind, ids in found.items()))
        if "--unnamed" in sys.argv:
            for kind in ("unnamed", "open", "input", "loose"):
                for template in found[kind]:
                    print(f"  {kind} {template}")
        bad += bool(problems)
    sys.exit(1 if bad else 0)
