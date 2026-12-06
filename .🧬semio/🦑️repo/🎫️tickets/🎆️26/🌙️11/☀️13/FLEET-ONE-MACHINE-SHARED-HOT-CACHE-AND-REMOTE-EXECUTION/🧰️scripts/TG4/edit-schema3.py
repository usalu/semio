import json,os
P="/Users/ueli/semio-wave-sp/1205/TG4/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📒️baseline/🧬️schema/🔣️.json"
assert os.path.realpath(P).startswith("/Users/ueli/semio-wave-sp/1205/TG4/")
s=open(P,encoding="utf8").read()
a='    "Texts": {\n      "const": {'
assert s.count(a)==1
s=s.replace(a,'''    "HistoryCase": {
      "type": "object",
      "required": ["name", "observations", "ageMilliseconds", "keyChanged", "known", "liveRuns", "liveReds"],
      "additionalProperties": false,
      "properties": {
        "name": {"type": "string", "minLength": 1},
        "observations": {"type": "array", "minItems": 1, "items": {"type": "object", "required": ["stageRuns", "stageReds", "liveRuns", "liveReds"], "additionalProperties": false, "properties": {"stageRuns": {"type": "integer", "minimum": 0}, "stageReds": {"type": "integer", "minimum": 0}, "liveRuns": {"type": "integer", "minimum": 0}, "liveReds": {"type": "integer", "minimum": 0}}}},
        "ageMilliseconds": {"type": "integer", "minimum": 0},
        "keyChanged": {"type": "boolean"},
        "known": {"type": "boolean"},
        "liveRuns": {"type": "integer", "minimum": 0},
        "liveReds": {"type": "integer", "minimum": 0}
      }
    },
'''+a)
open(P,"w",encoding="utf8").write(s);json.loads(s);print("ok")
