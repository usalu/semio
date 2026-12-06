from lib import edit
STATUS='{"enum": ["passed", "failed", "unknown", "unverified"]}'
defs='''    "UnverifiedClassifyCase": {
      "type": "object",
      "required": ["name", "names", "live", "verdict"],
      "additionalProperties": false,
      "properties": {
        "name": {"type": "string", "minLength": 1},
        "names": {"type": "array", "items": {"type": "string", "minLength": 1}},
        "live": {"type": "object", "required": ["status", "names"], "additionalProperties": false, "properties": {"status": %s, "names": {"type": "array", "items": {"type": "string", "minLength": 1}}}},
        "verdict": {"enum": ["stage-caused", "unknown", "unverified", "live-red"]}
      }
    },
    "UnverifiedTypecheckCase": {
      "type": "object",
      "required": ["name", "rows", "live", "verdicts", "outcome"],
      "additionalProperties": false,
      "properties": {
        "name": {"type": "string", "minLength": 1},
        "rows": {"type": "array", "items": {"type": "object", "required": ["file", "code", "anchor"], "additionalProperties": false, "properties": {"file": {"type": "string", "minLength": 1}, "code": {"type": "string", "minLength": 1}, "anchor": {"type": "string", "minLength": 1}}}},
        "live": {"type": "object", "additionalProperties": {"oneOf": [{"enum": ["unverified", "none"]}, {"type": "array", "items": {"type": "object", "required": ["code", "anchor"], "additionalProperties": false, "properties": {"code": {"type": "string", "minLength": 1}, "anchor": {"type": "string", "minLength": 1}}}}]}},
        "verdicts": {"type": "array", "items": {"enum": ["unknown", "unverified", "new", "live-red"]}},
        "outcome": {"enum": ["passed", "caused", "unverified"]}
      }
    },
    "AgainCase": {
      "type": "object",
      "required": ["name", "answers", "firstMilliseconds", "retries", "budgetMilliseconds", "asked", "final"],
      "additionalProperties": false,
      "properties": {
        "name": {"type": "string", "minLength": 1},
        "answers": {"type": "array", "items": {"enum": ["passed", "unverified"]}},
        "firstMilliseconds": {"type": "integer", "minimum": 0},
        "retries": {"type": "integer", "minimum": 0},
        "budgetMilliseconds": {"type": "integer", "minimum": 0},
        "asked": {"type": "integer", "minimum": 1},
        "final": {"enum": ["passed", "unverified"]}
      }
    },
    "Texts": {''' % STATUS
edit("📒️baseline/🧬️schema/🔣️.json",[
('"loadTimeoutPerCpuMinimum": 2\n','"loadTimeoutPerCpuMinimum": 2,\n        "unverifiedRetries": 1,\n        "unverifiedRetryBudgetMilliseconds": 900000\n'),
('    "Texts": {',defs),
('        "refused.unknown": {','''        "refused.unverified": {"en": " [the baseline of the live tree did not complete ({reason}): this is not a verdict on the change, nothing proves that this stage caused the red; retry later without restaging]", "de": " [die Referenzmessung des Live-Baums wurde nicht abgeschlossen ({reason}): das ist kein Urteil über die Änderung, nichts belegt, dass diese Stage das Rot verursacht hat; später ohne neues Stagen erneut versuchen]"},
        "typecheck.refused.unverified": {"en": " [the baseline of the live tree did not complete ({reason}): this is not a verdict on the change, nothing proves that this stage caused the error; retry later without restaging]", "de": " [die Referenzmessung des Live-Baums wurde nicht abgeschlossen ({reason}): das ist kein Urteil über die Änderung, nichts belegt, dass diese Stage den Fehler verursacht hat; später ohne neues Stagen erneut versuchen]"},
        "unverified.again": {"en": "baseline: {count} file(s) have no complete live measurement, measuring them once more", "de": "Referenzmessung: {count} Datei(en) ohne vollständige Live-Messung, sie werden noch einmal gemessen"},
        "refused.unknown": {'''),
])

import sys
from lib import OUT,LAND
p=OUT+LAND+"/📒️baseline/🧬️schema/🔣️.json"
t=open(p,encoding="utf8").read();assert t.count('"enum": ["unknown", "new", "live-red"]')==3
open(p,"w",encoding="utf8").write(t.replace('"enum": ["unknown", "new", "live-red"]','"enum": ["unknown", "unverified", "new", "live-red"]'))
