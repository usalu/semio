"""🖨️ Writes `print-checklist-2026-12-23.md`: every open registry value by the document a person must hold, from the live registry, the row sources of `build-pause.ts` and the citations of the live checks.

`python3 -I -B print-checklist.py` (row scripts run with the repository's Python on private copies; the repository is not changed)
"""

import collections, io, json, pathlib, re, shutil, subprocess, sys, tempfile

TICKET = pathlib.Path(__file__).resolve().parent
LIVE = next(p for p in TICKET.parents if (p / "🧰️framework").is_dir())
REGISTRY = "✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json"
OUTPUT = TICKET / "print-checklist-2026-12-23.md"
UNRECORDED = "edition not recorded"
WORDS = "a rule in words"


def entries(path):
    return {e["id"]: e for e in json.loads(path.read_text(encoding="utf-8"))["entries"]}


def pending(live):
    """📥️ The rows the build pause still has to add, by id, and the sources that could not be read."""
    steps, added, failed = (TICKET / "build-pause.ts").read_text(encoding="utf-8"), {}, []
    for name, listed in re.findall(r'^  rowFile\("rows-[\w-]+", "[^"]+", "([^"]+)"(?:, "(\w+)")?\)', steps, re.M):
        read = json.loads((TICKET / name).read_text(encoding="utf-8"))
        added.update({r["id"]: r for r in (read if isinstance(read, list) else read[listed or "buildPause"])})
    with tempfile.TemporaryDirectory() as scratch:
        for step, script in re.findall(r'^  rowScript\("(rows-[\w-]+)", "[^"]+", \d+, "([^"]+)"', steps, re.M):
            tree = pathlib.Path(scratch) / step
            (tree / "🧰️framework").mkdir(parents=True)
            (tree / "ticket").mkdir()
            (tree / REGISTRY).parent.mkdir(parents=True)
            shutil.copyfile(LIVE / REGISTRY, tree / REGISTRY)
            for beside in [*TICKET.glob(script.split("-")[0] + "-registry-rows*.json"), TICKET / script]:
                shutil.copyfile(beside, tree / "ticket" / beside.name)
            ran = subprocess.run([str(LIVE / ".venv/bin/python3"), "-I", "-B", str(tree / "ticket" / script), str(tree), "--write"], capture_output=True, text=True)
            if ran.returncode:
                failed.append(script)
            else:
                added.update({k: v for k, v in entries(tree / REGISTRY).items() if k not in live})
    return {k: v for k, v in added.items() if k not in live}, failed


def citations():
    """📎️ Registry id to the kinds of check that name it, and each kind of check to its ids (static reading of the live Rust checks)."""
    source = (TICKET / "unverified-basis-audit.py").read_text(encoding="utf-8").split("\nresult = {}")[0]
    audit, argv = {"__name__": "audit"}, sys.argv
    sys.argv = [argv[0], str(LIVE)]
    exec(compile(source, "unverified-basis-audit.py", "exec"), audit)
    sys.argv = argv
    used, kinds = collections.defaultdict(set), {}
    for artifact in sorted((audit["NORM"] / "🗿️artifacts").iterdir()):
        if artifact.is_dir():
            for check, (ids, _) in audit["analyse"](artifact)[3].items():
                kind = (artifact.name, check)
                kinds[kind] = ids
                for key in ids:
                    used[key].add(kind)
    return used, kinds


def numbers(text):
    """🔢️ The clause and table numbers a clause text names, without the names of the documents."""
    text = re.sub(r"(DIN( V)?|EN|ISO|VDI)( EN| ISO)? ?\d{3,5}(-\d+)*(/NA)?(:[\d-]+)?|Blatt \d+", " ", text)
    tables = {f"T{t}" for t in re.findall(r"(?:Tables?|Tab\.) ?((?:NA\.|[A-Z]\.?)?\d+(?:\.\d+)*)", text)}
    return tables | set(re.findall(r"(?<![\w.])(?:NA\.|[A-Z]\.)?\d+(?:\.\d+)+", text))


