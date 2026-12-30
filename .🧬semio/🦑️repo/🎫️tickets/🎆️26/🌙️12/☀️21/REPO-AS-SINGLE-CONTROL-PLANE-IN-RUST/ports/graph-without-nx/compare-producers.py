"""🆚️ Counts where two graph documents differ: per withheld project (whole row), per project, per named input group and per target field, and lists every task dependency cycle of each document with its path.

usage: python3 -I compare-producers.py typescript.json native.json [report.json [generated-dependencies.inexact.json]]
       python3 -I compare-producers.py --case compare-producers.case.json
"""
import collections
import json
import os
import sys

LIMIT = 1000
sys.setrecursionlimit(20000)


def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False)


def projects(document):
    graph = document.get("graph", document)
    rows = graph.get("nodes") or graph["projects"]
    return {name: row.get("data", row) for name, row in rows.items()}


def parts(project):
    for group, inputs in (project.get("namedInputs") or {}).items():
        yield f"namedInputs.{group}", inputs
    for target, row in (project.get("targets") or {}).items():
        yield f"targets.{target}", None
        for field, value in row.items():
            yield f"targets.{target}.{field}", value
    for field, value in project.items():
        if field not in ("namedInputs", "targets"):
            yield field, value


def notices(document):
    graph = document.get("graph", document)
    return {row["root"]: row for row in graph.get("unavailable") or graph.get("catalogueUnavailable") or []}


def compare(oracle, subject):
    held, built = notices(oracle), notices(subject)
    rows = [{"project": root, "part": "catalogueUnavailable", "kind": "extra" if root not in held else "missing" if root not in built else "value"}
            for root in sorted(set(held) | set(built)) if canonical(held.get(root)) != canonical(built.get(root))]
    oracle, subject = projects(oracle), projects(subject)
    for name in sorted(set(oracle) | set(subject)):
        if name not in oracle or name not in subject:
            rows.append({"project": name, "part": "project", "kind": "missing" if name in oracle else "extra"})
            continue
        left, right = dict(parts(oracle[name])), dict(parts(subject[name]))
        for part in sorted(set(left) | set(right)):
            if part not in left or part not in right:
                rows.append({"project": name, "part": part, "kind": "missing" if part in left else "extra"})
            elif canonical(left[part]) != canonical(right[part]):
                reordered = isinstance(left[part], list) and isinstance(right[part], list) and sorted(map(canonical, left[part])) == sorted(map(canonical, right[part]))
                rows.append({"project": name, "part": part, "kind": "order" if reordered else "value"})
    return rows


def group(part):
    words = part.split(".")
    return words[0] + ".*." + words[2] if words[0] == "targets" and len(words) > 2 else "targets.*" if words[0] == "targets" else part


def tasks(document):
    graph, rows = document.get("graph", document), projects(document)
    needs = graph.get("dependencies") or {}
    edges = {}
    for name, project in rows.items():
        upstream = [row["target"] for row in needs.get(name, [])] or [row if isinstance(row, str) else row["target"] for row in project.get("dependencies") or []]
        for target, row in (project.get("targets") or {}).items():
            found = edges.setdefault(f"{name}:{target}", set())
            for entry in row.get("dependsOn") or []:
                if isinstance(entry, str):
                    if entry.startswith("^"):
                        owners, wanted = upstream, entry[1:]
                    elif entry.rpartition(":")[0]:
                        owners, wanted = [entry.rpartition(":")[0]], entry.rpartition(":")[2]
                    else:
                        owners, wanted = [name], entry
                else:
                    owners, wanted = entry.get("projects", "self"), entry["target"]
                    owners = upstream if owners == "dependencies" or entry.get("dependencies") else [name] if owners == "self" else [owners] if isinstance(owners, str) else owners
                found.update(f"{owner}:{wanted}" for owner in owners if wanted in (rows.get(owner, {}).get("targets") or {}))
    return edges


def cycles(edges, limit):
    found, order = [], {task: index for index, task in enumerate(sorted(edges))}
    for start in sorted(edges):
        back = collections.defaultdict(set)
        for task in edges:
            for next_task in edges[task]:
                back[next_task].add(task)
        reaching, pending = {start}, [start]
        while pending:
            for task in back[pending.pop()]:
                if task not in reaching and order[task] > order[start]:
                    reaching.add(task)
                    pending.append(task)
        blocked, waiting, path = set(), collections.defaultdict(set), []

        def release(task):
            blocked.discard(task)
            while waiting[task]:
                held = waiting[task].pop()
                if held in blocked:
                    release(held)

        def walk(task):
            closed = False
            path.append(task)
            blocked.add(task)
            following = sorted(next_task for next_task in edges[task] if next_task in reaching)
            for next_task in following:
                if len(found) >= limit:
                    break
                if next_task == start:
                    found.append(path + [start])
                    closed = True
                elif next_task not in blocked and walk(next_task):
                    closed = True
            if closed:
                release(task)
            else:
                for next_task in following:
                    waiting[next_task].add(task)
            path.pop()
            return closed

        if len(found) < limit:
            walk(start)
    return found


def load(path):
    with open(path, encoding="utf-8") as file:
        return json.load(file)


if sys.argv[1] == "--case":
    case = load(sys.argv[2])
    for side, expected in case["cycles"].items():
        assert cycles(tasks(case[side]), LIMIT) == expected, cycles(tasks(case[side]), LIMIT)
    assert compare(case["typescript"], case["native"]) == case["differences"], compare(case["typescript"], case["native"])
    print("case holds")
else:
    documents = {"typescript": load(sys.argv[1]), "native": load(sys.argv[2])}
    for side, document in documents.items():
        loops = cycles(tasks(document), LIMIT)
        print(f"{side} cycles={len(loops)}{' (limit reached, more exist)' if len(loops) == LIMIT else ''}")
        for loop in loops:
            print("    " + " -> ".join(loop))
    rows = compare(documents["typescript"], documents["native"])
    print(f"differences={len(rows)} projects={len({row['project'] for row in rows})}")
    for (part, kind), count in collections.Counter((group(row["part"]), row["kind"]) for row in rows).most_common():
        print(f"{count:7} {kind:8} {part}")
    known = load(os.path.join(os.path.dirname(os.path.abspath(__file__)), "generated-dependencies", "url-text-paths.json"))
    widening = [row["file"] for row in known["files"] if row["widensWalk"]]
    print(f"known larger closure: URL paths read from text in {len(known['files'])} files, {len(widening)} can widen a walk, differences expected from them: {known['differencesExpected']}")
    for row in known["files"]:
        print(f"    {'widens ' if row['widensWalk'] else ''}{row['file']}")
    if len(sys.argv) > 4:
        inexact = load(sys.argv[4])
        targets = collections.Counter(line.split(": ", 1)[1].split(" ", 2)[0] for line in inexact)
        print(f"inexact walks: {len(inexact)} reasons on {len({line.split(': ', 1)[0] for line in inexact})} targets")
        for reason, count in targets.most_common():
            print(f"{count:7} {reason}")
    if len(sys.argv) > 3:
        with open(sys.argv[3], "w", encoding="utf-8") as file:
            json.dump(rows, file, ensure_ascii=False, indent=1)
