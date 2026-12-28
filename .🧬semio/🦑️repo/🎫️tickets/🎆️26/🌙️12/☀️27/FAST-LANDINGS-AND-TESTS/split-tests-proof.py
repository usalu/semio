"""Proves `split-tests-stage` complete against the bases it records: same test names, none twice, none lost; lists every other line that changed. Run: python3 split-tests-proof.py"""
import collections, json, os, re, sys

STAGE = os.path.expanduser("~/.local/share/semio/split-tests-stage")
stage = json.load(open(STAGE + "/stage.json", encoding="utf8"))
ROOTS = [STAGE + "/tree", os.path.expanduser("~/.local/share/semio/b7-2-source-stage/tree"), os.path.expanduser("~/.local/share/semio/round-record-5a8-stage/tree"), os.path.expanduser("~/.local/share/semio/5a8-1-stage/tree"), "/Users/ueli/Documents/semio"]
LITERAL = re.compile(r'(?:(?<![\w.])test\(|registerIsolatedBuildTestV1\(import\.meta\.path,\s*)"((?:[^"\\]|\\.)*)"(\s*\+\s*vector\.id)?')
LOOP = re.compile(r"for ?\(const vector of fixture\.(\w+)(\.filter\(\(row:any\)=>(!?)row\.accepted\))?\)")
TEMPLATE = re.compile(r"(?:test\(|const name=)`([^`$]*)\$\{vector\.id\}`")


def text(path):
    for root in ROOTS:
        if os.path.isfile(os.path.join(root, path)):
            return open(os.path.join(root, path), encoding="utf8").read()
    raise SystemExit("missing " + path)


def names(source, fixtures):
    out, loop = [], None
    for line in source.split("\n"):
        found = LOOP.search(line)
        if found:
            rows = fixtures[found.group(1)]
            loop = [row for row in rows if found.group(2) is None or bool(row["accepted"]) != (found.group(3) == "!")]
        for template in TEMPLATE.finditer(line):
            if "accepted)test(name" in line or found or line.startswith(("for(", "for (")):
                out += [template.group(1) + row["id"] for row in loop]
        for literal in LITERAL.finditer(line):
            name = json.loads('"' + literal.group(1) + '"')
            out += [name + row["id"] for row in loop] if literal.group(2) else [name]
    return out


def lines(source):
    out = []
    for line in source.split("\n"):
        line = re.sub(r"\}\s*,\s*[0-9][0-9_]*\s*\)\s*;?\s*$", "});", line.rstrip())
        line = re.sub(r"(\.\./|\./)+", "", line)
        line = re.sub(r"^export ", "", line)
        if line and not line.startswith(("import ", "import{")) and line != "setDefaultTimeout(hang);":
            out.append(line)
    return out


failed = False
NEW = ["a claim of a holder that never renews passes to the next one when its time to live of 30000 ms ends, not earlier and not later", "a parked unit whose claim is never answered is given up at the park bound of 5000 ms, not earlier and not later", "an unanswered lookup is given up at the lookup deadline of 3000 ms, not earlier and not later", "the contract's timeout of 1000 ms cuts the lookup and the claim, and a longer one of 2000 ms leaves the claim its 1500 ms", "a holder that never delivers is overtaken at the wait bound of 30000 ms, not earlier and not later"]
for old in stage["deletes"]:
    folder = os.path.dirname(old)
    new = sorted(p for p in stage["bases"] if p.startswith(folder + "/") and p.endswith("🟦️.ts") and p not in stage["deletes"] and "/🦀️cargo/🟦️.ts" != p[len(folder):])
    shared = folder + "/🧫️fixtures/🔣️.json"
    fixtures = json.loads(text(shared)) if any(os.path.isfile(os.path.join(root, shared)) for root in ROOTS) else {}
    base = open(f"{STAGE}/base/{stage['bases'][old]}", encoding="utf8").read()
    before = collections.Counter(names(base, fixtures))
    per = {p: names(text(p), fixtures) for p in new if "/🧰️kit/" not in p}
    after = collections.Counter(n for rows in per.values() for n in rows)
    twice = [n for n, c in (before + collections.Counter()).items() if c > 1] + [n for n, c in after.items() if c > 1]
    lost, added = list((before - after).elements()), [n for n in (after - before).elements() if n not in NEW]
    declared = [n for n in (after - before).elements() if n in NEW]
    ok = not (twice or lost or added)
    failed |= not ok
    print(f"{'OK  ' if ok else 'FAIL'} {old.split('/📚️library/')[-1].split('/📦️artifacts/')[-1]}: {sum(before.values())} tests before, {sum(after.values())} after, lost {len(lost)}, added {len(added)}, twice {len(twice)}" + (f", new by declaration {len(declared)}" if declared else ""))
    for p, rows in per.items():
        print(f"       {len(rows):3} {p.split('/')[-2]}")
    for n in lost + added + twice:
        print("     !", n)
    gone = collections.Counter(lines(base)) - collections.Counter(l for p in new for l in lines(text(p)))
    came = collections.Counter(l for p in new for l in lines(text(p))) - collections.Counter(lines(base))
    if "--lines" in sys.argv:
        for mark, rows in (("-", gone), ("+", came)):
            for line, count in rows.items():
                print(f"     {mark}{count if count > 1 else ''} {line[:220]}")
sys.exit(1 if failed else 0)