def trace():
    """🧭️ Per standard folder the clauses of the specification list with the checks that realise them."""
    out = collections.defaultdict(list)
    for path in LIVE.glob("✏️s/🔌️plugins/*norm/🗿️artifacts/*/🏅️standards/*/🪆️subsets/*/🧭️spec-trace/🔣️.json"):
        read = json.loads(path.read_text(encoding="utf-8"))
        for item in read["items"]:
            checks = item["realisation"].get("checks", [])
            if checks:
                clause = item.get("clause") or ""
                out[read["code"]].append((set(re.findall(r"(?:^|[ (]|\d{4}-)(\d-\d+)\b", clause)), numbers(clause), checks))
    return out


def alongside(row, document_name, listed):
    """🤝️ The checks of the specification list that work with the clause of a row."""
    norm = re.search(r"18599|4108|6946|16798|16757|3805|199\d", row["code"])
    if not norm:
        return set()
    norm = norm[0]
    folder = {"18599": "din18599", "4108": "din4108", "6946": "din4108", "16798": "din16798", "16757": "iso16757", "3805": "vdi3805"}.get(norm, f"en{norm}")
    part = re.search(r"\d{4}-(\d-\d+)", document_name) if norm.startswith("199") else None
    wanted = numbers(f"{row.get('clause', '')} {row.get('source', {}).get('locator', '')}")
    close = lambda a, b: a == b or a.startswith(b + ".") and b.count(".") > 1 or b.startswith(a + ".") and a.count(".") > 1
    return {(folder, check) for parts, found, checks in listed[folder] if not (part and parts and part[1] not in parts) and any(close(a, b) for a in wanted for b in found) for check in checks}


def status(row, side):
    return row.get("annexStatus", {}).get(side, {}).get("status", row.get("status", "unverified"))


def document(row):
    """📚️ The recorded document without table and year, completed by the part where the record names only the series."""
    source = row.get("source", {})
    name = source.get("document") or row.get("code", "no document recorded")
    year = re.search(r":(\d{4}(?:-\d{2})?)", name)
    name = re.sub(r":\d{4}(?:-\d{2})?(\s*\+\s*A\d)?|\s+Tables?\s.*$", "", name).strip()
    series = re.fullmatch(r"DIN EN (199\d)(/NA)?", name)
    if series and series[1] != "1990":
        segment = row["id"].split(".")[2]
        part = segment if re.fullmatch(r"\d(-\d+)?", segment) else row.get("part", "")
        if "-" in part:
            name = f"DIN EN {series[1]}-{part}{series[2] or ''}"
        elif part:
            name = f"DIN EN {series[1]}{series[2] or ''} (Part {part}, sub-part not recorded)"
    edition = source.get("edition", "")
    if not edition or edition.startswith("to be recorded"):
        edition = year[1] if year else UNRECORDED
    return name, edition


def number(value):
    if value is None:
        return WORDS
    return f"{value:.10g}" if isinstance(value, float) else str(value)


def sides(row):
    """↔️ The places one row has to be compared: `(document, edition, value text, open)`."""
    name, edition = document(row)
    general, german = row.get("recommended"), row.get("naDe")
    split = "annexStatus" in row or (general != german and general is not None and german is not None)
    if not split:
        value = general if general is not None else german
        return [(name, edition, number(value), "verified" != status(row, "en") or "verified" != status(row, "naDe"))]
    annex = re.search(r"/NA", name)
    base = re.sub(r"^DIN (EN .*?)/NA", r"\1", name) if annex else name
    national = name if annex else (f"DIN {name}/NA" if name.startswith("EN 199") else re.sub(r"^(DIN EN .*?)( \(|$)", r"\1/NA\2", name))
    out = []
    if general is not None:
        out.append((base, UNRECORDED if annex else edition, f"{number(general)} (European value)", status(row, "en") != "verified"))
    if german is not None:
        out.append((national, edition if annex else UNRECORDED, f"{number(german)} (German value)", status(row, "naDe") != "verified"))
    return out


def cell(text):
    return re.sub(r"\s+", " ", str(text)).replace("|", "\\|").strip()


