"""🔁️ Independent oracle of the build graph laws. It reads the fixture worlds and computes the verdicts with its own code:
globs are intersected by exhaustive witness search over regular expressions (no segment automaton), cycles by a recursive
Tarjan and a breadth-first shortest cycle. usage: python3 -I 🐍️.py <fixtures.json> [--edges <edges.json>]
With --edges the oracle only reads a list of {from,to} pairs and prints their strongly connected sets (used on the real tables)."""
import itertools
import json
import re
import sys

sys.setrecursionlimit(200000)


def braces(text):
    m = re.search(r"\{([^{}]*,[^{}]*)\}", text)
    if not m:
        return [text]
    out = []
    for part in m.group(1).split(","):
        out += braces(text[: m.start()] + part + text[m.end():])
    return out


def segments(text, root=None):
    if root is not None:
        text = re.sub(r"\{(projectRoot|workspaceRoot)\}", lambda m: root if m[1] == "projectRoot" else "", text)
    out = []
    for part in text.split("/"):
        if part in ("", "."):
            continue
        if part == "..":
            if out:
                out.pop()
        else:
            out.append(part)
    return out


def wild(part):
    return "*" in part or "?" in part


def literal_prefix(shape):
    out = []
    for part in shape:
        if part == "**" or wild(part):
            break
        out.append(part)
    return out


def probe(shape):
    return "/".join(literal_prefix(shape) + ["x"])


def shapes(raw, root, files):
    out = []
    for text in braces(raw):
        shape = segments(text, root)
        out.append(shape)
        last = shape[-1] if shape else None
        if last is None:
            out.append(["**"])
        elif last != "**" and not wild(last) and "/".join(shape) not in files and not re.match(r"^[^.].*\.[A-Za-z0-9]{1,8}$", last):
            out.append(shape + ["**"])
    return out


def segment_regex(part):
    return "".join("[^/]*" if c == "*" else "[^/]" if c == "?" else re.escape(c) for c in part)


def path_regex(shape):
    pieces = []
    for part in shape:
        pieces.append("(?:[^/]+/)*" if part == "**" else segment_regex(part) + "/")
    return re.compile("^" + "".join(pieces) + "$")


def intersects(a, b):
    ra, rb = path_regex(a), path_regex(b)
    words = {"x"}
    for part in list(a) + list(b):
        if part == "**":
            continue
        if wild(part):
            words |= {part.replace("*", "").replace("?", "x"), part.replace("*", "x").replace("?", "x")}
        else:
            words.add(part)
    words = sorted(words)
    limit = max(sum(p != "**" for p in a), sum(p != "**" for p in b)) + 1
    for size in range(limit + 1):
        for combo in itertools.product(words, repeat=size):
            candidate = "/".join(combo) + "/"
            if ra.match(candidate) and rb.match(candidate):
                return True
    return False


def sample(shape):
    return ["x" if part == "**" else part.replace("*", "x").replace("?", "x") for part in shape]


def expand_inputs(project, target, world):
    positive, negative = [], []
    files = set(world["files"])

    def walk(entry, negated, seen):
        if not isinstance(entry, str) or entry.startswith("^"):
            return
        if entry.startswith("!"):
            return walk(entry[1:], True, seen)
        if "/" in entry or "{" in entry:
            (negative if negated else positive).extend(shapes(entry, project["root"], files))
            return
        body = project.get("namedInputs", {}).get(entry) or world["namedInputs"].get(entry)
        if body is None or entry in seen:
            return
        for item in body:
            walk(item, negated, seen + [entry])

    for entry in target.get("inputs", []):
        walk(entry, False, [])
    return positive, negative


def name_match(pattern, text):
    return re.fullmatch(".*".join(re.escape(p) for p in pattern.split("*")), text) is not None


def tasks_of(world):
    return {p["name"] + ":" + t: (p, t, v) for p in world["projects"] for t, v in p["targets"].items()}


