"""🕵️ Reads the Rust norm checks and compares, per function, the registry values they read with the values they cite; then matches the outcome rows and Rust unit tests that expect `Pass` against the cited unverified values (shared fault 9).

A static reading, not a run: the lists are candidates. Citations count when written as literals or constants, in the check itself, in the arguments it passes to a citing helper (`utilization_check`, `assess_covers`, `head`, `info_check`, …) or inside that helper. A check whose helper cites the read log (`ndp_reads()`) or a list the reading cannot resolve is undecided, never counted as clean. Citations appended to a finished result are listed under `citedAfterBuild`. Helpers are matched by name within one artifact; helpers of the shared crates are not followed. A row whose id no builder names, or only as a stem, is undecided, as is a check whose id stands away from the call that cites for it. `python3 -I unverified-basis-audit.py [REPOSITORY]` prints JSON.
"""

import collections
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
NORM = next(ROOT.glob("✏️s/🔌️plugins/*norm"))
REGISTRY = json.load(open(next(NORM.glob("⚖️compliance/📜️annex-and-tables/*ndp/🔣️.json")), encoding="utf8"))["entries"]
UNVERIFIED = {annex: {e["id"] for e in REGISTRY if e.get("annexStatus", {}).get(key, {}).get("status", e["status"]) != "verified"} for annex, key in (("En", "en"), ("De", "naDe"))}
ANY = UNVERIFIED["En"] | UNVERIFIED["De"]
KNOWN = {e["id"] for e in REGISTRY}
READERS = r"\b(?:ndp_number(?:_opt|_or_gap)?|ndp_value|ndp_common|ndp_cell(?:_opt|_common)?|ndp_interpolate|ndp_lookup|ndp_grid)\b"
STRING = r'"((?:[^"\\\n]|\\.)*)"'
CHECK_ID = re.compile(r'"((?:en|din|vdi|iso)[0-9]{3,5}[a-z0-9]*\.(?:[^"\\\n])*)"')


def code(path):
    return re.sub(r"(?m)^\s*//.*$", "", path.read_text(encoding="utf8"))


def block(text, start):
    """🧱️ The end of the brace block that opens at or after `start`, strings and char literals skipped."""
    depth, i, n = 0, text.index("{", start), len(text)
    token = re.compile(r'r#"[\s\S]*?"#|"(?:[^"\\]|\\[\s\S])*"|\'(?:\\.|[^\'\\])\'|[{}]')
    for m in token.finditer(text, i):
        if m.group() == "{":
            depth += 1
        elif m.group() == "}":
            depth -= 1
            if not depth:
                return m.end()
    return n


def functions(path):
    text = code(path)
    for m in re.finditer(r"\bfn\s+(\w+)\s*(?:<[^({]*>)?\(", text):
        brace, semi = text.find("{", m.end()), text.find(";\n", m.end())
        if brace < 0 or 0 <= semi < brace:
            continue
        yield m.group(1), text[m.start() : block(text, m.end())], path


def call_end(text, start):
    depth = 0
    for i in range(start, len(text)):
        depth += text[i] == "("
        depth -= text[i] == ")"
        if not depth:
            return i + 1
    return len(text)


CITATION = r"(?:\.ndps?|\.build_citing)\s*\(|\bndps\s*:\s*"


def argument_of(body, match):
    """📎️ The text a citation or a call hands over, from its opening bracket."""
    return body[match.end() - 1 : call_end(body, match.end() - 1)] if match.group().endswith("(") else body[match.end() : body.find("]", match.end()) + 1]


