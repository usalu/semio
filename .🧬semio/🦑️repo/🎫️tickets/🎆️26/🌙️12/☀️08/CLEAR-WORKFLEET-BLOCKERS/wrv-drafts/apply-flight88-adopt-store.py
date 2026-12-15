import json,re,sys
B=sys.argv[1];DRY="--dry" in sys.argv;R=B+"/🔁️replica"
missing=[]
def rd(p):return open(p,encoding="utf8").read()
def wr(p,t):open(p,"w",encoding="utf8").write(t)
def edit(p,old,new,count=1):
    t=rd(p)
    if new in t:return
    if t.count(old)!=count:missing.append((p.split("shared-worktree/")[-1],old[:70],t.count(old)));return
    if not DRY:wr(p,t.replace(old,new))
sup=R+"/🛟️supervisor";en=R+"/🥾️entry/🟨️.mjs";hl=R+"/🧷️sidecars/🚑️healer"
edit(en,'value.mode!=="restart"&&value.mode!=="rebaseline"))','value.mode!=="restart"&&value.mode!=="rebaseline"&&value.mode!=="adopt-store"))')
edit(sup+"/🟦️.ts",'found.mode!=="restart"&&found.mode!=="rebaseline"))','found.mode!=="restart"&&found.mode!=="rebaseline"&&found.mode!=="adopt-store"))')
edit(sup+"/🦀️.rs",'Some("restart" | "rebaseline")','Some("restart" | "rebaseline" | "adopt-store")')
edit(en,'const rebaselineFile=root=>join(root,".cache","f","boot","rebaseline.json");','const rebaselineFile=root=>join(root,".cache","f","boot","rebaseline.json");\n\n/** 🏠️ The marker of an order to adopt the code of the store (`mode` `adopt-store` of an order), written before the daemon stops and consumed by the next boot cycle, which then starts no code of the worktree (`../🛟️supervisor/🟦️.ts` writes the same file). */\nconst adoptStoreFile=root=>join(root,".cache","f","boot","adopt-store.json");')
edit(sup+"/🟦️.ts",'const rebaselineFile=(root:string):string=>join(bootDirectory(root),"rebaseline.json");','const rebaselineFile=(root:string):string=>join(bootDirectory(root),"rebaseline.json");\nconst adoptStoreFile=(root:string):string=>join(bootDirectory(root),"adopt-store.json");')
for p,rb in ((en,"rebaselineFile(root)"),(sup+"/🟦️.ts","rebaselineFile(root)")):
    edit(p,'try{if(directive.mode==="rebaseline")writeAtomic('+rb+',','try{if(directive.mode==="adopt-store")writeAtomic(adoptStoreFile(root),JSON.stringify({version:1,sequence:directive.sequence,by:directive.by,atMs:Date.now()}));if(directive.mode==="rebaseline"||directive.mode==="adopt-store")writeAtomic('+rb+',')
edit(en,' await stepped("adopt-native",()=>adoptNativeV1(',' const adopting=existsSync(adoptStoreFile(root));\n if(adopting){rmSync(adoptStoreFile(root),{force:true});say("The order adopts the code of the store: no code of the worktree is started / Der Auftrag übernimmt den Code des Stores: kein Code des Arbeitsverzeichnisses wird gestartet");}\n await stepped("adopt-native",()=>adoptNativeV1(')
edit(en,' const worktreeScript=supervisorOf(root,moduleRel);\n if(worktreeScript!==undefined){',' const worktreeScript=adopting?undefined:supervisorOf(root,moduleRel);\n if(adopting){why="the order adopts the code of the store";rejected=false;}\n else if(worktreeScript!==undefined){')
edit(en,'export const bootVersionV1=44;','export const bootVersionV1=45;')
ss=sup+"/🧬️schema/🔣️.json"
if not DRY:
    s=json.loads(rd(ss));m=s["definitions"]["SupervisorDirective"]["properties"]["mode"]
    if "adopt-store" not in m["enum"]:
        m["enum"]=["restart","rebaseline","adopt-store"]
        m["description"]+=" EN: `adopt-store` orders the code of the store: the stage writes `.cache/f/boot/adopt-store.json` and the receive-only marker, and the next boot cycle starts no code of the worktree but the green code of the store, a newer published native binary first; honoured from boot 45 on, older boots refuse the order as `shape` and keep running. DE: `adopt-store` ordnet den Code des Stores an: die Boot-Stufe schreibt `.cache/f/boot/adopt-store.json` und die Empfangsmodus-Markierung, und der nächste Boot-Zyklus startet keinen Code des Arbeitsverzeichnisses, sondern den grünen Code des Stores, zuvor eine neuere veröffentlichte native Binärdatei; ab Boot 45, ältere Boots verweigern den Auftrag als `shape` und laufen weiter."
        wr(ss,json.dumps(s,ensure_ascii=False,indent=2)+"\n")