def edges_of(world):
    tasks = tasks_of(world)
    files, ignored = set(world["files"]), set(world["ignored"])
    by_name = {p["name"]: p for p in world["projects"]}
    out = {}
    adjacent = {}
    for row in world["dependencies"]:
        adjacent.setdefault(row["from"], []).append(row["to"])
    for p in world["projects"]:
        for name in p.get("implicitDependencies", []):
            if name in by_name:
                adjacent.setdefault(p["root"], []).append(by_name[name]["root"])

    def upstream(origin, pattern):
        found, seen, queue = [], {origin["root"]}, list(adjacent.get(origin["root"], []))
        while queue:
            directory = queue.pop(0)
            if directory in seen:
                continue
            seen.add(directory)
            hit = False
            for q in world["projects"]:
                if q["root"] == directory:
                    for t in q["targets"]:
                        if name_match(pattern, t):
                            found.append(q["name"] + ":" + t)
                            hit = True
            if not hit:
                queue += adjacent.get(directory, [])
        return found

    def put(source, target, kind):
        if source != target:
            out.setdefault((source, target, kind), True)

    for ident, (p, t, v) in tasks.items():
        for entry in v.get("dependsOn", []):
            row = {"target": entry} if isinstance(entry, str) else entry
            pattern, owner, up = row["target"], p["name"], row.get("dependencies") is True or row.get("projects") == "dependencies"
            if pattern.startswith("^"):
                pattern, up = pattern[1:], True
            elif isinstance(entry, str) and ":" in pattern and pattern.split(":")[0] in by_name:
                owner, pattern = pattern.split(":", 1)
            if up:
                for other in upstream(p, pattern):
                    put(ident, other, "dependsOn")
            else:
                owners = [row["projects"]] if isinstance(row.get("projects"), str) and row["projects"] != "self" else row["projects"] if isinstance(row.get("projects"), list) else [owner]
                for o in owners:
                    if o in by_name:
                        for tt in by_name[o]["targets"]:
                            if name_match(pattern, tt):
                                put(ident, o + ":" + tt, "dependsOn")
    visible = {}
    for ident, (p, t, v) in tasks.items():
        visible[ident] = [s for text in v.get("outputs", []) if not text.startswith("!") for s in shapes(text, p["root"], files) if probe(s) not in ignored]
    for producer, outs in visible.items():
        for consumer, (p, t, v) in tasks.items():
            if consumer == producer:
                continue
            positive, negative = expand_inputs(p, v, world)
            for o in outs:
                if any(intersects(o, i) for i in positive) and not any(intersects(n, sample(o)) for n in negative):
                    put(consumer, producer, "output-feeds-input")
    for r in world["recipes"]:
        ident = r["directory"] + "#" + " ".join(r["command"])
        script = "/".join(segments(r["directory"] + "/" + r["script"]))
        command = "repo ./📜️script.ts " + " ".join(r["command"])
        for p in world["projects"]:
            if p["root"] == r["directory"]:
                for t, v in p["targets"].items():
                    if "cargoToolchain" in v.get("inputs", []):
                        put(p["name"] + ":" + t, ident, "preparation")
            if p["root"] == "/".join(script.split("/")[:-1]):
                for t, v in p["targets"].items():
                    if v.get("command") == command:
                        put(ident, p["name"] + ":" + t, "preparation")
    return sorted(out)


def components(pairs):
    graph = {}
    for a, b in pairs:
        graph.setdefault(a, []).append(b)
        graph.setdefault(b, [])
    index, low, stack, on, found, counter = {}, {}, [], set(), [], [0]

    def visit(v):
        index[v] = low[v] = counter[0]
        counter[0] += 1
        stack.append(v)
        on.add(v)
        for w in graph[v]:
            if w not in index:
                visit(w)
                low[v] = min(low[v], low[w])
            elif w in on:
                low[v] = min(low[v], index[w])
        if low[v] == index[v]:
            comp = []
            while True:
                w = stack.pop()
                on.discard(w)
                comp.append(w)
                if w == v:
                    break
            if len(comp) > 1 or v in graph[v]:
                found.append(sorted(comp))

    for v in sorted(graph):
        if v not in index:
            visit(v)
    result = []
    for comp in sorted(found):
        best = None
        for start in comp:
            dist, queue = {start: 0}, [start]
            for node in queue:
                for w in sorted(graph[node]):
                    if w == start:
                        if best is None or dist[node] + 1 < best:
                            best = dist[node] + 1
                    elif w in comp and w not in dist:
                        dist[w] = dist[node] + 1
                        queue.append(w)
        result.append({"component": comp, "length": best})
    return result