def helpers_of(every, ids_in):
    """🤝️ The functions without a check id of their own that build or cite for their callers: name to the ids they cite themselves, whether they cite what the caller passes, whether they cite the read log and whether they build a result."""
    bodies = collections.defaultdict(str)
    for name, body, _ in every:
        if not CHECK_ID.search(body) and not re.fullmatch(r"new|default|build|from|fmt|map|push|assess|ndps?|build_citing|ndp_reads|" + READERS[4:-4], name):
            bodies[name] += body[body.find("{") :]
    helpers = {}
    for name, body in bodies.items():
        entry = {"ids": set(), "passed": False, "log": ".ndp_reads()" in body, "builds": "CheckResult::assess" in body}
        for m in re.finditer(CITATION, body):
            argument = argument_of(body, m)
            ids = ids_in(argument)
            entry["ids"] |= ids
            entry["passed"] |= not ids and argument not in ("()", "(&[])", "&[]")
        helpers[name] = entry
    changed = True
    while changed:
        changed = False
        for name, body in bodies.items():
            entry = helpers[name]
            for other, _ in calls(body, helpers):
                if other == name:
                    continue
                before = (len(entry["ids"]), entry["passed"], entry["log"], entry["builds"])
                entry["ids"] |= helpers[other]["ids"]
                for key in ("passed", "log", "builds"):
                    entry[key] |= helpers[other][key]
                changed |= before != (len(entry["ids"]), entry["passed"], entry["log"], entry["builds"])
    return {name: entry for name, entry in helpers.items() if entry["builds"] or entry["ids"] or entry["passed"] or entry["log"]}


def calls(body, helpers):
    """📞️ The `(name, span)` of every call of a helper in `body`: free, path and `self.` calls."""
    for m in re.finditer(r"(?<![\w.])(?:self\.|\w+::)*(\w+)\s*\(", body):
        if m.group(1) in helpers and not body[: m.start()].endswith("fn "):
            yield m.group(1), (m.start(), call_end(body, m.end() - 1))