fx=sup+"/🧪️tests/🧫️fixtures/🔣️.json"
edit(fx,'  {"name": "a plain restart mode",','  {"name": "an adopt-store order", "present": true, "content": {"version": 1, "originId": "g1-m18", "by": "heal-g1-server", "sequence": 3, "wallMs": 1, "reason": "runs old code", "mode": "adopt-store"}, "originId": "g1-m18", "handled": 0, "expected": "due"},\n  {"name": "a plain restart mode",')
hm=hl+"/🟨️.mjs"
edit(hm,'rows.push({originId:name,attestAgeMs:','rows.push({originId:name,digest:typeof attest?.daemonDigest==="string"?attest.daemonDigest:null,attestAgeMs:')
edit(hm,'export function healDirectModeV1(ageMs,policy=healPolicyV1){\n return ageMs===null','export function healDirectModeV1(ageMs,policy=healPolicyV1,behind=false){\n if(behind&&ageMs!==null&&ageMs>=policy.actions["direct-restart"].adoptStoreAfterMilliseconds)return "adopt-store";\n return ageMs===null')
edit(hm,'  const mode=healDirectModeV1(age,policy);','  const mode=healDirectModeV1(age,policy,input.pinned!=null&&row.digest!=null&&row.digest!==input.pinned);')
edit(hm,'reason:{key:mode==="rebaseline"?"heal.direct-rebaseline":"heal.direct-restart"','reason:{key:mode==="adopt-store"?"heal.direct-adopt-store":mode==="rebaseline"?"heal.direct-rebaseline":"heal.direct-restart"')
edit(hm,'...mode==="rebaseline"?{mode}:{}}','...mode==="rebaseline"||mode==="adopt-store"?{mode}:{}}')
edit(hm,'healDirectPlanV1({unmeshed,healers,','healDirectPlanV1({unmeshed,pinned,healers,')
hs=hl+"/🧬️schema/🔣️.json"
edit(hs,'"rebaselineAfterMilliseconds": 86400000,','"rebaselineAfterMilliseconds": 86400000, "adoptStoreAfterMilliseconds": 3600000,')
edit(hs,'        "heal.direct-rebaseline": {','        "heal.direct-adopt-store": {"en": "{peer}: enrolled but not in the mesh ({why}), runs other code than the pinned one and has made no progress for {minutes} min; ordering a receive-only restart of its boot stage that starts the green code of the store instead of the code of its worktree.", "de": "{peer}: eingeschrieben, aber nicht im Netz ({why}), führt anderen Code als den festgelegten aus und ist seit {minutes} min ohne Fortschritt; ein Neustart der Boot-Stufe nur im Empfangsmodus wird angewiesen, der statt des Codes seines Arbeitsverzeichnisses den grünen Code des Stores startet."},\n        "heal.direct-rebaseline": {')
t=hl+"/🧪️tests/🟦️.ts"
edit(t,'test("the rebaseline order is a closed order','test("a peer that runs other code than the pinned one and made no progress for the adopt horizon is ordered to adopt the store, one on the pinned code is not",()=>{\n const now=Date.now(),horizon=policy.adoptStoreAfterMilliseconds,row=(originId:string,age:number,digest:string)=>({originId,reason:"no-roster-entry" as const,attestAgeMs:age,clockAgeMs:age,digest});\n expect(horizon).toBeGreaterThan(policy.hlcStaleMilliseconds-1);\n expect([[horizon,true],[horizon-1,true],[horizon,false],[null,true]].map(([age,behind])=>healDirectModeV1(age as number|null,undefined,behind as boolean))).toEqual(["adopt-store","restart","restart","rebaseline"]);\n const plan=healDirectPlanV1({unmeshed:[row("g1-m16",horizon,"old"),row("g1-m03",horizon,"pin")],pinned:"pin",healers:["g1-server"],self:"g1-server",history:{},nowMs:now,budget:10});\n expect(Object.fromEntries(plan.map(step=>[step.peer,step.mode]))).toEqual({"g1-m16":"adopt-store","g1-m03":"restart"});\n expect(healNoticeV1("heal.direct-adopt-store",{peer:"g1-m16",why:"x",minutes:"60"}).de).toContain("grünen Code");\n});\n\ntest("the rebaseline order is a closed order')
print("MISSING" if missing else "ANCHORS OK",*missing,sep="\n")
sys.exit(1 if missing else 0)
