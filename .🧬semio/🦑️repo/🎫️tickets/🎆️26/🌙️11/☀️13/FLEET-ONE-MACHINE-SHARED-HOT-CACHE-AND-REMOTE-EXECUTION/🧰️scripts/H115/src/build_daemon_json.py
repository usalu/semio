import json,sys
out=sys.argv[1]
def t(en,de):return {"en":en,"de":de}
MiB=1<<20
policy={
 "version":1,"languages":["en","de"],
 "identity":{"salt":"semio-repo-machine-v1","tagLength":12,"socketMaximumBytes":96,"socketPrefix":"m-","directoryName":"semio-repo","shortDirectoryPrefix":"sr"},
 "budget":{"totalBytes":1024*MiB,"daemonBaseBytes":96*MiB,"thinClientBytes":12*MiB,"worktreeFloorBytes":64*MiB,"readReserveBytes":256*MiB,"idleEvictMilliseconds":600000,"maximumClients":64,"maximumWorktrees":8},
 "drain":{"milliseconds":300000},
 "agent":{"pattern":"^[A-Za-z0-9._-]{1,64}$","refused":["","anonymous","unknown","default"]},
 "texts":{
  "anonymousAgent":t("The request names no agent (or an anonymous one); every request of the machine daemon is attributed to an agent.","Die Anfrage nennt keinen Agenten (oder einen anonymen); jede Anfrage des Maschinen-Dienstes wird einem Agenten zugeordnet."),
  "tooManyClients":t("The machine daemon serves {maximum} clients at most; {clients} are connected.","Der Maschinen-Dienst bedient höchstens {maximum} Clients; {clients} sind verbunden."),
  "readTooLarge":t("The read {read} declares {need} but at most {available} fit beside the daemon and its clients.","Das Lesen {read} deklariert {need}, neben dem Dienst und seinen Clients passen aber höchstens {available}."),
  "readDeferred":t("The read {read} waits: {need} do not fit beside the running reads yet.","Das Lesen {read} wartet: {need} passen neben den laufenden Lesevorgängen noch nicht."),
  "evicted":t("The warm state of {worktree} is released ({reason}).","Der warme Zustand von {worktree} wird freigegeben ({reason})."),
  "reasonIdle":t("idle for longer than the limit","länger als die Grenze unbenutzt"),
  "reasonPressure":t("the memory budget is exceeded","das Speicherbudget ist überschritten"),
  "summary":t("{clients} clients, {worktrees} warm worktrees, {used} of {budget} used.","{clients} Clients, {worktrees} warme Arbeitsbäume, {used} von {budget} belegt.")
 }
}
Count={"type":"integer","minimum":0};Pos={"type":"integer","minimum":1}
def obj(req,props):return {"type":"object","additionalProperties":False,"required":req,"properties":props}
Text={"type":"object","additionalProperties":False,"required":["en","de"],"properties":{"en":{"type":"string","minLength":1},"de":{"type":"string","minLength":1}}}
tk=list(policy["texts"].keys())
defs={
 "Count":Count,"Positive":Pos,"Text":Text,"Language":{"enum":["en","de"]},
 "Id":{"type":"string","pattern":"^[A-Za-z0-9._:-]{1,96}$"},
 "Policy":obj(["version","languages","identity","budget","drain","agent","texts"],{
  "version":{"const":1},"languages":{"type":"array","minItems":2,"uniqueItems":True,"items":{"$ref":"#/definitions/Language"}},
  "identity":obj(["salt","tagLength","socketMaximumBytes","socketPrefix","directoryName","shortDirectoryPrefix"],{"salt":{"type":"string","minLength":1},"tagLength":{"type":"integer","minimum":8,"maximum":32},"socketMaximumBytes":{"type":"integer","minimum":32,"maximum":104},"socketPrefix":{"type":"string","minLength":1},"directoryName":{"type":"string","minLength":1},"shortDirectoryPrefix":{"type":"string","minLength":1}}),
  "budget":obj(["totalBytes","daemonBaseBytes","thinClientBytes","worktreeFloorBytes","readReserveBytes","idleEvictMilliseconds","maximumClients","maximumWorktrees"],{k:Pos for k in ("totalBytes","daemonBaseBytes","thinClientBytes","worktreeFloorBytes","readReserveBytes","idleEvictMilliseconds","maximumClients","maximumWorktrees")}),
  "drain":obj(["milliseconds"],{"milliseconds":Pos}),
  "agent":obj(["pattern","refused"],{"pattern":{"type":"string"},"refused":{"type":"array","items":{"type":"string"}}}),
  "texts":obj(tk,{k:{"$ref":"#/definitions/Text"} for k in tk})}),
 "Worktree":obj(["id","warmBytes","inFlight","lastUsedMilliseconds"],{"id":{"$ref":"#/definitions/Id"},"warmBytes":Count,"inFlight":Count,"lastUsedMilliseconds":Count}),
 "Read":obj(["id","declaredBytes"],{"id":{"$ref":"#/definitions/Id"},"declaredBytes":Pos}),
 "MemoryInput":obj(["clients","worktrees","reads","nowMilliseconds"],{"clients":Count,"worktrees":{"type":"array","items":{"$ref":"#/definitions/Worktree"}},"reads":{"type":"array","items":{"$ref":"#/definitions/Read"}},"nowMilliseconds":Count}),
 "Eviction":obj(["worktree","reason"],{"worktree":{"$ref":"#/definitions/Id"},"reason":{"enum":["idle","pressure"]}}),
 "ReadVerdict":obj(["id","verdict"],{"id":{"$ref":"#/definitions/Id"},"verdict":{"enum":["admit","defer","refuse"]}}),
 "MemoryPlan":obj(["baseBytes","clientBytes","warmBytes","readBytes","usedBytes","budgetBytes","fits","evict","reads"],{"baseBytes":Count,"clientBytes":Count,"warmBytes":Count,"readBytes":Count,"usedBytes":Count,"budgetBytes":Pos,"fits":{"type":"boolean"},"evict":{"type":"array","items":{"$ref":"#/definitions/Eviction"}},"reads":{"type":"array","items":{"$ref":"#/definitions/ReadVerdict"}}}),
 "Daemon":obj(["snapshot","inFlight","idleMilliseconds"],{"snapshot":{"$ref":"#/definitions/Id"},"inFlight":Count,"idleMilliseconds":Count}),
 "HandoverRow":obj(["snapshot","action"],{"snapshot":{"$ref":"#/definitions/Id"},"action":{"enum":["retain","drain","stop"]}}),
 "HandoverPlan":obj(["start","rows"],{"start":{"type":"boolean"},"rows":{"type":"array","items":{"$ref":"#/definitions/HandoverRow"}}}),
}
schema={"$schema":"http://json-schema.org/draft-07/schema#","$id":"semio:build:machine-daemon:v1","title":"Machine daemon core",
 "description":"EN: The closed records of the per-machine repo daemon core: identity of the one daemon of a machine and user (sealed tool snapshot, not the checkout), the memory budget plan that evicts idle worktree state and queues oversize graph reads instead of exceeding the budget, and the hand-over plan between two snapshots. DE: Die geschlossenen Records des Kerns des Repo-Dienstes je Rechner: Identität des einen Dienstes je Rechner und Benutzer (versiegelter Werkzeug-Schnappschuss, nicht der Arbeitsbaum), der Speicherplan, der ungenutzten Arbeitsbaum-Zustand freigibt und zu große Graph-Lesevorgänge einreiht statt das Budget zu überschreiten, und der Übergabeplan zwischen zwei Schnappschüssen.",
 "definitions":defs}
json.dump(policy,open(out+"/dpolicy.json","w"),ensure_ascii=False,indent=1)
json.dump(schema,open(out+"/dschema.json","w"),ensure_ascii=False,indent=1)