def compare(row):
    """🔍️ What to look for beyond the number."""
    text = re.sub(r";?\s*(value )?as used by the artifact", "", row.get("asWritten", "")).strip(" ;.")
    plain = text.startswith(f"{row.get('symbol')} = ")
    note = "" if plain or text == row.get("symbol") else text
    if re.search(r"(?i)secondary|reseller|search summary|https?://", row.get("evidence", "") + row.get("specRef", "")) and status(row, "en") != "verified":
        note = (note + ". " if note else "") + "So far seen only in a secondary source."
    return note


def basis(evidence):
    """🧾️ On what a `verified` mark rests."""
    library = re.search(r"(blue-?prints|structuralcodes|groundhog|concreteproperties|sectionproperties|anastruct)\s*v?([\d.]*\d)?", evidence, re.I)
    if library:
        return f"library {library[1].lower()} {library[2] or ''}".strip()
    if evidence.startswith("row flagged verified in the code"):
        return "only an older flag in the program code"
    if re.match(r"(verified-public|single-source)", evidence):
        return "a public web value"
    return "other (see the registry)"


def table(rows, used):
    out = ["| Value | Unit | What it is | Also compare | Checks naming it |", "|---|---|---|---|---:|"]
    for row, value in rows:
        out.append(f"| {cell(value)} | {cell(row.get('unit', ''))} | {cell(row.get('symbol', '').strip('?'))} | {cell(compare(row))} | {len(used.get(row['id'], ()))} |")
    return out


def natural(text):
    return [int(p) if p.isdigit() else p for p in re.split(r"(\d+)", text)]


