"""🔮️ Independent oracle of the tool check vectors (standard library): the same walk with its own reading of the few source forms the vectors use."""
import json
import posixpath
import re
import sys

IMPORT = re.compile(r'(?m)^\s*import\s+(?:\{([^}]*)\}\s+from\s+)?"([^"]+)"|import\("([^"]+)"\)')
URL = re.compile(r'new URL\(("[^"]+"|[\w.]+), import\.meta\.url\)')
EXPORT = re.compile(r"(?m)^export\s+(?:async\s+)?(?:function|const)\s+(\w+)")


def line(text, at):
    return text.count("\n", 0, at) + 1


def resolve(importer, specifier):
    return posixpath.normpath(posixpath.join(posixpath.dirname(importer), specifier))


def references(path, text):
    for match in IMPORT.finditer(text):
        specifier = match[2] or match[3]
        if specifier.startswith("."):
            yield specifier, line(text, match.start(2) if match[2] else match.start(3)), False
    for match in URL.finditer(text):
        if match[1].startswith('"'):
            yield match[1][1:-1], line(text, match.start()), True


def check(case, files):
    last, given = case["last"], set(case["members"])
    members = given - {p for p in case.get("same", []) if p in files}
    importers = lambda target: [p for p, imports in last.items() if target in imports.values()]
    queue = [p for m in sorted(members) for p in (importers(m) if m not in files else [m] if m in last else [])]
    parents, queued = {}, set(queue)
    seen, via, findings, walked = set(), {}, [], []
    finding = lambda kind, path, at, target=None: findings.append({"kind": kind, "path": path, "line": at, "target": target, "importerGiven": path in given, "targetGiven": target in given})
    while queue:
        path = queue.pop(0)
        if path in seen or path not in files:
            seen.add(path)
            continue
        seen.add(path)
        walked.append(path)
        text = files[path]
        if text.count("{") != text.count("}"):
            finding("parse", path, text.rstrip().count("\n") + 1)
            continue
        computed = [m for m in URL.finditer(text) if not m[1].startswith('"')]
        if computed:
            finding("undeclared-site", path, line(text, computed[0].start()))
        for specifier, at, lenient in references(path, text):
            target = resolve(path, specifier)
            if target not in files:
                if not lenient:
                    finding("missing-target", path, at, target)
            elif target in members or target not in last:
                via.setdefault(target, (path, at))
                if target not in queued:
                    queued.add(target)
                    queue.append(target)
                    if target not in given:
                        parents[target] = path
    for path in walked:
        declared = EXPORT.findall(files[path])
        if len(declared) != len(set(declared)) and path in via:
            finding("unloadable-kind", via[path][0], via[path][1], path)
    checked = set(walked) | {p for m in members for p in importers(m) if p in files}
    for path in checked:
        for match in IMPORT.finditer(files[path]):
            if match[1] is None:
                continue
            target = resolve(path, match[2])
            if target in files:
                names = set(EXPORT.findall(files[target]))
                for name in (part.strip() for part in match[1].split(",")):
                    if name and name not in names:
                        finding("missing-export", path, line(files[path], match.start(1)), target)
    bad = {p for p in walked if len(EXPORT.findall(files[p])) != len(set(EXPORT.findall(files[p])))}
    outside = lambda p: p not in given and (p not in last or p in bad)

    def placed(row):
        chain = [row["path"]]
        while chain[0] in parents:
            chain.insert(0, parents[chain[0]])
        if len(chain) == 1 and row["path"] not in given and row["target"] in given and row["path"] not in seen:
            chain.insert(0, row["target"])
        branch = next((p for p in chain if outside(p)), None)
        if branch is None and row["kind"] != "missing-target" and row["target"] is not None and outside(row["target"]):
            branch = row["target"]
        full = chain + [row["target"]] if row["kind"] == "unloadable-kind" and row["target"] else chain
        return {**row, "distance": len(chain) - 1, "chain": full, "branch": branch}

    return sorted(map(placed, findings), key=lambda row: (row["distance"], *key(row)))


def fold(findings):
    rows, branches = [], {}
    for row in findings:
        if row["branch"] in branches:
            branches[row["branch"]]["behind"] += 1
            continue
        shown = {"path": row["path"], "line": row["line"], "kind": row["kind"], "behind": 0, "chain": row["chain"]}
        rows.append(shown)
        if row["branch"] is not None:
            branches[row["branch"]] = shown
    return rows


def bare(findings):
    return sorted(({k: v for k, v in row.items() if k not in ("distance", "chain", "branch")} for row in findings), key=key)


def key(row):
    return (row["path"], row["line"], row["kind"], row["target"] or "")


def judged(case):
    found = check(case, case["files"])
    if "live" in case:
        known = {(row["kind"], row["path"], row["target"]) for row in check(case, case["live"])}
        found = [{**row, "alreadyOnLive": (row["kind"], row["path"], row["target"]) in known} for row in found]
    return found


def verdict(findings, release):
    if not findings:
        return {"kind": "passed", "reason": "passed"}
    return {"kind": "passed", "reason": "byHand"} if release and release.strip() else {"kind": "red", "reason": "red"}


vectors = json.load(open(sys.argv[1], encoding="utf-8"))
failures = [[c["id"], judged(c)] for c in vectors["cases"] if bare(judged(c)) != sorted(c["findings"], key=key)]
failures += [["shown " + c["id"], fold(judged(c))] for c in vectors["cases"] if "shown" in c and fold(judged(c)) != c["shown"]]
failures += [["verdict", v] for v in vectors["verdicts"] if verdict(v["findings"], v["release"]) != v["verdict"]]
json.dump({"cases": len(vectors["cases"]) + len(vectors["verdicts"]), "failures": failures}, sys.stdout, ensure_ascii=False)
