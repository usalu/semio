import json, sys

def waves(dependencies):
    ids = set(dependencies)
    graph = {i: [d for d in dependencies[i] if d in ids and d != i] for i in ids}
    depth = {}
    def visit(i, seen=()):
        if i in depth:
            return depth[i]
        if i in seen:
            raise ValueError("cycle")
        depth[i] = max([-1] + [visit(d, seen + (i,)) for d in graph[i]]) + 1
        return depth[i]
    for i in sorted(graph):
        visit(i)
    out = []
    for i in sorted(graph):
        while len(out) <= depth[i]:
            out.append([])
        out[depth[i]].append(i)
    return out

request = json.load(sys.stdin)
result = {"waves": [waves(case["dependencies"]) if "dependencies" in case else [case["prepares"], 1] for case in request["graphs"]]}
try:
    waves(request["cycle"])
    result["cycle"] = False
except ValueError:
    result["cycle"] = True
print(json.dumps(result))
