import json,sys
fixture=json.load(sys.stdin)
codes={"GENERATION_NONE_SEALED":"unsealed","GENERATION_EMPTY":"unsealed","closure-missing":"retired","GENERATION_INCOMPLETE":"retired","GENERATION_CORRUPT":"retired","GENERATION_CONFLICT":"retired","GENERATION_UNKNOWN_OWNER":"unknown-project","SLICE_UNKNOWN_PROJECT":"unknown-project","GENERATION_UNKNOWN_EXTERNAL":"unknown-external"}
def flat(root):
    return "" if root=="." else root
def verdict(case):
    if "throws" in case:
        return {"refused":codes[case["throws"]]}
    graph=case["graph"]
    if graph["selection"]!="+".join(case["roots"]):
        return {"refused":"selection-mismatch"}
    for name in case["roots"]:
        if name not in graph["projects"]:
            return {"refused":"unknown-project"}
        if flat(graph["projects"][name])!=flat(fixture["owners"][name]):
            return {"refused":"registry-mismatch"}
    again=case.get("again",fixture["owners"])
    if sorted((k,flat(v)) for k,v in again.items())!=sorted((k,flat(v)) for k,v in fixture["owners"].items()):
        return {"refused":"registry-moved"}
    reached=set()
    for mode in ("prototype","release"):
        names=case["prerequisites"][mode]
        if names=="throw":
            return {"refused":"closure-incomplete"}
        for name in names:
            if name not in graph["projects"]:
                return {"refused":"closure-incomplete"}
            reached.add(name)
    return {"served":len(reached)}
print(json.dumps([verdict(case) for case in fixture["cases"]]))