def analyse(artifact):
    files = [p for p in artifact.rglob("🦀️.rs") if "target" not in p.parts]
    sources = [p for p in files if not any("🧪️" in part or "🧫️" in part for part in p.parts)]
    consts, lists, fields = {}, {}, {}
    for path in sources:
        text = code(path)
        for name, value in re.findall(r'const\s+(\w+)\s*:\s*&(?:\'static\s+)?str\s*=\s*"(ndp\.[^"]+)"', text):
            consts[name] = value
        for name, body in re.findall(r"const\s+(\w+)\s*:[^=;]*\[[^=]*=\s*&?\[([^\]]*)\]", text):
            ids = set(re.findall(r'"(ndp\.[^"]+)"', body))
            if ids:
                lists[name] = ids
    def ids_in(text, expand=True):
        found = {i for i in re.findall(r'"(ndp\.[^"]*)"', text)}
        for name in re.findall(r"\b([A-Z][A-Z0-9_]{2,})\b", text):
            found |= {consts[name]} if name in consts else lists.get(name, set())
        out = set()
        for item in found:
            if "{" in item and expand:
                pattern = re.compile(re.sub(r"\\\{[^}]*\\\}", r"[^ ]+?", re.escape(item)) + "$")
                out |= {k for k in KNOWN if pattern.match(k)}
            elif item in KNOWN:
                out.add(item)
        return out
    for path in sources:
        text = code(path)
        for field, argument in re.findall(r"\b(\w+)\s*:\s*(?:n|" + READERS + r")\(\s*((?:Self::|\w+::)?[A-Z][A-Z0-9_]+|\"ndp\.[^\"]+\")", text):
            ids = ids_in(argument)
            if ids:
                fields.setdefault(field, set()).update(ids)
    every = [f for path in sources for f in functions(path)]
    def direct(body):
        reads, spans = set(), []
        for m in re.finditer(READERS + r"\s*\(", body):
            end = call_end(body, m.end() - 1)
            spans.append((m.start(), end))
            reads |= ids_in(body[m.start() : end])
        rest = body
        for a, b in reversed(spans):
            rest = rest[:a] + " " + rest[b:]
        used = set()
        for field, ids in fields.items():
            if re.search(r"\." + field + r"\b(?!\s*\()", body):
                used |= ids
        return reads | used, ids_in(rest), ".ndp_reads()" in body
    def explicit(text):
        found, dynamic = set(), ".ndp_reads()" in text
        for m in re.finditer(CITATION, text):
            argument = argument_of(text, m)
            ids = ids_in(argument)
            found |= ids
            dynamic = dynamic or not ids and argument not in ("()", "(&[])", "&[]")
        return found, dynamic
    builders, uncited, checks = [], [], {}
    helpers = helpers_of(every, ids_in)
    after = sorted({"%s::%s" % (path.parent.name, name) for name, body, path in every if re.search(r"\.ndps\.(?:push|extend)\s*\(|\.ndps\s*=[^=]", body)})
    def bound(body, argument):
        """🔗️ The ids of the local lists an argument names."""
        found = set()
        for local in set(re.findall(r"(?<![\w.:])([a-z_]\w*)\b(?!\s*[(:!.])", argument)):
            for m in re.finditer(r"(?:\blet\s+(?:mut\s+)?%s\b[^;]*|\b%s\.(?:push|extend)\s*\([^;]*);" % (local, local), body):
                found |= ids_in(m.group())
        return found
    def followed(body, start, stop):
        """🧭️ The ids the helpers called for the check at `body[start:stop]` cite, and whether part of them stays unknown."""
        found, unknown = set(), False
        for name, (a, b) in calls(body, helpers):
            if not (a <= start < b or start <= a < stop):
                continue
            helper, argument = helpers[name], body[a:b]
            found |= helper["ids"]
            if helper["passed"]:
                passed = ids_in(argument) | bound(body, argument)
                found |= passed
                unknown |= not ids_in(argument) and not re.search(r"&\[\s*\]", argument)
            if helper["log"]:
                found |= single(body[start:stop])
                unknown = True
        return found, unknown
    def single(body):
        text = "".join(body[m.start() : call_end(body, m.end() - 1)] + " " for m in re.finditer(READERS + r"\s*\(", body))
        return ids_in(text, False) | {i for field, ids in fields.items() if re.search(r"\." + field + r"\b(?!\s*\()", body) for i in ids}
    for name, body, path in every:
        marks = [m for m in CHECK_ID.finditer(body) if len(re.sub(r"\{[^}]*\}", "", m.group(1)).split(".", 1)[1]) >= 3]
        building = any(helpers[other]["builds"] for other, _ in calls(body, helpers))
        if not marks or not (building or re.search(r"CheckResult::assess|\.build(?:_citing)?\(|\bassess\w*\(|\bhead\(", body)):
            continue
        where = "%s::%s" % (path.parent.name, name)
        reads, cites, _ = direct(body)
        _, dynamic = explicit(body)
        handed, hidden = followed(body, 0, len(body))
        missing = sorted((reads - cites - handed) & ANY)
        if missing and not dynamic and not hidden and ("CheckResult::assess" in body or building):
            uncited.append({"function": where, "file": str(path.relative_to(ROOT)), "checks": sorted({m.group(1) for m in marks})[:6], "readNotCited": missing})
        for index, mark in enumerate(marks):
            segment = body[mark.start() : marks[index + 1].start() if index + 1 < len(marks) else len(body)]
            own, open_ended = explicit(segment)
            handed, hidden = followed(body, mark.start(), mark.start() + len(segment))
            unattributed = not own and not handed and not any(mark.start() <= a < mark.start() + len(segment) for _, (a, _) in calls(body, helpers)) and not re.search(CITATION, segment)
            own, open_ended = own | handed, open_ended or hidden or unattributed and bool(explicit(body)[0] or followed(body, 0, len(body))[0])
            entry = checks.setdefault(mark.group(1), [set(), False])
            entry[0] |= own | (single(body) if ".ndp_reads()" in body else set())
            entry[1] = entry[1] or open_ended or dynamic
            pattern = re.sub(r"\\\{[^}]*\\\}", "[^\"]+?", re.escape(mark.group(1)))
            builders.append((re.compile(pattern + "$"), mark.group(1), own, where, open_ended or dynamic))
    return files, builders, uncited, checks, after


def matching(builders, check):
    """🎯️ The builders of the most specific id pattern that names `check`, else those of the family below it, else those of the longest stem the check appends to."""
    size = lambda b: len(re.sub(r"\{[^}]*\}", "", b[1]))
    exact = [b for b in builders if b[0].match(check)]
    if exact:
        best = max(map(size, exact))
        return "exact", [b for b in exact if size(b) == best]
    parts = lambda b: re.sub(r"\{[^}]*\}", "{}", b[1]).split(".")
    below = lambda b: any(re.fullmatch(re.escape(".".join(parts(b)[:k])).replace(r"\{\}", "[^.]+"), check) for k in range(2, len(parts(b))))
    family = [b for b in builders if below(b)]
    if family:
        return "family", family
    stems = [b for b in builders if re.match(b[0].pattern[:-1] + r"\.", check)]
    longest = max(map(size, stems), default=0)
    return "stem", [b for b in stems if size(b) == longest]


