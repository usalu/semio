"""H205: edits the land member in the stage: policy, schema, gates, recheck, texts."""
import json,sys,re
sys.path.insert(0,".")
from stage import Stage
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land"
s=Stage();cache={}
def edit(rel,pairs):
    t=cache.get(rel) or s.live(rel).decode("utf8")
    for a,b in pairs:
        assert t.count(a)==1,(rel,a[:60],t.count(a))
        t=t.replace(a,b)
    cache[rel]=t;s.put(rel,t)
tests=["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🗂️suites/🧪️tests/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗂️suites/🧪️tests/🟦️.ts","🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧪️tests/🟦️.ts","🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🖥️platforms/🧪️tests/🟦️.ts"]
edit(L+"/🔣️.json",[('''    "suiteLawTriggers": ["/🗂️suites/🔣️.json", "/📋️project.json"],
    "suiteLawTests": ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🗂️suites/🧪️tests/🟦️.ts"],
''','''    "suiteLaw": {
      "paths": ["/🗂️suites/🔣️.json", "/📋️project.json", "/🖥️platforms/🔣️.json"],
      "testSegment": "/🧪️tests/",
      "testExtension": ".ts",
      "tests": '''+json.dumps(tests,ensure_ascii=False).replace('", "','",\n        "').replace('["','[\n        "').replace('"]','"\n      ]')+'''
    },
''')])
edit(L+"/🧬️schema/🔣️.json",[('"required": ["scriptExtensions", "rustExtensions", "suiteLawTriggers", "suiteLawTests", "maximumTests"','"required": ["scriptExtensions", "rustExtensions", "suiteLaw", "maximumTests"'),
('''            "suiteLawTriggers": {"type": "array", "items": {"type": "string", "minLength": 1}},
            "suiteLawTests": {"type": "array", "items": {"type": "string", "minLength": 1}},
''','''            "suiteLaw": {"description": "Which landings put the suite laws (every test file routed by exactly one suite, every platform verdict following its evidence) under check: a staged path ending in one of `paths` (a route table, a project target file, the platform evidence rules), or a staged test file (a path holding `testSegment` and ending in `testExtension`) that is added, removed or changed, a move being a removal and an addition. `tests` are the law files they run.", "type": "object", "additionalProperties": false, "required": ["paths", "testSegment", "testExtension", "tests"], "properties": {"paths": {"type": "array", "minItems": 1, "items": {"type": "string", "pattern": "^/"}}, "testSegment": {"type": "string", "pattern": "^/.+/$"}, "testExtension": {"type": "string", "pattern": "^\\\\."}, "tests": {"type": "array", "minItems": 1, "items": {"type": "string", "minLength": 1}}}},
''')])
edit(L+"/🔁️recheck/🟦️.ts",[('const law=changeset.entries.some(entry=>limits.gates.suiteLawTriggers.some(trigger=>("/"+entry.path).endsWith(trigger)));','const law=landSuiteLawReasonsV1(changeset.entries,limits.gates.suiteLaw).length>0;'),
('law:law?limits.gates.suiteLawTests:[]','law:law?limits.gates.suiteLaw.tests:[]')])
edit(L+"/🔁️recheck/🟦️.ts",[('import {landCheckedScriptsV1,landDeclaredTestsV1','import {landSuiteLawReasonsV1} from "../⚖️suite-law/🟦️.ts";\nimport {landCheckedScriptsV1,landDeclaredTestsV1')])
G=L+"/🔬️gates/🟦️.ts"
edit(G,[
('import type {LandRecheckScopeV1} from "../🔁️recheck/🟦️.ts";','import type {LandRecheckScopeV1} from "../🔁️recheck/🟦️.ts";\nimport {landSuiteLawReasonsV1,type LandSuiteLawReasonV1} from "../⚖️suite-law/🟦️.ts";'),
('/** 🚦️ The checks of a landing in the order they run. */','/** 🔑️ The text of each reason the suite laws are selected. */\nconst LAW_REASON_KEYS={table:"law.reason.table","test-added":"law.reason.test-added","test-removed":"law.reason.test-removed","test-changed":"law.reason.test-changed"} as const satisfies Record<LandSuiteLawReasonV1,LandTextKeyV1>;\n\n/** 🚦️ The checks of a landing in the order they run. */'),
('law=input.changeset.entries.some(entry=>limits.gates.suiteLawTriggers.some(trigger=>("/"+entry.path).endsWith(trigger)));','lawReasons=landSuiteLawReasonsV1(input.changeset.entries,limits.gates.suiteLaw),law=lawReasons.length>0;'),
('lawGate={kind:"tests" as const,paths:limits.gates.suiteLawTests}','lawGate={kind:"tests" as const,paths:limits.gates.suiteLaw.tests}'),
('files:limits.gates.suiteLawTests,signal:ports.signal','files:limits.gates.suiteLaw.tests,signal:ports.signal'),
(' await timed("suite-law",law?undefined:"skip.law"',' if(law&&wanted("suite-law"))notice(text("law.selected",{reasons:lawReasons.map(reason=>text(LAW_REASON_KEYS[reason])).join(", ")}));\n await timed("suite-law",law?undefined:"skip.law"'),
])
edit(L+"/🧪️tests/🟦️.ts",[('const calls:string[]=[];\n const result=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,tests:async req=>{calls.push(req.overlay===env.root?"live":"overlay");return {passed:false,lines:["lib/🧪️tests/🟦️.ts: failed"],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["n"],detail:"d"}]};},cacheDirectory:env.cache,now:inSlot},env.limits);\n expect(result.status).toBe("failed");expect(calls).toEqual(["overlay"]);',
'const calls:string[]=[];\n const result=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,tests:async req=>{if(env.limits.gates.suiteLaw.tests.includes(req.files[0]!))return {passed:true,lines:[]};calls.push(req.overlay===env.root?"live":"overlay");return {passed:false,lines:["lib/🧪️tests/🟦️.ts: failed"],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["n"],detail:"d"}]};},cacheDirectory:env.cache,now:inSlot},env.limits);\n expect(result.status).toBe("failed");expect(calls).toEqual(["overlay"]);expect(result.gates.find(entry=>entry.id==="suite-law")!.status).toBe("passed");')])
T=L+"/📖️texts/🔣️.json"
d=json.loads(s.live(T).decode("utf8"))
m=d["messages"];new={}
for k,v in m.items():
    new[k]=v
    if k=="skip.law":
        new["skip.law"]={"en":"no suite table, project target, platform rule or test file touched","de":"keine Suite-Tabelle, kein Projektziel, keine Plattformregel und keine Testdatei berührt"}
        new["law.selected"]={"en":"suite laws under check: {reasons}","de":"Suite-Gesetze unter Prüfung: {reasons}"}
        new["law.reason.table"]={"en":"a suite table, project target file or platform rule changed","de":"eine Suite-Tabelle, Projektzieldatei oder Plattformregel geändert"}
        new["law.reason.test-added"]={"en":"a test file added","de":"eine Testdatei hinzugefügt"}
        new["law.reason.test-removed"]={"en":"a test file removed","de":"eine Testdatei entfernt"}
        new["law.reason.test-changed"]={"en":"a test file changed","de":"eine Testdatei geändert"}
d["messages"]=new
out=json.dumps(d,indent=2,ensure_ascii=False)+"\n"
orig=s.live(T).decode("utf8")
assert json.dumps(json.loads(orig),indent=2,ensure_ascii=False)+"\n"==orig
s.put(T,out)
s.save()
