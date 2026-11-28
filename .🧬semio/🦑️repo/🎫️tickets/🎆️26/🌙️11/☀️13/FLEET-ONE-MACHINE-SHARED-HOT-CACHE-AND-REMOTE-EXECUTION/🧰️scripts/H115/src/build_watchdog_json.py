import json,sys
out=sys.argv[1]
def t(en,de):return {"en":en,"de":de}
stage=lambda i,b:{"id":i,"budgetMilliseconds":b}
MIN=60000
policy={
 "version":1,
 "languages":["en","de"],
 "environment":{"directory":"SEMIO_WATCHDOG_DIR"},
 "store":{"relative":[".cache","f","watchdog"],"endedKeepMilliseconds":10*MIN,"maximumRecords":512,"maximumHistory":32,"beatMinimumIntervalMilliseconds":1000},
 "scan":{"quietMilliseconds":30000,"orphanGraceMilliseconds":15000,"intervalMilliseconds":15000},
 "fallbackBudgetMilliseconds":10*MIN,
 "kinds":{
  "land":[stage("stale-bases",MIN),stage("overlay",5*MIN),stage("gates",30*MIN),stage("slot-wait",70*MIN),stage("locks",5*MIN),stage("apply",MIN)],
  "run":[stage("plan",2*MIN),stage("capacity-wait",20*MIN),stage("execute",60*MIN),stage("publish",5*MIN)],
  "test-file":[stage("plan",2*MIN),stage("execute",30*MIN)],
  "graph-read":[stage("load",5*MIN),stage("resolve",10*MIN),stage("publish",2*MIN)],
  "ready-stage":[stage("workspace",60*MIN),stage("dependencies",60*MIN),stage("tools",30*MIN)],
  "daemon-request":[stage("admit",5*MIN),stage("execute",60*MIN),stage("reply",MIN)]
 },
 "findings":{"stuck":{"id":"operation-stuck","severity":"alert"},"slow":{"id":"operation-slow","severity":"warn"},"orphaned":{"id":"operation-orphaned","severity":"alert"}},
 "texts":{
  "stuck":t("{operation} ({kind}, agent {agent}) is stuck at stage {stage}: {inStage} in the stage, budget {budget}, no sign of life for {quiet}.","{operation} ({kind}, Agent {agent}) steckt fest in Stufe {stage}: {inStage} in der Stufe, Budget {budget}, seit {quiet} kein Lebenszeichen."),
  "slow":t("{operation} ({kind}, agent {agent}) is over budget at stage {stage}: {inStage} in the stage, budget {budget}, still making progress.","{operation} ({kind}, Agent {agent}) überschreitet das Budget in Stufe {stage}: {inStage} in der Stufe, Budget {budget}, macht aber Fortschritt."),
  "orphaned":t("{operation} ({kind}, agent {agent}) lost its process {pid} at stage {stage}; it can never finish and may be cancelled.","{operation} ({kind}, Agent {agent}) hat seinen Prozess {pid} in Stufe {stage} verloren; sie kann nie enden und darf abgebrochen werden."),
  "undeclared":t("stage {stage} declared no budget; {budget} was assumed","Stufe {stage} hat kein Budget deklariert; angenommen wurden {budget}"),
  "cancelled":t("cancelled before stage {stage} did any work","abgebrochen, bevor Stufe {stage} Arbeit begann"),
  "none":t("no operation is stuck","keine Operation steckt fest"),
  "unitHour":t("h","Std."),"unitMinute":t("min","Min."),"unitSecond":t("s","s")
 }
}
Count={"type":"integer","minimum":0}
Id={"type":"string","pattern":"^[A-Za-z0-9._:-]{1,96}$"}
Text={"type":"object","additionalProperties":False,"required":["en","de"],"properties":{"en":{"type":"string","minLength":1},"de":{"type":"string","minLength":1}}}
Stage={"type":"object","additionalProperties":False,"required":["id","budgetMilliseconds"],"properties":{"id":{"$ref":"#/definitions/Id"},"budgetMilliseconds":{"type":"integer","minimum":1}}}
def obj(req,props):return {"type":"object","additionalProperties":False,"required":req,"properties":props}
defs={
 "Count":Count,"Id":Id,"Text":Text,"Stage":Stage,
 "Language":{"enum":["en","de"]},
 "State":{"enum":["slow","stuck","orphaned"]},
 "Outcome":{"enum":["ok","failed","cancelled"]},
 "Entered":obj(["id","enteredAtMilliseconds","budgetMilliseconds","declared"],{"id":{"$ref":"#/definitions/Id"},"enteredAtMilliseconds":{"$ref":"#/definitions/Count"},"budgetMilliseconds":{"type":"integer","minimum":1},"declared":{"type":"boolean"}}),
 "Left":obj(["id","enteredAtMilliseconds","leftAtMilliseconds"],{"id":{"$ref":"#/definitions/Id"},"enteredAtMilliseconds":{"$ref":"#/definitions/Count"},"leftAtMilliseconds":{"$ref":"#/definitions/Count"}}),
 "Operation":obj(["version","id","kind","agent","pid","startedAtMilliseconds","declared","stage","beatAtMilliseconds","progress","history","endedAtMilliseconds","outcome"],{
  "version":{"const":1},"id":{"$ref":"#/definitions/Id"},"kind":{"$ref":"#/definitions/Id"},"agent":{"$ref":"#/definitions/Id"},"pid":{"type":"integer","minimum":1},
  "startedAtMilliseconds":{"$ref":"#/definitions/Count"},
  "declared":{"type":"array","maxItems":32,"items":{"$ref":"#/definitions/Stage"}},
  "stage":{"anyOf":[{"$ref":"#/definitions/Entered"},{"type":"null"}]},
  "beatAtMilliseconds":{"$ref":"#/definitions/Count"},
  "progress":{"anyOf":[obj(["done","total"],{"done":{"$ref":"#/definitions/Count"},"total":{"anyOf":[{"$ref":"#/definitions/Count"},{"type":"null"}]}}),{"type":"null"}]},
  "history":{"type":"array","maxItems":32,"items":{"$ref":"#/definitions/Left"}},
  "endedAtMilliseconds":{"anyOf":[{"$ref":"#/definitions/Count"},{"type":"null"}]},
  "outcome":{"anyOf":[{"$ref":"#/definitions/Outcome"},{"type":"null"}]}}),
 "Finding":obj(["version","operation","kind","agent","pid","stage","state","inStageMilliseconds","budgetMilliseconds","overMilliseconds","quietMilliseconds","declared","message"],{
  "version":{"const":1},"operation":{"$ref":"#/definitions/Id"},"kind":{"$ref":"#/definitions/Id"},"agent":{"$ref":"#/definitions/Id"},"pid":{"type":"integer","minimum":1},"stage":{"$ref":"#/definitions/Id"},"state":{"$ref":"#/definitions/State"},
  "inStageMilliseconds":{"$ref":"#/definitions/Count"},"budgetMilliseconds":{"type":"integer","minimum":1},"overMilliseconds":{"$ref":"#/definitions/Count"},"quietMilliseconds":{"$ref":"#/definitions/Count"},"declared":{"type":"boolean"},"message":{"$ref":"#/definitions/Text"}}),
 "FleetFinding":obj(["id","severity","subject","values","text"],{"id":{"enum":["operation-stuck","operation-slow","operation-orphaned"]},"severity":{"enum":["alert","warn"]},"subject":{"type":"string"},"values":{"type":"object","additionalProperties":{"anyOf":[{"type":"string"},{"type":"number"}]}},"text":{"type":"string"}}),
 "Policy":obj(["version","languages","environment","store","scan","fallbackBudgetMilliseconds","kinds","findings","texts"],{
  "version":{"const":1},"languages":{"type":"array","minItems":2,"uniqueItems":True,"items":{"$ref":"#/definitions/Language"}},
  "environment":obj(["directory"],{"directory":{"type":"string","minLength":1}}),
  "store":obj(["relative","endedKeepMilliseconds","maximumRecords","maximumHistory","beatMinimumIntervalMilliseconds"],{"relative":{"type":"array","minItems":1,"items":{"type":"string","minLength":1}},"endedKeepMilliseconds":{"$ref":"#/definitions/Count"},"maximumRecords":{"type":"integer","minimum":1},"maximumHistory":{"type":"integer","minimum":1,"maximum":32},"beatMinimumIntervalMilliseconds":{"$ref":"#/definitions/Count"}}),
  "scan":obj(["quietMilliseconds","orphanGraceMilliseconds","intervalMilliseconds"],{"quietMilliseconds":{"type":"integer","minimum":1},"orphanGraceMilliseconds":{"$ref":"#/definitions/Count"},"intervalMilliseconds":{"type":"integer","minimum":1}}),
  "fallbackBudgetMilliseconds":{"type":"integer","minimum":1},
  "kinds":{"type":"object","minProperties":1,"propertyNames":{"pattern":"^[A-Za-z0-9._:-]{1,96}$"},"additionalProperties":{"type":"array","minItems":1,"maxItems":32,"items":{"$ref":"#/definitions/Stage"}}},
  "findings":obj(["stuck","slow","orphaned"],{k:obj(["id","severity"],{"id":{"type":"string"},"severity":{"enum":["alert","warn"]}}) for k in ("stuck","slow","orphaned")}),
  "texts":obj(["stuck","slow","orphaned","undeclared","cancelled","none","unitHour","unitMinute","unitSecond"],{k:{"$ref":"#/definitions/Text"} for k in ("stuck","slow","orphaned","undeclared","cancelled","none","unitHour","unitMinute","unitSecond")})})
}
schema={"$schema":"http://json-schema.org/draft-07/schema#","$id":"semio:build:watchdog:v1","title":"Stuck-operation watchdog",
 "description":"EN: The closed records of the operation watchdog: every long operation declares its stages with a time budget and registers the stage it is in; the watchdog names any operation that stays in one stage beyond its budget (stuck without sign of life, slow with progress, orphaned without its process). DE: Die geschlossenen Records des Operations-Wächters: jede lange Operation deklariert ihre Stufen mit Zeitbudget und meldet die Stufe, in der sie steht; der Wächter benennt jede Operation, die über ihr Budget in einer Stufe bleibt (festgesteckt ohne Lebenszeichen, langsam mit Fortschritt, verwaist ohne Prozess).",
 "definitions":defs}
json.dump(policy,open(out+"/policy.json","w"),ensure_ascii=False,indent=1)
json.dump(schema,open(out+"/schema.json","w"),ensure_ascii=False,indent=1)
