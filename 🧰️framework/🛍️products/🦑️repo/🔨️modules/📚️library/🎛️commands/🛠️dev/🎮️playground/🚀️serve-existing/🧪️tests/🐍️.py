"""🐍 Independent oracle of the serve-existing pair law: reads the recorded identities on stdin, prints each case's pair verdict as JSON."""
import json, sys

data = json.load(sys.stdin)
limit = data["maximumSubjects"]

def judge(case):
    renderer, models = case["renderer"], case["models"]
    split = sorted(m["pluginId"] for m in models if renderer is not None and m["digest"] is not None and m["digest"] != renderer)
    if split:
        return {"state": "incompatible", "subjects": split[:limit]}
    absent = sorted(([] if renderer is not None else ["renderer"]) + [m["pluginId"] for m in models if m["digest"] is None])
    if absent or not models:
        return {"state": "unattested", "subjects": absent[:limit]}
    return {"state": "matched", "subjects": []}

print(json.dumps([judge(case) for case in data["cases"]], ensure_ascii=False))