def annex_of(path):
    try:
        return json.load(open(path, encoding="utf8")).get("annex")
    except (OSError, ValueError, AttributeError):
        return None


def rows(artifact, builders):
    out, total, unresolved, open_rows, families = [], 0, [], [], []
    for feature in sorted(artifact.rglob("🥒️.feature")):
        text = feature.read_text(encoding="utf8")
        if 'When the check "<check>" is evaluated' not in text:
            continue
        head = None
        subset = feature.parents[2]
        for line in text.splitlines():
            line = line.strip()
            if line.startswith("Scenario"):
                head = None
            if not line.startswith("|"):
                continue
            cells = [c.strip() for c in line.strip("|").split("|")]
            if head is None:
                head = cells
                continue
            row = dict(zip(head, cells))
            if row.get("status") != "pass":
                continue
            total += 1
            rest = row["fixture"].split("://", 1)[1]
            fixture = next((b / rest for b in (subset / "🧪️tests/🧫️fixtures", subset, feature.parent, NORM) if (b / rest).is_file()), None)
            annex = annex_of(fixture) if fixture else None
            kind, found = matching(builders, row["check"])
            if not found:
                unresolved.append(row["check"])
                open_rows.append(row["id"])
                continue
            if kind == "family":
                families.append("%s %s" % (row["id"], row["check"]))
            open_ids = sorted(set().union(*(b[2] for b in found)) & (UNVERIFIED.get(annex) or ANY))
            if not open_ids and (kind == "stem" or any(b[4] for b in found)):
                open_rows.append(row["id"])
            if open_ids:
                out.append({"row": row["id"], "check": row["check"], "kind": kind, "annex": annex, "unverified": open_ids, "function": sorted({b[3] for b in found})[:3]})
    return out, total, sorted(set(unresolved)), open_rows, families


def tests(files, builders):
    out = []
    for path in files:
        if not any("🧪️" in part for part in path.parts):
            continue
        for name, body, _ in functions(path):
            if not re.search(r"assert\w*!\s*\((?:[^;]|;(?!\s*\n))*?CheckStatus::Pass\b", body) or re.search(r"assert_ne!\s*\([^;]*CheckStatus::Pass", body):
                continue
            annex = "De" if "AnnexChoice::De" in body and "AnnexChoice::En" not in body else "En" if "AnnexChoice::En" in body and "AnnexChoice::De" not in body else None
            hits = {}
            for check in set(CHECK_ID.findall(body)):
                _, found = matching(builders, check.rstrip("."))
                open_ids = sorted(set().union(set(), *(b[2] for b in found)) & (UNVERIFIED.get(annex) or ANY))
                if open_ids:
                    hits[check] = open_ids
            if hits:
                out.append({"test": name, "file": str(path.relative_to(ROOT)), "annex": annex, "checks": hits})
    return out


result = {}
for artifact in sorted((NORM / "🗿️artifacts").iterdir()):
    if not artifact.is_dir():
        continue
    name = re.sub(r"^[^a-z0-9]+", "", artifact.name)
    files, builders, uncited, checks, after = analyse(artifact)
    found, total, unresolved, open_rows, families = rows(artifact, builders)
    state = collections.Counter()
    for keys, dynamic in checks.values():
        blocked = {annex: bool(keys & UNVERIFIED[annex]) for annex in ("En", "De")}
        state["blocked" if all(blocked.values()) else "blockedInOneAnnex" if any(blocked.values()) else "undecided" if dynamic else "canPass"] += 1
    result[name] = {"checkStates": state, "keys": collections.Counter(k for keys, _ in checks.values() for k in keys & ANY), "checkIds": len({b[1] for b in builders}), "readNotCited": uncited, "passRows": total, "passRowsCitingUnverified": found, "unresolvedPassChecks": unresolved, "passRowsUndecided": open_rows, "passRowsNamingAFamily": families, "testsAssertingPass": tests(files, builders), "citedAfterBuild": after}
json.dump(result, sys.stdout, ensure_ascii=False, indent=1)
