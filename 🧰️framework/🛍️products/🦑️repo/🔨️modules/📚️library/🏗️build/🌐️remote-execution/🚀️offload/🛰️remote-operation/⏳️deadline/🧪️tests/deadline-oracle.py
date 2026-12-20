import json, sys

request = json.load(sys.stdin)
schema = json.load(open(request["schema"], encoding="utf8"))
messages = schema["messages"]
grace = schema["policy"]["deadline"]["graceSeconds"]
out = {}
for language in ("en", "de"):
    text = messages[language]["fault.deadline"]
    variables = {"operation": request["operation"], "seconds": request["seconds"], "grace": grace, "elapsed": request["elapsed"], "phase": messages[language]["phase." + request["phase"]]}
    for key, value in variables.items():
        text = text.replace("{" + key + "}", str(value))
    out[language] = text
print(json.dumps({"fault": {"code": "deadline", **out}, "graceSeconds": grace, "phases": schema["policy"]["deadline"]["phases"]}))