def narrow(world):
    tasks, files = tasks_of(world), set(world["files"])
    ignored, sorted_files = set(world["ignored"]), sorted(world["files"])
    found = set()
    outs = {}
    for ident, (p, t, v) in tasks.items():
        outs[ident] = [(s, probe(s) in ignored) for text in v.get("outputs", []) if not text.startswith("!") for s in shapes(text, p["root"], files)]
    for a, b in itertools.combinations(sorted(tasks), 2):
        if any(intersects(x, y) for x, _ in outs[a] for y, _ in outs[b]):
            found.add("output-overlaps-output|%s|%s" % (a, b))
    for ident, (p, t, v) in tasks.items():
        own_pos, own_neg = expand_inputs(p, v, world)
        for shape, hidden in outs[ident]:
            if hidden:
                continue
            inner = shape[:-1]
            if shape and shape[-1] == "**" and not any(wild(s) for s in inner):
                for other, (q, tt, vv) in tasks.items():
                    if other != ident and any(literal_prefix(i)[: len(inner)] == inner and len(literal_prefix(i)) >= len(inner) for i in expand_inputs(q, vv, world)[0]):
                        found.add("output-wraps-inputs|%s|%s" % (ident, other))
            if any(intersects(shape, i) for i in own_pos) and not any(intersects(n, sample(shape)) for n in own_neg):
                found.add("output-feeds-own-input|%s|" % ident)
            if len(literal_prefix(shape)) < len(shape) and any(intersects(shape, f.split("/")) for f in sorted_files):
                found.add("output-parent-of-source|%s|" % ident)
    return sorted(found)


def preparation(world, executor):
    files, found = set(world["files"]), []
    by_root = {p["root"]: p for p in world["projects"]}
    for r in world["recipes"]:
        ident = r["directory"] + "#" + " ".join(r["command"])
        script = "/".join(segments(r["directory"] + "/" + r["script"]))
        if script not in files:
            found.append("preparation-script-missing|" + ident)
            continue
        if r["command"][0] not in world["scripts"].get(script, []):
            found.append("preparation-command-unregistered|" + ident)
            continue
        project = by_root.get("/".join(script.split("/")[:-1]))
        command = "repo ./📜️script.ts " + " ".join(r["command"])
        match = [(t, v) for t, v in (project["targets"].items() if project else []) if v.get("command") == command]
        if not match:
            found.append("preparation-target-missing|" + ident)
            continue
        declared = sorted({"/".join(segments(o, project["root"])) for o in match[0][1].get("outputs", []) if not o.startswith("!")})
        if not declared:
            found.append("preparation-result-undeclared|" + ident)
            continue
        published = sorted({"/".join(segments(o)) for o in executor.get(ident, declared)})
        if published != declared:
            found.append("preparation-result-mismatch|" + ident)
    return sorted(found)


def verdict(case):
    world = case["world"]
    edges = edges_of(world)
    return {
        "edges": ["%s|%s|%s" % e for e in edges],
        "cycles": components([(a, b) for a, b, _ in edges]),
        "outputs": narrow(world),
        "preparation": preparation(world, case.get("executor", {})),
    }


if __name__ == "__main__":
    if "--edges" in sys.argv:
        rows = json.load(open(sys.argv[sys.argv.index("--edges") + 1], encoding="utf8"))
        print(json.dumps(components([(r["from"], r["to"]) for r in rows])))
    else:
        cases = json.load(open(sys.argv[1], encoding="utf8"))["cases"]
        print(json.dumps({c["id"]: verdict(c) for c in cases}))
