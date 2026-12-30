"""🧷 Points references of the synthetic EN 1993 mutation documents that name no row to an existing row, at the exact position in the text. Dry run without `--apply`; a second run changes nothing. Usage: en1993-fix-synthetic-references.py <any-root> [--apply]"""
import collections, json, os, re, sys

ROOT, APPLY = sys.argv[1], "--apply" in sys.argv
TARGETS = {"memberId": ["members"], "sectionId": ["sections"], "materialId": ["materials"], "webMaterialId": ["materials"], "loadCaseId": ["loadCases"], "maxCaseId": ["loadCases"], "minCaseId": ["loadCases"], "jointId": ["joints"], "detailId": ["fatigueDetails"], "startNodeId": ["frameNodes"], "endNodeId": ["frameNodes"]}
SPECIAL = {("formingGains", "memberId"): ["coldFormedMembers"], ("fastenedJoints", "memberId"): ["coldFormedMembers", "members"]}
WANTED = {
    ("sectionId", "unknown"): "duplicate", ("materialId", "unknown"): "duplicate", ("memberId", "unknown"): "member", ("loadCaseId", "unknown"): "case",
    ("memberId", "member-1"): "member", ("memberId", "cold-1"): "cold", ("memberId", ""): "cold", ("detailId", "fatigue-1"): "fatigue",
    ("maxCaseId", "lm-max"): "case", ("minCaseId", "lm-min"): "case", ("materialId", "steel-s355"): "duplicate",
}
TOKEN = re.compile(r'\s*("(?:[^"\\]|\\.)*"|[\[\]{},:]|[^\s\[\]{},:]+)')


def strings(text):
    """Every string leaf as (path, value, start, end)."""
    stack, key, at, out, expect = [], None, 0, [], False
    while m := TOKEN.match(text, at):
        token, at = m[1], m.end()
        if token in "{[":
            stack.append([token, key]); key = None; expect = token == "{"
        elif token in "}]":
            stack.pop(); key = None; expect = False
        elif token == ",":
            expect = stack[-1][0] == "{"; key = None
        elif token == ":":
            expect = False
        elif token[0] == '"' and expect:
            key = json.loads(token)
        elif token[0] == '"':
            out.append(([k for _, k in stack if k] + [key], json.loads(token), m.start(1), m.end(1)))
    return out


def documents(tree):
    if isinstance(tree, dict):
        if isinstance(tree.get("members"), list) and "loadCases" in tree:
            yield tree
        else:
            for v in tree.values():
                yield from documents(v)
    elif isinstance(tree, list):
        for v in tree:
            yield from documents(v)


def reference(path):
    key = path[-1]
    if key is None:
        return None
    if key.startswith("new") and key.endswith("Id"):
        key = key[3].lower() + key[4:]
    if key not in TARGETS or "bridgeFatigue" in path and key == "detailId":
        return None
    collection = next((p for p in path if p and (p, key) in SPECIAL), None)
    return key, SPECIAL.get((collection, key), TARGETS[key])


def main():
    changed, kinds, left = {}, collections.Counter(), collections.defaultdict(set)
    for root in ("/🧪️tests/🧫️fixtures/🧬️mutations",):
        for folder, _, files in os.walk(ROOT + root):
            texts = {f: open(os.path.join(folder, f), encoding="utf-8").read() for f in files if f.endswith(".json") and ".outcome" not in f}
            whole = {f: list(documents(json.loads(t))) for f, t in texts.items()}
            ids = collections.defaultdict(set)
            for docs in whole.values():
                for d in docs:
                    for c, rows in d.items():
                        if isinstance(rows, list):
                            ids[c] |= {r["id"] for r in rows if isinstance(r, dict) and "id" in r}
            if not any(whole.values()):
                continue
            fixes = {}
            for f, text in texts.items():
                if whole[f]:
                    for path, value, _, _ in strings(text):
                        ref = reference(path)
                        if ref and not (value == "" and ref[0] == "webMaterialId") and not any(value in ids[t] for t in ref[1]):
                            new = WANTED.get((ref[0], value))
                            if new and any(new in ids[t] for t in ref[1]):
                                fixes[(ref[0], value)] = new
                            else:
                                left[(ref[0], value)].add(os.path.relpath(folder, ROOT + root))
            for f, text in texts.items():
                out, at = [], 0
                for path, value, start, end in strings(text):
                    ref = reference(path)
                    new = fixes.get((ref[0], value)) if ref else None
                    if new and (whole[f] or f != "🔣️.outcome.json"):
                        out += [text[at:start], json.dumps(new, ensure_ascii=False)]; at = end
                        kinds[(ref[0], value, new, "document" if whole[f] else f.split(".")[-2])] += 1
                if out:
                    changed[os.path.join(folder, f)] = "".join(out) + text[at:]
                    json.loads(changed[os.path.join(folder, f)])
    for key, count in kinds.most_common():
        print(count, *key)
    print("files", len(changed)); print("left:")
    for key, where in left.items():
        print(" ", *key, len(where), sorted(where)[:3])
    if APPLY:
        for path, new in changed.items():
            with open(path + ".new", "w", encoding="utf-8") as out:
                out.write(new)
            os.replace(path + ".new", path)
        print("applied")


main()
