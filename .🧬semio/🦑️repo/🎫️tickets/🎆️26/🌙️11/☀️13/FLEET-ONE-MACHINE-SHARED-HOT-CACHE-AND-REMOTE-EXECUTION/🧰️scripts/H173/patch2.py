import re,sys
S="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H173/stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
p=S+"🏃️execution/🧬️schema/🌐️remote-cache.json";s=open(p,encoding="utf8").read()
m=re.search(r'( *)"retained": \{ "description": "(.*?)", "type": "object" \},\n',s)
assert m
ind=m.group(1);desc=m.group(2)
nn='{ "oneOf": [{ "const": null }, { "type": "integer", "minimum": 0 }] }'
num='{ "type": "integer", "minimum": 0 }'
body=f'''{ind}"retained": {{
{ind}  "description": "{desc}",
{ind}  "type": "object",
{ind}  "additionalProperties": false,
{ind}  "required": ["windowSeconds", "puts", "putBytes", "present", "presentShare", "drops", "medianAgeMilliseconds", "minimumAgeSeconds", "bytesPerHour", "targetHours", "needBytes", "boundBytes", "fundedHours"],
{ind}  "properties": {{
{ind}    "windowSeconds": {num},
{ind}    "puts": {num},
{ind}    "putBytes": {num},
{ind}    "present": {num},
{ind}    "presentShare": {{ "oneOf": [{{ "const": null }}, {{ "type": "number", "minimum": 0, "maximum": 1 }}] }},
{ind}    "drops": {{ "type": "object", "additionalProperties": {num} }},
{ind}    "medianAgeMilliseconds": {nn},
{ind}    "minimumAgeSeconds": {num},
{ind}    "bytesPerHour": {num},
{ind}    "targetHours": {num},
{ind}    "needBytes": {num},
{ind}    "boundBytes": {nn},
{ind}    "fundedHours": {{ "oneOf": [{{ "const": null }}, {{ "type": "number", "minimum": 0 }}] }}
{ind}  }}
{ind}}},
'''
s=s[:m.start()]+body+s[m.end():]
a='"evictedBytes": { "type": "integer", "minimum": 0 },\n            "graph"'
if s.count('"required": ["referencedBytes", "boundBytes", "evictedBytes", "graph"]')!=1:sys.exit("blobs required")
s=s.replace('"required": ["referencedBytes", "boundBytes", "evictedBytes", "graph"]','"required": ["referencedBytes", "boundBytes", "evictedBytes", "heldSharedBytes", "graph"]')
i=s.index('"referencedBytes": { "oneOf"');j=s.index('"evictedBytes": { "type": "integer", "minimum": 0 },',i)
k=j+len('"evictedBytes": { "type": "integer", "minimum": 0 },')
s=s[:k]+'\n            "heldSharedBytes": { "description": "Bytes of referenced blobs that another holder of the host store (the unit cache of the machine) keeps alive as well: counted once, in the held bytes, and not against the bound. / Bytes referenzierter Blobs, die ein anderer Halter des Host-Speichers (der Unit-Cache der Maschine) ebenfalls am Leben haelt: einmal gezaehlt, bei den gehaltenen Bytes, nicht gegen die Grenze.", "type": "integer", "minimum": 0 },'+s[k:]
open(p,"w",encoding="utf8").write(s)
import json;json.load(open(p,encoding="utf8"));print("json ok")