def main():
    live = entries(LIVE / REGISTRY)
    extra, failed = pending(live)
    registry = {**live, **extra}
    used, kinds = citations()
    listed_clauses = trace()
    groups, own, checks, near = collections.defaultdict(list), [], collections.defaultdict(set), collections.defaultdict(set)
    for row in registry.values():
        if row.get("source", {}).get("basis") == "ownAssumption":
            own.append(row)
            continue
        for name, edition, value, is_open in sides(row):
            if is_open:
                groups[(name, edition)].append((row, value))
                checks[name] |= used.get(row["id"], set())
                near[name] |= alongside(row, name, listed_clauses)
    total, numeric = collections.Counter(), collections.Counter()
    for (name, _), rows in groups.items():
        total[name] += len(rows)
        numeric[name] += sum(not value.startswith(WORDS) for _, value in rows)
    order = sorted(total, key=lambda d: (-max(len(checks[d]), len(near[d])), -total[d], d))
    verified = [r for r in registry.values() if "verified" in (status(r, "en"), status(r, "naDe"))]

    out = ["# 🖨️ Print check list: values to compare with the standards", "", f"Generated by `print-checklist.py` from the live registry ({len(live)} values) and the {len(extra)} values still waiting to be added in the next build. Run it again after that build.", ""]
    if failed:
        out += [f"**Incomplete:** these sources could not be read this time: {', '.join(failed)}.", ""]
    words = sum(total.values()) - sum(numeric.values())
    out += [
        "## How to use this list",
        "",
        "The program checks buildings against standards. A check that uses a value nobody has compared with the printed text does not report \"passed\"; it stays open. Comparing a value removes one reason.",
        "",
        "For each line: open the document and the clause or table named above the line, compare the number and the unit, and read the sentence under \"Also compare\". Write down edition, page, clause or table, the value and any note that limits it. A difference is as useful as an agreement. Nothing in this list is confirmed.",
        "",
        f"{words} of the {sum(total.values())} lines hold no number but \"{WORDS}\". The text under \"Also compare\" is then our own note of the rule, sometimes only a fragment. Do the lines with numbers first; the table below counts both.",
        "",
        "\"European value\" is the recommended value of the European standard, \"German value\" the one that applies with the German national annex. Where only one number is shown for a national annex and the annex keeps the European value, you also need the European standard. Where the edition is \"not recorded\", note the edition you used.",
        "",
        "Two counts say how much a document matters. They count different checks of the program, not results on a particular building, and both come from reading the program and its specification list, not from running it. Take them as an order of priority, not as exact figures.",
        "",
        "- **Name the value:** checks whose program text names a value of the document. This misses checks that pick the value indirectly.",
        "- **Same clause:** checks that the specification list puts at the same clause or table. They may need other values as well.",
        "",
        "The column \"Checks naming it\" in the tables below is the first count for one value. 0 does not mean the value is unimportant: often the program picks it indirectly, or still holds the number itself until the next build.",
        "",
        "## Which documents help most",
        "",
        f"{len(order)} documents have open values. The list is ordered by the larger of the two counts; start at the top.",
        "",
        "| Rank | Document | Open values | of these numbers | Checks naming them | Checks at the same clauses |",
        "|---:|---|---:|---:|---:|---:|",
    ]
    out += [f"| {i} | {cell(d)} | {total[d]} | {numeric[d]} | {len(checks[d])} | {len(near[d])} |" for i, d in enumerate(order, 1)]
    out += ["", (TICKET / "print-readings.md").read_text(encoding="utf-8").strip(), ""]
    out += ["## The values, document by document", ""]
    for i, name in enumerate(order, 1):
        out += [f"### {i}. {name}", ""]
        for _, edition in sorted((k for k in groups if k[0] == name), key=lambda k: k[1]):
            out += [f"Edition: {edition}.", ""]
            clauses = collections.defaultdict(list)
            for row, value in groups[(name, edition)]:
                recorded = row.get("source", {}).get("locator") or row.get("clause") or ""
                clauses["no clause recorded" if re.fullmatch(r"(1\.0+)?", recorded) else recorded].append((row, value))
            for clause in sorted(clauses, key=natural):
                out += [f"#### {name}: {clause}", "", *table(sorted(clauses[clause], key=lambda p: natural(p[0]["id"])), used), ""]

    out += [
        "## Values already marked \"verified\" without the print (your decision is open)",
        "",
        f"{len(verified)} values are marked verified although nobody compared them with the printed standard. Checks that use them can report \"passed\". You have not yet decided whether that is acceptable. If it is not, treat every line below like the lines above.",
        "",
        "| Standard | Values | European side | German side | Basis of the mark |",
        "|---|---:|---:|---:|---|",
    ]
    by_basis = collections.defaultdict(list)
    for row in verified:
        side = "en" if status(row, "en") == "verified" else "naDe"
        by_basis[(row["code"], basis(row.get("annexStatus", {}).get(side, {}).get("evidence") or row.get("evidence", "")))].append(row)
    for (code, reason), rows in sorted(by_basis.items()):
        out.append(f"| {code} | {len(rows)} | {sum(status(r, 'en') == 'verified' for r in rows)} | {sum(status(r, 'naDe') == 'verified' for r in rows)} | {reason} |")
    out += [""]
    for (code, reason), rows in sorted(by_basis.items()):
        out += [f"### {code}, {reason} ({len(rows)})", "", "| Document | Clause | Value | Unit | What it is | Checks naming it |", "|---|---|---|---|---|---:|"]
        for row in sorted(rows, key=lambda r: natural(r["id"])):
            value = " / ".join(f"{number(row.get(key))} ({label})" for key, side, label in (("recommended", "en", "European"), ("naDe", "naDe", "German")) if status(row, side) == "verified")
            out.append(f"| {cell(' '.join(document(row)).replace(UNRECORDED, ''))} | {cell(row.get('clause', ''))} | {cell(value)} | {cell(row.get('unit', ''))} | {cell(row.get('symbol', ''))} | {len(used.get(row['id'], ()))} |")
        out += [""]

    out += ["## Not in this list: assumptions of the program", "", f"{len(own)} values are assumptions made by the program itself, not values of a standard. No print can confirm them.", ""]
    OUTPUT.write_text("\n".join(out), encoding="utf-8")

    listed = sum(len(v) for v in groups.values())
    expected = sum(is_open for r in registry.values() if r.get("source", {}).get("basis") != "ownAssumption" for *_, is_open in sides(r))
    assert listed == expected, (listed, expected)
    print(f"{len(live)} live, {len(extra)} pending, {listed} lines in {len(order)} documents, {len(verified)} verified (EN 1992: {sum(r['code'] == 'EN 1992' for r in verified)}), {len(own)} assumptions, failed sources {failed}")


if __name__ == "__main__":
    main()
