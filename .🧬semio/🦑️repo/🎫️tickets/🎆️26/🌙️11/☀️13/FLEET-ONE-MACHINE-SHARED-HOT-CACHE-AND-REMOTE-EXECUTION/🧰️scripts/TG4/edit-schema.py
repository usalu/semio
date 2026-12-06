"""Edits the TG4 stage copy of the baseline schema (text insertions). Writes only the stage tree file."""
import json,os
P="/Users/ueli/semio-wave-sp/1205/TG4/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📒️baseline/🧬️schema/🔣️.json"
assert os.path.realpath(P).startswith("/Users/ueli/semio-wave-sp/1205/TG4/")
s=open(P,encoding="utf8").read()
def rep(a,b):
    global s
    assert s.count(a)==1,a
    s=s.replace(a,b)
rep('"unverifiedRetryBudgetMilliseconds": 900000\n','"unverifiedRetryBudgetMilliseconds": 900000,\n        "flakeRuns": 3,\n        "flakeMinimumRuns": 2,\n        "flakeBudgetMilliseconds": 1800000,\n        "flakyMaximumAgeMs": 604800000,\n        "maximumFlaky": 4096\n')
rep('''    "Row": {
      "type": "object",
      "required": ["file", "key", "status", "names", "at"],''','''    "Placement": {"type": "string", "enum": ["fleet", "local"]},
    "Row": {
      "type": "object",
      "required": ["file", "key", "status", "placement", "names", "at"],''')
rep('''        "status": {"type": "string", "enum": ["passed", "failed"]},
        "names": {"$ref": "#/definitions/Names"},
        "at": {"type": "integer", "minimum": 0}
      }
    },
    "Verdicts": {''','''        "status": {"type": "string", "enum": ["passed", "failed"]},
        "placement": {"$ref": "#/definitions/Placement"},
        "names": {"$ref": "#/definitions/Names"},
        "at": {"type": "integer", "minimum": 0}
      }
    },
    "Flake": {
      "type": "object",
      "required": ["file", "key", "name", "stageRuns", "stageReds", "liveRuns", "liveReds", "since", "checkedAt"],
      "additionalProperties": false,
      "properties": {
        "file": {"type": "string", "minLength": 1},
        "key": {"$ref": "#/definitions/Digest"},
        "name": {"type": "string", "minLength": 1, "maxLength": 2000},
        "stageRuns": {"type": "integer", "minimum": 0},
        "stageReds": {"type": "integer", "minimum": 0},
        "liveRuns": {"type": "integer", "minimum": 0},
        "liveReds": {"type": "integer", "minimum": 0},
        "since": {"type": "integer", "minimum": 0},
        "checkedAt": {"type": "integer", "minimum": 0}
      }
    },
    "Verdicts": {''')
rep('''        "typecheck": {"type": "array", "maxItems": 4096, "items": {"$ref": "#/definitions/TypecheckRed"}}''','''        "typecheck": {"type": "array", "maxItems": 4096, "items": {"$ref": "#/definitions/TypecheckRed"}},
        "flaky": {"type": "array", "maxItems": 4096, "items": {"$ref": "#/definitions/Flake"}}''')
rep('''    "Texts": {
      "const": {''','''    "FlakeCase": {
      "type": "object",
      "required": ["name", "stage", "live", "roundMilliseconds", "budgetMilliseconds", "verdict", "stageRuns", "stageReds", "liveRuns", "liveReds", "reruns"],
      "additionalProperties": false,
      "properties": {
        "name": {"type": "string", "minLength": 1},
        "stage": {"type": "string", "pattern": "^[RG-]{1,8}$"},
        "live": {"type": "string", "pattern": "^[RG-]{1,8}$"},
        "roundMilliseconds": {"type": "integer", "minimum": 1},
        "budgetMilliseconds": {"type": "integer", "minimum": 0},
        "verdict": {"enum": ["caused", "live-red", "unverified"]},
        "stageRuns": {"type": "integer", "minimum": 1},
        "stageReds": {"type": "integer", "minimum": 0},
        "liveRuns": {"type": "integer", "minimum": 1},
        "liveReds": {"type": "integer", "minimum": 0},
        "reruns": {"type": "integer", "minimum": 0}
      }
    },
    "PlacementCase": {
      "type": "object",
      "required": ["name", "request", "rows", "expected"],
      "additionalProperties": false,
      "properties": {
        "name": {"type": "string", "minLength": 1},
        "request": {"enum": ["fleet", "local", "any"]},
        "rows": {"type": "array", "items": {"$ref": "#/definitions/Placement"}},
        "expected": {"type": "array", "items": {"type": "boolean"}}
      }
    },
    "Texts": {
      "const": {''')
rep('''        "progress.run":''','''        "flake.live-red": {"en": "{file}: test \\"{name}\\" is flaky: red in {stageReds} of {stageRuns} run(s) with the stage and red in {liveReds} of {liveRuns} run(s) on the live tree, so this stage did not cause it; the landing goes on, the history is recorded in {ledger}", "de": "{file}: Test \\"{name}\\" ist flaky: rot in {stageReds} von {stageRuns} Lauf/Läufen mit der Stage und rot in {liveReds} von {liveRuns} Lauf/Läufen auf dem Live-Baum, die Stage hat es also nicht verursacht; die Landung geht weiter, die Historie steht in {ledger}"},
        "flake.known": {"en": "{file}: test \\"{name}\\" is a known flaky test (red on the live tree in {liveReds} of {liveRuns} recorded run(s), see {ledger}), so this stage did not cause it; no repeat run was needed", "de": "{file}: Test \\"{name}\\" ist ein bekannter flaky Test (rot auf dem Live-Baum in {liveReds} von {liveRuns} erfassten Lauf/Läufen, siehe {ledger}), die Stage hat es also nicht verursacht; ein Wiederholungslauf war nicht nötig"},
        "flake.caused": {"en": " [confirmed: red in {stageReds} of {stageRuns} run(s) with the stage and green in all {liveRuns} run(s) on the live tree]", "de": " [bestätigt: rot in {stageReds} von {stageRuns} Lauf/Läufen mit der Stage und grün in allen {liveRuns} Lauf/Läufen auf dem Live-Baum]"},
        "flake.unverified": {"en": " [no verdict on the test(s) {names}: red in {stageReds} of {stageRuns} run(s) with the stage and in {liveReds} of {liveRuns} run(s) on the live tree, too few runs or a stage that is red only sometimes: this is not a verdict on the change, nothing proves that this stage caused the red; retry later without restaging]", "de": " [kein Urteil über den/die Test(s) {names}: rot in {stageReds} von {stageRuns} Lauf/Läufen mit der Stage und in {liveReds} von {liveRuns} Lauf/Läufen auf dem Live-Baum, zu wenige Läufe oder eine nur manchmal rote Stage: das ist kein Urteil über die Änderung, nichts belegt, dass diese Stage das Rot verursacht hat; später ohne neues Stagen erneut versuchen]"},
        "progress.run":''')
open(P,"w",encoding="utf8").write(s)
json.loads(s);print("ok")
