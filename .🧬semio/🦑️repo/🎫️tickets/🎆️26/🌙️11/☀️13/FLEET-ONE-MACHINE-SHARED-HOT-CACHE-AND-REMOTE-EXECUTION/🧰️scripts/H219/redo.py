"""H219: rebuilds the chain (stage-capacity -> stage-ownership; H175 landed 07:1x and is live) on the CURRENT live tree. usage: python3 -I redo.py
Sources: SP/H203/stage-H175, SP/H122/stage-H122 (H113 included), SP/H197/stage-H180. Conflict hunks are resolved by rule (add-add: both; the cache-gc executor hunk from SP/H193/h122-resolutions; policy needBytes live)."""
import os,re,shutil,subprocess,sys
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/"
S=os.path.dirname(os.path.abspath(__file__))+"/"
LIB="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
RX=re.compile(r"<<<<<<< stage\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> live\n",re.S)
def sh(*a): return subprocess.run(["python3","-I",*a],capture_output=True,text=True).stdout
def rd(p): return open(p,encoding="utf-8").read()
def wr(p,t): open(p,"w",encoding="utf-8").write(t)
def hunks(f,fn):
    t=rd(f);hs=RX.findall(t);it=iter(fn(hs));wr(f,RX.sub(lambda m:next(it),t))
def merge(stage,bl,out):
    shutil.rmtree(out,ignore_errors=True);print(sh(S+"merge.py",stage,bl,out).strip().splitlines()[-1])
H=SP+"H219/"
LIVE_ROOT="/Users/ueli/Documents/semio"
os.makedirs(H+"empty",exist_ok=True)
shutil.rmtree(H+"h175",ignore_errors=True);os.makedirs(H+"h175")
# H255: five live files (README, the tickets Go tests and package) were overwritten at 14:47:27 with the staged bytes of an earlier build of this chain by a writer that is not this lane; their pristine bytes are git HEAD's, which are the bases every earlier build recorded
for rel in("🧰️framework/🛍️products/🦑️repo/README.md",LIB+"🎫️tickets/🧪️tests/🔬️unit/🐹️.go",LIB+"🎫️tickets/🧪️tests/🧹️purge-generated/🐹️.go",LIB+"🎫️tickets/🧪️tests/🧫️fixtures/🧹️purge-generated/🧹️cases.json",LIB+"🎫️tickets/📦️packages/🐹️go/🔓️finish-reopen/🐹️.go"):
    rel=rel.replace(LIB+"🎫️tickets","🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets") if "🎫️tickets" in rel and rel.startswith(LIB) else rel
    os.makedirs(os.path.dirname(H+"h175/"+rel),exist_ok=True);open(H+"h175/"+rel,"wb").write(subprocess.run(["git","-C",LIVE_ROOT,"show","HEAD:"+rel],capture_output=True).stdout)
merge(SP+"H122/stage-H122",H+"h175",H+"cap")
D=H+"cap/"+LIB
hunks(D+"🏗️build/🩺️doctor/🧪️tests/🔎️probes/🟦️.ts",lambda hs:[c+a for a,b,c in hs])
hunks(D+"🏗️build/🩺️doctor/🧪️tests/🧫️fixtures/🔣️.json",lambda hs:[a+c for a,b,c in hs])
hunks(D+"🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts",lambda hs:[hs[0][0].split("\n")[0]+"\n"+hs[0][2],hs[1][2].replace("origin,write:(file,text)","origin,casRoot:casRootV1(context.environment),write:(file,text)",1)])
hunks(D+"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧩️images/🧪️tests/🔣️.json",lambda hs:[c for a,b,c in hs])
hunks(D+"🏗️build/🩺️doctor/🔎️probes/💾️storage/🟦️.ts",lambda hs:[hs[0][2].replace("{directory:string;capacityBytes:number;hostSharePercent?:number}>,rows","{directory:string}>,rows").replace("raises the declared capacity of a directory partition","raises the capacity of a directory partition to the grant of the host cache budget")])
hunks(D+"⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧱️units/🧪️tests/🟦️.ts",lambda hs:[hs[0][0].replace("profileLeaseResourceV1,","profileLeaseResourceV1,profileLivePortV1,",1),hs[1][0]+hs[1][2]])
hunks(D+"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json",lambda hs:['      "logicalSlackBytes": 1048576,\n'+hs[0][2][hs[0][2].index('      "needBytes"'):]])
R=rd(SP+"H193/h122-resolutions/"+LIB+"🏗️build/🧹️cache-gc/⌨️command/🟦️.ts").split("\n")
s=next(i for i,l in enumerate(R) if l.startswith("  const budgetModule=await import") and "hostBudget=" in l)
e=next(i for i,l in enumerate(R) if i>s and l.startswith("  const{refreshStaleImageIfQuiescentV1}"))
C=D+"🏗️build/🧹️cache-gc/⌨️command/🟦️.ts"
hunks(C,lambda hs:[hs[0][2].replace("partitions:budgetPolicy.partitions","partitions:repositoryResolvedPartitionsV1(root)"),"\n".join(R[s:e-1])+"\n"])
wr(C,rd(C).replace("{compactOnIdleV1,retireOversizeImagesV1}=await import","{compactOnIdleV1}=await import"))


def sub(path,old,new,count=1):
    s=rd(path);assert s.count(old)>=1,(path[-60:],old[:60]);wr(path,s.replace(old,new,count))
def line(path,no,old,new):
    L=rd(path).split("\n");assert old in L[no-1],(path[-50:],no,old);L[no-1]=L[no-1].replace(old,new,1);wr(path,"\n".join(L))
LIVE="/Users/ueli/Documents/semio/"
def take(dest,rel):
    os.makedirs(os.path.dirname(dest+rel),exist_ok=True);shutil.copy(H+"h175/"+rel if os.path.exists(H+"h175/"+rel) else LIVE+rel,dest+rel);return dest+rel
# capacity: the tools partition needs 6 GiB on every platform (policy needBytes): the README rows stated 8 GiB
README=H+"cap/🧰️framework/🛍️products/🦑️repo/README.md"
sub(README,"| `t` | tools: rustup, Bazel, Nx | at least 8 GiB |","| `t` | tools: rustup, Bazel, Nx | at least 6 GiB |")
sub(README,"`t` Werkzeuge (mindestens 8 GiB)","`t` Werkzeuge (mindestens 6 GiB)")
BUD=LIB+"⚡️caching/💾️storage/🔒️enforcement/📦️budget/"
RC="../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/"
sub(C,"{requireNativeStorageRootCapabilityV1}=await import(\""+RC+"🛂️root-capability/🟦️.ts\");","{requireNativeStorageRootCapabilityV1}=await import(\""+RC+"🛂️root-capability/🟦️.ts\"),{nativeImageLinkedV1}=await import(\""+RC+"🌐️platform/📋️contract/🟦️.ts\");")
sub(C,"stageRunning:()=>false,","stageRunning:()=>false,linked:purpose=>nativeImageLinkedV1(homeOf(purpose).directory),")
# capacity: the tools image test of the live landing stated the host share the new model deleted: it now states the need and the independent born size
T=D+"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🟦️.ts"
s=rd(T);a=s.index("/** 🧰️ The tools image is born with room for the Nx installer");b=s.index("\n});\n",a)+5
wr(T,s[:a]+"""/** 🧰️ The tools image is born with room for the Nx installer: a worker whose host had 15 GiB free once got a 1.5 GiB image whose whole free space (1.4 GiB after retiring every generation) stayed below the 1.5 GiB the cold publication demands, so its tools stage failed on every attempt; the declared need now decides whatever the host has free, and the independent Python model agrees on every platform. */
test("the tools image is never born smaller than the Nx installer demands, whatever the host has free",()=>{
 const installer=require("../../../../🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧬️schema/🔣️.json").definitions.Protocol.const.minimumInstallerAvailableBytes as number,headroom=require("../../../../🚀️bootstrap/🛠️tools/📦️sdk/🎟️capacity/📋️policy.json").maximumHeadroomBytes as number,
 needs=policy.partitions.tools.needBytes as Record<string,number>,floor=HOST_BUDGET_PURPOSES_V1[hostBudgetPurposeOfV1("tools")!]!.floorBytes;
 const independent=python(bornModel,schema.$defs.imageCap.const.maximumImageBytes,Object.entries(needs).map(([id,need])=>({id,need,floor}))) as Record<string,number>;
 expect(Object.keys(needs).sort()).toEqual(["darwin","linux","win32"]);
 for(const[platform,need]of Object.entries(needs)){
  expect(need,platform).toBeGreaterThanOrEqual(installer+headroom);
  const born=pinnedBornCapacityV1(join(tmpdir(),"semio-fixed-"+platform,"b","t"),need);
  expect(born,platform).toBe(Math.min(independent[platform]!,CAP));expect(born,platform).toBeGreaterThanOrEqual(installer+headroom);expect(born%mib,platform).toBe(0);
 }
});
"""+s[b:])
# capacity: the semio engine's products share reads the host-independent need basis
SEM=LIB+"🏗️build/🔧️tools/🐙️semio/"
IMP='import {repositoryPartitionNeedsV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧱️floors/🟦️.ts";'
for rel,old_imp,old_use in((SEM+"🔌️backend/🟦️.ts",'import budgetPolicy from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};',"(budgetPolicy as {partitions:{products:{maximumLogicalBytes:number}}}).partitions.products.maximumLogicalBytes"),(SEM+"🧪️tests/🟦️.ts",'import budget from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};',"(budget as {partitions:{products:{maximumLogicalBytes:number}}}).partitions.products.maximumLogicalBytes")):
    p=take(H+"cap/",rel);sub(p,old_imp,IMP);sub(p,old_use,"repositoryPartitionNeedsV1().products.maximumLogicalBytes")

DRAIN_OLD="drainOf=(partition:string)=>budgetModule.repositoryPartitionDrainMillisecondsV1(root,partition as RepositoryCachePartitionIdV1,reserve);"
DRAIN_NEW="drainOf=(partition:string)=>executor.hostBudgetDrainForModeV1(idleOnly?\"idle\":\"foreground\",budgetModule.repositoryPartitionDrainMillisecondsV1(root,partition as RepositoryCachePartitionIdV1,reserve));"
# capacity: the oversize retirement loop of live (`retireOversizeImagesV1`) is replaced by the executor: its types, function and tests are deleted (no dead code), its idle/foreground mode lives on in the executor
IDLE=LIB+"🏗️build/🧹️cache-gc/🛌️idle/"
p=take(H+"cap/",IDLE+"🟦️.ts");t=rd(p);wr(p,t[:t.index("/** 🪓️ What the retirement of one oversize image")].rstrip("\n")+"\n")
p=take(H+"cap/",IDLE+"🧪️tests/🟦️.ts");t=rd(p);t=t[:t.index("const ORACLE=")].rstrip("\n")+"\n"
wr(p,t.replace("compactOnIdleV1,planIdleCompactionV1,retireOversizeImagesV1,type IdleCompactionPortsV1,type OversizeRetirementPortsV1}","compactOnIdleV1,planIdleCompactionV1,type IdleCompactionPortsV1}"))
EX=D+"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🏦️host-budget/"
sub(EX+"⚙️executor/🟦️.ts","/** 📍️ The file of the executor state","/** 🫗️ The writer drain a retirement may wait for under pressure: none when idle (one immediate attempt), the pressure drain in the foreground. @see ../../../../../../🏗️build/🧹️cache-gc/⌨️command/🟦️.ts */\nexport function hostBudgetDrainForModeV1(mode:\"idle\"|\"foreground\",pressureDrainMilliseconds:number):number{return mode===\"idle\"?0:pressureDrainMilliseconds;}\n\n/** 📍️ The file of the executor state")
sub(EX+"🧪️tests/🟦️.ts","import{HostBudgetDeferredV1,executeHostBudgetPlanV1,","import{HostBudgetDeferredV1,executeHostBudgetPlanV1,hostBudgetDrainForModeV1,")
tt=EX+"🧪️tests/🟦️.ts"
wr(tt,rd(tt).rstrip("\n")+"""

test("an idle retirement never requests a writer drain under pressure, a foreground one waits the pressure drain; the waits equal an independent SQL model",()=>{
 const cases=[{mode:"idle",pressureDrain:180000},{mode:"idle",pressureDrain:0},{mode:"foreground",pressureDrain:180000},{mode:"foreground",pressureDrain:0}] as const;
 const oracle=spawnSync("python3",["-I","-c","import json,sqlite3,sys; rows=json.load(sys.stdin); db=sqlite3.connect(':memory:'); print(json.dumps([db.execute(\\"select case when ?='idle' then 0 else ? end\\",(row['mode'],row['pressureDrain'])).fetchone()[0] for row in rows]))"],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(cases.map(row=>hostBudgetDrainForModeV1(row.mode,row.pressureDrain))).toEqual(JSON.parse(oracle.stdout));
});
""")
sub(C,DRAIN_OLD,DRAIN_NEW)
B2=H+"B2";shutil.rmtree(B2,ignore_errors=True);shutil.copytree(H+"h175",B2);shutil.copytree(H+"cap",B2,dirs_exist_ok=True)
import hashlib,json
src=H+"own-src";shutil.rmtree(src,ignore_errors=True);os.makedirs(src+"/base");os.symlink(SP+"H197/stage-H180/tree",src+"/tree")
j=json.load(open(SP+"H197/stage-H180/stage.json"));o187=json.load(open(SP+"H187/stage-H180/stage.json"))["bases"];k=0
for p in list(j["bases"]):
    c=[SP+"H197/pre3/"+p,SP+"H122/stage-H122/tree/"+p,SP+"H175/stage/tree/"+p,SP+"H197/stage-H180/base/"+j["bases"][p]]
    if p in o187: c.append(SP+"H187/stage-H180/base/"+o187[p])
    ours=set(open(SP+"H197/stage-H180/tree/"+p,encoding="utf-8").read().split("\n"))
    c=[x for x in c if os.path.exists(x)];b=min(c,key=lambda x:len(ours^set(open(x,encoding="utf-8").read().split("\n"))));data=open(b,"rb").read();h=hashlib.sha256(data).hexdigest()
    if h!=j["bases"][p]: k+=1
    j["bases"][p]=h;open(src+"/base/"+h,"wb").write(data)
json.dump(j,open(src+"/stage.json","w"),ensure_ascii=False);print("ancestor bases re-derived for",k,"files")
merge(src,B2,H+"own")
O=H+"own/"+LIB
hunks(O+"🏗️build/🧹️cache-gc/⌨️command/🟦️.ts",lambda hs:[hs[0][0].replace(DRAIN_OLD,DRAIN_NEW),hs[1][0].replace("🛂️root-capability/🟦️.ts\");","🛂️root-capability/🟦️.ts\"),{nativeImageLinkedV1}=await import(\""+"../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts\");")])
hunks(O+"⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts",lambda hs:[hs[0][0].replace("for(const file of files){try{","for(const file of files){if(isPlacementV1(file)){if(dropDeadPlacementV1(join(directory,file),nowMs,3600000))temporary++;continue;}try{",1)])
hunks(O+"🏗️build/🩺️doctor/🧪️tests/🧫️fixtures/🔣️.json",lambda hs:[a+c for a,b,c in hs])
hunks(O+"⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/🟦️.ts",lambda hs:[hs[0][2].replace("grace=options.graceMilliseconds??SLOT_GRACE_MILLISECONDS_V1;","grace=options.graceMilliseconds??Math.max(SLOT_GRACE_MILLISECONDS_V1,HOST_BUDGET_RETENTION_POLICY_V1.minimumAgeMilliseconds);",1)])

# H255: conflicts against the landings of 09:00-14:00 (live moved through H238/H253/H216/...)
D1=O+"🏗️build/🩺️doctor/"
hunks(D1+"🟦️.ts",lambda hs:[hs[0][2].rstrip("\n").replace("remoteRetention?:RemoteRetentionFactsV1;sidecarCode","remoteRetention?:RemoteRetentionFactsV1;unowned?:readonly Readonly<{path:string;bytes:number;idleDays:number;action:\"keep\"|\"reclaim\";reason:string}>[];quietRetire?:readonly Readonly<{image:string;state:\"waiting\"|\"timed-out\";waitedMinutes:number;holders:readonly string[]}>[];ticketLeftover?:readonly Readonly<{path:string;bytes:number;idleHours:number}>[];sidecarCode")+"\n"])
hunks(D1+"📖️rules/🔣️.json",lambda hs:[a+c for a,b,c in hs])
hunks(D1+"🧪️tests/🐍️.py",lambda hs:[c+a for a,b,c in hs])
hunks(D1+"🧮️analysis/🟦️.ts",lambda hs:[a+c for a,b,c in hs])
hunks(D1+"🔎️probes/⚡️caches/🟦️.ts",lambda hs:[hs[0][0].replace('import type {DoctorPolicyV1,RemoteRetentionFactsV1} from "../../🟦️.ts";\n','')+hs[0][2],hs[1][0].replace("  const remoteRetention=await remoteRetentionFactsV1(ports);\n","  const remoteRetention=await remoteRetentionFactsV1(ports),sidecarCode=sidecarCodeFactsV1(ports);\n").replace("...remoteRetention===undefined?{}:{remoteRetention}}}};","...remoteRetention===undefined?{}:{remoteRetention},...sidecarCode.length===0?{}:{sidecarCode}}}};")])
RC1=O+"🏗️build/🌐️remote-cache/🧹️collector/🟦️.ts"
hunks(RC1,lambda hs:[hs[0][2].replace("bounds.now-stored<bounds.minimumAgeMilliseconds)below","hostBudgetRetentionYoungV1(bounds.now,stored,bounds.minimumAgeMilliseconds))below"),hs[1][2].replace("left.accessed-right.accessed||(left.key<right.key?-1:left.key>right.key?1:0)","hostBudgetRetentionCompareV1({id:left.key,lastReadMs:left.accessed},{id:right.key,lastReadMs:right.accessed})")])
hunks(O+"🏗️build/🏃️execution/🧬️schema/🌐️remote-cache.json",lambda hs:[hs[0][2].replace("entries younger than minimumAgeSeconds are the last","entries younger than the minimum age of the host budget retention rule (one rule for the local unit store and this cache) are the last",1)])
LS=O+"🧼️workspace-cleanup/🏠️local-outputs/🧬️schema/🔣️.json"
hunks(LS,lambda hs:[hs[0][0].replace('"open-ticket", "unknown-ticket"','"open-ticket", "open-pressure", "unknown-ticket"',1)])
TGF=O+"🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts"
# H262: design collision with H243/H259/H264 (live 16:26): a collection somebody REQUESTS (`repo fleet collect`, requested/dryRun) removes the output on this worker; only the unrequested background sweep is plan-only by law (it reports `leftover`, ticket_close and the owner remove). Built from the live file, not merged.
def hybrid():
    t=rd(LIVE+rel_tg)
    def put(old,new,count=1):
        nonlocal t;assert t.count(old)>=1,old[:80];t=t.replace(old,new,count)
    put('import{LOCAL_OUTPUT_POLICY_V1,auditLocalOutputV1,decideLocalOutputRemovalV1,localOutputHoldersV1,localOutputTicketStatusV1,localOutputVerdictTextV1,type LocalOutputAuditRowV1,type LocalOutputReasonV1,type LocalOutputStatusV1}from"../../../../../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts";','import{LOCAL_OUTPUT_POLICY_V1,auditLocalOutputV1,decideLocalOutputRemovalV1,localOutputHoldersV1,localOutputTicketStatusV1,localOutputVerdictTextV1,writeLocalOutputLeftoverV1,type LocalOutputAuditRowV1,type LocalOutputLeftoverV1,type LocalOutputReasonV1,type LocalOutputStatusV1}from"../../../../../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts";\nimport{liveTicketWritersV1}from"../../../../../🧼️workspace-cleanup/🏠️local-outputs/✍️writers/🟦️.ts";')
    put('state:"removed"|"would-remove"|"kept"|"unknown"|"failed";','state:"removed"|"would-remove"|"leftover"|"kept"|"unknown"|"failed";')
    put("/** 🧾️ What the sweep found in one `🗑️generated` folder: removed, would be removed (dry run),","/** 🧾️ What the sweep found in one `🗑️generated` folder: removed, would be removed (dry run), left behind by `ticket_close` (`leftover`: the unrequested sweep only reports, never removes),")
    put("requested?:boolean;dryRun?:boolean;signal?:AbortSignal;","requested?:boolean;dryRun?:boolean;signal?:AbortSignal;record?(record:LocalOutputLeftoverV1):string|undefined;")
    put("`.gitignore` and the boundary policy keep these folders out","Only a requested collection removes (the requester is the owner of the decision); the unrequested background sweep is plan-only by law: it reports, as `leftover`, what `ticket_close` or the owner should have removed, and writes the list to `.cache/f/local-outputs/leftover.json` for `repo doctor`, never removing anything. `.gitignore` and the boundary policy keep these folders out")
    put("erase=options.remove??","publish=options.record??((value:LocalOutputLeftoverV1)=>writeLocalOutputLeftoverV1(root,value)),erase=options.remove??")
    put("const holdersOf=options.holders??((ticketFolder:string,folder:string,signal?:AbortSignal)=>localOutputHoldersV1(ticketFolder,folder,{signal}));","const holdersOf=options.holders??(async(ticketFolder:string,folder:string,signal?:AbortSignal)=>{const found=await localOutputHoldersV1(ticketFolder,folder,{signal});return found===null?null:[...new Set([...found,...liveTicketWritersV1(root,ticketFolder).map(row=>row.pid)])].sort((left,right)=>left-right);});")
    put('const verdict=(lang:"en"|"de")=>outcome==="failed"?say(lang,"sweep.failed",{path:row.path,message:row.message??""}):','const verdict=(lang:"en"|"de")=>outcome==="failed"?say(lang,"sweep.failed",{path:row.path,message:row.message??""}):outcome==="reported"?say(lang,"sweep.leftover",{path:row.path,files:row.files,bytes:formatDiskBytesV1(row.bytes),hours:row.idleHours},reason):')
    put('  const values={path,files:measured.files,bytes:formatDiskBytesV1(measured.bytes),hours:idleHours};\n','  const values={path,files:measured.files,bytes:formatDiskBytesV1(measured.bytes),hours:idleHours};\n  if(options.requested!==true){const left={...row,state:"leftover"as const,reason:final.reason};findings.push(left);record(left,"reported",final.reason);options.report?.(text("sweep.leftover",values,final.reason));continue;}\n')
    put(" return Object.freeze(findings);\n}"," if(options.requested!==true){const note=publish({version:1,atMs:now(),complete:findings.every(row=>row.state!==\"unknown\"),folders:findings.filter(row=>row.state===\"leftover\").map(row=>({path:row.path,files:row.files,bytes:row.bytes,idleHours:row.idleHours,reason:row.reason as\"age\"|\"big\"|\"pressure\"|\"open-pressure\"}))});if(note!==undefined)options.report?.(note);}\n return Object.freeze(findings);\n}")
    wr(TGF,t)
SCH="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🧬️schema/🔣️.json"
def schema_hybrid():
    t=rd(LIVE+SCH)
    def put(old,new):
        nonlocal t;assert t.count(old)==1,old[:80];t=t.replace(old,new)
    put("This sweep is the one designated local worker that clears them: only folders of CLOSED tickets, only when no live process works on them, only after the idle limits of the local output policy, always with a dry run available and every decision written to the audit log. An open ticket's output is never touched.","A collection somebody requests (`repo fleet collect`) clears them here, always with a dry run available; the background sweep is plan-only: it never removes anything (ticket_close removes the output of a closed ticket and the owner the output of an open one) and reports as left behind the folders of CLOSED tickets that ticket_close should have removed, when no live process works on them and the idle limits of the local output policy have passed. Every decision is written to the audit log.")
    put("Dieser Sweep ist der eine bestimmte lokale Worker, der sie aufräumt: nur Ordner GESCHLOSSENER Tickets, nur wenn kein laufender Prozess daran arbeitet, nur nach den Ruhegrenzen der Richtlinie für lokale Ausgaben, stets mit Probelauf und jede Entscheidung im Prüfprotokoll. Ausgaben eines offenen Tickets werden nie angerührt.","Eine angeforderte Bereinigung (`repo fleet collect`) räumt sie hier auf, stets mit Probelauf; der Sweep im Hintergrund meldet nur: er entfernt nie etwas (ticket_close entfernt die Ausgabe eines geschlossenen Tickets, der Eigentümer die eines offenen) und meldet als zurückgeblieben die Ordner GESCHLOSSENER Tickets, die ticket_close hätte entfernen sollen, wenn kein laufender Prozess daran arbeitet und die Ruhegrenzen der Richtlinie für lokale Ausgaben verstrichen sind. Jede Entscheidung steht im Prüfprotokoll.")
    i=t.index('"sweep.removed": {');j=t.index("\n          },",i)+len("\n          },")
    put(t[i:j],t[i:j]+'\n          "sweep.leftover": {\n            "en": "Ticket output {path} was left behind by ticket_close: {files} files, {bytes}, untouched for {hours} h ({why}). The worker only reports it; run ticket_close for the ticket again to remove it.",\n            "de": "Die Ticket-Ausgabe {path} blieb nach ticket_close zurück: {files} Dateien, {bytes}, seit {hours} h unberührt ({why}). Der Worker meldet sie nur; ticket_close für das Ticket erneut ausführen, um sie zu entfernen."\n          },')
    wr(H+"own/"+SCH,t)
rel_tg="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts"
hybrid()
schema_hybrid()
hunks(O+"🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🧪️tests/🟦️.ts",lambda hs:[hs[0][2].rsplit("test(\"a short volume",1)[0]+hs[0][0]])

# ownership: the quiet retirement speaks the outcome words of the ports (journal, skipped)
Q=O+"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🏦️host-budget/🕰️quiet-retire/"
for rel in("🟦️.ts","🧪️tests/🐍️.py","🧬️schema/🔣️.json"):
    wr(Q+rel,rd(Q+rel).replace("not-due","skipped").replace("refused","journal"))
sub(Q+"🧪️tests/🐍️.py","poll * 3 + 1, 600000])","poll * 3 + 1, 600000 if poll >= 1000 else poll * 40])")
sub(O+"🏗️build/🧹️cache-gc/⌨️command/🟦️.ts",'status as "held"|"retired"|"refused"|"not-due"','status as "held"|"retired"|"journal"|"skipped"')
sub(O+"🏗️build/🧹️cache-gc/⌨️command/🟦️.ts"," const collectOwners=async(dryRun:boolean):Promise<void>=>{\n"," const collectOwners=async(dryRun:boolean):Promise<void>=>{\n  const signal=invocation.control.signal;\n")
# ownership: typed fixtures
HB=O+"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🏦️host-budget/"
line(HB+"🕰️quiet-retire/🧪️tests/🟦️.ts",30,".toEqual(row.expected)",".toEqual(row.expected as never)")
line(HB+"🗂️owners/🧪️tests/🟦️.ts",22,".toEqual(row.expected)",".toEqual(row.expected as never)")
line(HB+"🗂️owners/🧪️tests/🟦️.ts",68,".toBe(reason)",".toBe(reason as never)")
line(HB+"🛡️retention/🧪️tests/🟦️.ts",16,".toEqual(row.expected)",".toEqual(row.expected as never)")
line(HB+"🛡️retention/🧪️tests/🟦️.ts",31,".toEqual(shared.eligible)",".toEqual([...shared.eligible])")
line(O+"🧼️workspace-cleanup/🏠️local-outputs/🧪️tests/🔐️ownership/🟦️.ts",34,".toBe(row.expected)",".toBe(row.expected as never)")
# ownership: the ticket output test names the writer registration
CS=take(H+"own/","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🧱️command-source/🟦️.ts")
sub(CS,"  const made: string[] = [];\n","  const made: string[] = [];\n  const registered: string[] = [];\n")
sub(CS,"    makeDirectory: (path: string) => made.push(path),\n  };","    makeDirectory: (path: string) => made.push(path),\n    register: (path: string) => registered.push(path),\n  };")
sub(CS,"  expect(made).toEqual([dirname(selected), selected]);\n","  expect(made).toEqual([dirname(selected), selected]);\n  expect(registered).toEqual([dirname(dirname(selected))]);\n")
# ownership: one retention rule (the remote cache policy carries no minimum age): the sidecar read of the landed H175 follows the hosted server
SC=O+"🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts"
os.makedirs(os.path.dirname(SC),exist_ok=True);shutil.copy(LIVE+LIB+"🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts",SC)
sub(SC,"minimumAgeMilliseconds:policy.retention.minimumAgeSeconds*1000","minimumAgeMilliseconds:HOST_BUDGET_RETENTION_POLICY_V1.minimumAgeMilliseconds")
s=rd(SC).split("\n");k=max(i for i,l in enumerate(s[:40]) if l.startswith("import "));s.insert(k+1,'import {HOST_BUDGET_RETENTION_POLICY_V1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🏦️host-budget/🛡️retention/🟦️.ts";');wr(SC,"\n".join(s))

# ownership: an idle retirement makes one immediate attempt (no quiet wait), a foreground one waits the authored bound
sub(Q+"🟦️.ts","/** 👥️ The holders as one line for people","/** 🛌️ The bound of the quiet wait of a mode: none when idle (one immediate attempt, then the timed-out record), the authored bound in the foreground. */\nexport function quietMaximumWaitForModeV1(mode:\"idle\"|\"foreground\"):number{return mode===\"idle\"?0:P.maximumWaitMilliseconds;}\n/** 👥️ The holders as one line for people",1)
sub(Q+"🧪️tests/🟦️.ts","quietLineV1,readQuietRetiresV1,","quietLineV1,quietMaximumWaitForModeV1,readQuietRetiresV1,")
qt=Q+"🧪️tests/🟦️.ts"
wr(qt,rd(qt).rstrip("\n")+"""

test("an idle retirement makes one immediate attempt and leaves a timed-out record, a foreground one waits its bound; the bounds equal an independent Python model",async()=>{
 const run=spawnSync("python3",["-I","-c","import json,sys; print(json.dumps([0 if m=='idle' else 600000 for m in json.load(sys.stdin)]))"],{input:JSON.stringify(["idle","foreground"]),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);expect((["idle","foreground"] as const).map(quietMaximumWaitForModeV1)).toEqual(JSON.parse(run.stdout));
 const idle=world(["held","held","held"]),foreground=world(["held","held","retired"]);
 expect(await waitForQuietRetireV1({image:"r",directory:directory(),attempt:idle.attempt,now:idle.now,sleep:idle.sleep,maximumWaitMs:quietMaximumWaitForModeV1("idle"),announce:idle.announce})).toMatchObject({kind:"timed-out",polls:1,waitedMs:0});
 expect(await waitForQuietRetireV1({image:"r",directory:directory(),attempt:foreground.attempt,now:foreground.now,sleep:foreground.sleep,maximumWaitMs:quietMaximumWaitForModeV1("foreground"),announce:foreground.announce})).toMatchObject({kind:"retired",polls:3,waitedMs:2*policy.pollMilliseconds});
});
""")
sub(O+"🏗️build/🧹️cache-gc/⌨️command/🟦️.ts","quiet.waitForQuietRetireV1({image:purpose,directory:imagesDirectory,attempt,","quiet.waitForQuietRetireV1({image:purpose,directory:imagesDirectory,attempt,maximumWaitMs:quiet.quietMaximumWaitForModeV1(idleOnly?\"idle\":\"foreground\"),")

# ownership: the language catalog is strict (no placeholder without value, no value without placeholder): every reason gets exactly the values of its text
LO=O+"🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts"
sub(LO,"/** 🧾️ The bilingual sentence of a verdict","/** 🧩️ The values a reason text names, exactly: the pids of a holder or a live writer, the ticket of a foreign ticket. */\nexport function localOutputReasonValuesV1(reason:string,ticket:string|undefined,pids:readonly number[]):Record<string,string>{return reason===\"foreign-ticket\"?{ticket:ticket??\"\"}:reason===\"held\"||reason===\"writers-live\"?{pids:pids.join(\", \")}:{};}\n\n/** 🧾️ The bilingual sentence of a verdict")
sub(LO,"holders:readonly number[]|null,language:LocalOutputLanguageV1=\"both\"):string{\n const reason=localOutputTextV1(\"reason.\"+decision.reason,decision.reason===\"held\"?{pids:(holders??[]).join(\", \")}:{},language);","holders:readonly number[]|null,language:LocalOutputLanguageV1=\"both\",ticket?:string):string{\n const reason=localOutputTextV1(\"reason.\"+decision.reason,localOutputReasonValuesV1(decision.reason,ticket,holders??[]),language);")
sub(LO,"localOutputTextV1(\"reason.\"+code,{ticket:ticket??\"\",pids:pids.join(\", \")},\"en\")","localOutputTextV1(\"reason.\"+code,localOutputReasonValuesV1(code,ticket,pids),\"en\")")
sub(LO,"localOutputTextV1(\"reason.\"+code,{ticket:ticket??\"\",pids:pids.join(\", \")},\"de\")","localOutputTextV1(\"reason.\"+code,localOutputReasonValuesV1(code,ticket,pids),\"de\")")
# ownership: one variant bound for unit entries and build runs: the overflow walk spares every variant the retention rule protects, so lookups read all variants (never only the newest eight: a protected ninth would be unreachable)
ST=O+"⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts"
OVER_OLD=' try{const names=readdirSync(directory).filter(file=>file.endsWith(".json")).sort(),nowMs=Date.now();for(const old of names.slice(0,Math.max(0,names.length-policy.key.maximumVariants))){const created=Number(old.split("-")[0]);if(Number.isSafeInteger(created)&&hostBudgetRetentionYoungV1(nowMs,created))break;evictEntryFileV1(root,join(directory,old),"variant-cap","write",entry.crate);}}catch{}'
RUN_OLD=' try{const names=readdirSync(directory).filter(file=>file.endsWith(".json")).sort();for(const old of names.slice(0,Math.max(0,names.length-policy.key.maximumVariants)))rmSync(join(directory,old),{force:true});}catch{}'
sub(ST,OVER_OLD," evictOverflowVariantsV1(root,directory,entry.crate);")
sub(ST,RUN_OLD," evictOverflowVariantsV1(root,directory);")
sub(ST,"/** 🔎️ Returns the newest entry of `key`","/** 🛡️ Drops the oldest variants beyond the bound of one key except those the one retention rule protects: the walk stops at the first variant younger than the minimum age, so every young variant stays findable. */\nfunction evictOverflowVariantsV1(root:string,directory:string,crate?:string):void{\n"+OVER_OLD.replace("entry.crate","crate")+"\n}\n\n/** 🔎️ Returns the newest entry of `key`")
t=rd(ST);assert t.count("for(const name of names.slice(0,policy.key.maximumVariants)){")==2;wr(ST,t.replace("for(const name of names.slice(0,policy.key.maximumVariants)){","for(const name of names){"))
# ownership: ticket_close takes the whole generated folder of the closed ticket (live writers excepted): the two live finish tests of the oversize rule and of the fresh-file writer rule are replaced by one test of the close; the registered-writer rule is tested in tests/purge-generated
UT=take(H+"own/","🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets/🧪️tests/🔬️unit/🐹️.go")
u=rd(UT);a=u.index("func TestFinishTicketPurgesOnlyOversizedGeneratedOutput");b=u.index("func TestPurgeClosedTicketsNeverTouchesAnOpenTicket")
wr(UT,u[:a]+"""func TestFinishTicketTakesTheWholeGeneratedFolderOfTheClosedTicket(t *testing.T) {
	_, ticketJSON, ticket := finishableTicket(t)
	ticketDir := filepath.Dir(ticketJSON)
	generated := filepath.Join(ticketDir, TicketGeneratedDirectory)
	const mib = 1024 * 1024
	taken := []string{
		filepath.Join(generated, "large.bin"),
		filepath.Join(generated, "small.log"),
		filepath.Join(generated, "nested", "blob.bin"),
	}
	kept := []string{
		filepath.Join(ticketDir, "authored-large.bin"),
		filepath.Join(ticketDir, "authored-dir", "blob.bin"),
	}
	for index, path := range append(append([]string{}, taken...), kept...) {
		writeSparseTicketArtifact(t, path, int64(index%2)*5*mib+1)
	}
	if err := FinishTicket(ticket, "Summary", []string{"changed.txt"}, true, false); err != nil {
		t.Fatalf("FinishTicket failed: %v", err)
	}
	if ticket.Status != model.TicketStatusClosed {
		t.Fatalf("ticket status = %v, want closed", ticket.Status)
	}
	if _, err := os.Stat(generated); !os.IsNotExist(err) {
		t.Fatalf("the generated folder of the closed ticket must be gone: %v", err)
	}
	for _, path := range append(kept, ticketJSON) {
		if _, err := os.Stat(path); err != nil {
			t.Fatalf("expected kept: %s (%v)", path, err)
		}
	}
}

"""+u[b:])
# H255: ONE capacity model. The directory-grow pass of the landed image stage (H216) read the declared capacity table (capacityBytes, hostSharePercent) that this stage deletes: its target is now the grant of the host cache budget (pinnedBornCapacityV1: what a new image of the partition is born with, never below its declared need), `small` when the grant does not meet the need or the host has no room
PR=D+"🏗️build/🩺️doctor/🔎️probes/💾️storage/🟦️.ts"
s=rd(PR);a=s.index("/** 🧭️ What one pass does about the capacity of a directory partition");b=s.index("/** 🔌️ What the directory pass reads from the world")
DECISION='''/** 🧭️ What one pass does about the capacity of a directory partition: nothing (no need declared or the capacity holds it), `grow` to the grant of the host cache budget (the capacity a new image of the partition would be born with: the planned share, never below the need, `pinnedBornCapacityV1`), or `small` when the grant does not meet the need (`grant`: the budget cannot give the partition what its writers need) or the host cannot hold what the partition may still add (`host-short`: its free bytes are below the target minus the bytes already inside; an unknown host free space is not short). Pure and language-agnostic.
 * @see ../../🧪️tests/💾️small-image/🟦️.ts */
export type DirectoryGrowFactsV1=Readonly<{capacityBytes:number;needBytes:number;grantBytes:number;hostFreeBytes:number|undefined;usedBytes:number}>;
export type DirectoryGrowDecisionV1=Readonly<{kind:"none"}|{kind:"grow";targetBytes:number}|{kind:"small";reason:"grant"|"host-short"}>;
export function directoryGrowDecisionV1(facts:DirectoryGrowFactsV1):DirectoryGrowDecisionV1{
 if(facts.needBytes<=0||facts.capacityBytes>=facts.needBytes)return{kind:"none"};
 if(facts.grantBytes<facts.needBytes)return{kind:"small",reason:"grant"};
 if(facts.hostFreeBytes!==undefined&&facts.hostFreeBytes<facts.grantBytes-facts.usedBytes)return{kind:"small",reason:"host-short"};
 return{kind:"grow",targetBytes:facts.grantBytes};
}

'''
wr(PR,s[:a]+DECISION+s[b:])
sub(PR,"/** 🔌️ What the directory pass reads from the world, replaceable by a test: the free bytes of the host volume of a partition, the bytes inside it, how its exclusive lease is taken and the effects of the growth. */","/** 🔌️ What the directory pass reads from the world, replaceable by a test: the free bytes of the host volume of a partition, the bytes inside it, the grant of the host cache budget for a partition and its need, how its exclusive lease is taken and the effects of the growth. */")
sub(PR,"usedBytes?:(directory:string,signal:AbortSignal)=>Promise<number>;lease?","usedBytes?:(directory:string,signal:AbortSignal)=>Promise<number>;grantBytes?:(directory:string,needBytes:number)=>number;lease?")
sub(PR,"const declared=budget.partitions as Record<string,{directory:string;capacityBytes:number;hostSharePercent?:number}>,rows:ImageGrowRowV1[]=[];","const declared=budget.partitions as Record<string,{directory:string}>,rows:ImageGrowRowV1[]=[];")
sub(PR,"row:Readonly<{directory:string;capacityBytes:number;hostSharePercent?:number}>,dryRun","row:Readonly<{directory:string}>,dryRun")
sub(PR,"const decide=(capacityBytes:number)=>directoryGrowDecisionV1({capacityBytes,needBytes:need,declaredBytes:row.capacityBytes,hostSharePercent:row.hostSharePercent??0,hostFreeBytes:host,usedBytes:used});","const grant=(world.grantBytes??pinnedBornCapacityV1)(directory,need),decide=(capacityBytes:number)=>directoryGrowDecisionV1({capacityBytes,needBytes:need,grantBytes:grant,hostFreeBytes:host,usedBytes:used});")
SI=D+"🏗️build/🩺️doctor/🧪️tests/💾️small-image/"
for f in("🔣️.json","🐍️.py","🟦️.ts"): take(H+"cap/",LIB+"🏗️build/🩺️doctor/🧪️tests/💾️small-image/"+f)
GI=1024**3;ND=6*GI;ND2=31656509440
def case(name,cap,need,grant,free,used,expected): return {"name":name,"facts":{"capacityBytes":cap,"needBytes":need,"grantBytes":grant,"hostFreeBytes":free,"usedBytes":used},"expected":expected}
cases=[
 case("capacity holds the need",ND,ND,8*GI,68000000000,100000000,{"kind":"none"}),
 case("capacity above the need",8*GI,ND,8*GI,68000000000,100000000,{"kind":"none"}),
 case("no need declared",1572864000,0,8*GI,68000000000,100000000,{"kind":"none"}),
 case("born 1.5 GiB on a roomy host grows to the grant",1572864000,ND,6798966784,68000000000,61000000,{"kind":"grow","targetBytes":6798966784}),
 case("a grant equal to the need grows to the need",1572864000,ND,ND,20000000000,61000000,{"kind":"grow","targetBytes":ND}),
 case("host free equal to target minus used is room enough",1572864000,ND,ND,ND-100000000,100000000,{"kind":"grow","targetBytes":ND}),
 case("one byte less than target minus used is short",1572864000,ND,ND,ND-100000000-1,100000000,{"kind":"small","reason":"host-short"}),
 case("unknown host free space is not short",1572864000,ND,ND,None,100000000,{"kind":"grow","targetBytes":ND}),
 case("a grant one MiB below the need is small whatever the host has free",1572864000,ND,ND-1048576,68000000000,100000000,{"kind":"small","reason":"grant"}),
 case("a grant not above the capacity is small",4*GI,ND,4*GI,68000000000,100000000,{"kind":"small","reason":"grant"}),
 case("bytes already inside count as room",1572864000,ND,ND,5100000000,1400000000,{"kind":"grow","targetBytes":ND}),
 case("a grant above the need on a roomy host grows to the whole grant",1572864000,ND,8*GI,200000000000,61000000,{"kind":"grow","targetBytes":8*GI}),
 case("dependencies 24 GiB against 29.5 GiB on a roomy host",25769803776,ND2,ND2,100000000000,24000000000,{"kind":"grow","targetBytes":ND2}),
 case("dependencies 24 GiB on a nearly full host",25769803776,ND2,ND2,3000000000,24000000000,{"kind":"small","reason":"host-short"}),
 case("a grant of 32 GiB for a need of 29.5 GiB",25769803776,ND2,32*GI,100000000000,24000000000,{"kind":"grow","targetBytes":32*GI}),
]
wr(SI+"🔣️.json",json.dumps({"cases":cases},indent=1,ensure_ascii=False)+"\n")
ORACLE='''import json,sys
def decide(f):
    need,cap,grant=f["needBytes"],f["capacityBytes"],f["grantBytes"]
    if need<=0 or cap>=need:
        return {"kind":"none"}
    if grant<need:
        return {"kind":"small","reason":"grant"}
    free=f["hostFreeBytes"]
    if free is not None and free<grant-f["usedBytes"]:
        return {"kind":"small","reason":"host-short"}
    return {"kind":"grow","targetBytes":grant}
if __name__=="__main__":
    data=json.load(sys.stdin)
    print(json.dumps({case["name"]:decide(case["facts"]) for case in data["cases"]}))
'''
wr(SI+"🐍️.py",ORACLE)
TS=SI+"🟦️.ts"
sub(TS,"a directory image (Linux, Windows) born below the declared need of its platform raises itself between stages when the host has room","a directory image (Linux, Windows) born below the declared need of its platform raises itself between stages to the grant of the host cache budget when the host has room")
GRANT_TEST='''test("the grant of the host cache budget decides the capacity an image grows to; a grant below the need leaves it small and says so",async()=>{
 for(const platform of["linux","win32"] as const){
  const root=fresh(),directory=born(root,24*GiB,platform),asked:number[]=[];
  const rows=await growImagesV1(ports(root,platform),false,world({files:journaled([]),grantBytes:(path,needBytes)=>{asked.push(needBytes);return needBytes+2*GiB;}}));
  expect(new Set(asked)).toEqual(new Set([need(platform)]));
  expect(rows).toEqual([{id:"dependencies",state:"grown",addedBytes:need(platform)+2*GiB-24*GiB}]);
  expect(described(directory)).toEqual({capacity:need(platform)+2*GiB,consistent:true,strays:[],content:"cache bytes"});
  const short=fresh(),other=born(short,24*GiB,platform),before=described(other);
  const refused=await growImagesV1(ports(short,platform),false,world({grantBytes:(path,needBytes)=>needBytes-MiB}));
  expect(refused).toHaveLength(1);expect(refused[0]).toMatchObject({id:"dependencies",state:"skipped",kind:"small"});
  expect(described(other)).toEqual(before);
 }
});

'''
sub(TS,'test("a dry run names the image and changes nothing;',GRANT_TEST+'test("a dry run names the image and changes nothing;')

# H255: design collision with H238 (live 12:52): live lets the sweep REMOVE an open ticket's big long idle folder under pressure (`open-pressure`); this stage makes the local output worker plan-only by law (actor verdict `worker-plan-only`: ticket_close removes closed output, the owner removes its own). The law wins; the new reason is reported, not removed
LO2=O+"🧼️workspace-cleanup/🏠️local-outputs/"
sub(LO2+"🟦️.ts",'idleHours:number;reason:"age"|"big"|"pressure"}','idleHours:number;reason:"age"|"big"|"pressure"|"open-pressure"}')
sub(LO2+"🧬️schema/🔣️.json",'"reason": { "enum": ["age", "big", "pressure"] }','"reason": { "enum": ["age", "big", "pressure", "open-pressure"] }')
TG=O+"🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/"
TT=TG+"🧪️tests/🟦️.ts"
sub(TT,'test("an open ticket loses a big, long idle folder only while the volume is short, never a small or recent one or one a process holds",','test("an open ticket\'s big, long idle folder is reported as left behind only while the volume is short, never a small or recent one or one a process holds, and nothing is removed",')
sub(TT,'expect(by(held)).toEqual({BIG:["kept","held"],SMALL:["kept","open-ticket"],RECENT:["kept","recent"]});','expect(by(held)).toEqual({BIG:["kept","held"],SMALL:["kept","open-ticket"],RECENT:["kept","recent"]});')
sub(TT,'expect(by(real)).toEqual({BIG:["removed","open-pressure"],SMALL:["kept","open-ticket"],RECENT:["kept","recent"]});\n  expect(existsSync(join(base,"BIG/🗑️generated"))).toBe(false);','expect(by(real)).toEqual({BIG:["leftover","open-pressure"],SMALL:["kept","open-ticket"],RECENT:["kept","recent"]});\n  expect(existsSync(join(base,"BIG/🗑️generated"))).toBe(true);')
sub(TT,"expect(shape(asked)).toEqual(shape(await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>short,dryRun:true})));","expect(shape(await sweepTicketGeneratedV1(root,{...quiet,now:()=>NOW,volume:()=>short})).map(row=>[row[0],row[1]===\"leftover\"?\"would-remove\":row[1],row[2],row[3]])).toEqual(shape(asked));expect(existsSync(join(base,\"BIG/🗑️generated/image.bin\"))).toBe(true);")
# H255: design collision with H253 (live): the remote cache never refuses a put for retention; entries younger than the minimum age are the LAST to leave (ordered by the same shared rule), not guarded. The shared-rule test of the collector states that order
RT=O+"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🏦️host-budget/🛡️retention/🧪️tests/🟦️.ts"
sub(RT,"hostBudgetEvictionSummaryV1,hostBudgetRetentionOrderV1,","hostBudgetEvictionSummaryV1,hostBudgetRetentionCompareV1,hostBudgetRetentionOrderV1,")
sub(RT,'test("the remote cache collector guards and orders exactly as the shared rule does, and its policy declares no second minimum age"','test("the remote cache collector orders exactly as the shared rule does (entries past the minimum age by the rule, younger ones last and never refused), and its policy declares no second minimum age"')
sub(RT,"expect(plan.map(row=>row.key)).toEqual([...shared.eligible]);expect(shared.guarded.length).toBeGreaterThan(0);","const younger=shared.guarded.map(id=>candidates.find(row=>row.id===id)!).sort(hostBudgetRetentionCompareV1).map(row=>row.id);\n expect(plan.map(row=>row.key)).toEqual([...shared.eligible,...younger]);expect(shared.guarded.length).toBeGreaterThan(0);")
bad=[os.path.join(d,f) for x in("h175","cap","own") for d,_,fs in os.walk(H+x) for f in fs if "<<<<<<< stage" in open(os.path.join(d,f),encoding="utf-8",errors="ignore").read()]
print("conflicts left",bad)
A=lambda *a:print(sh(S+"assemble.py",*a).strip())
A(H+"cap",H+"stage-capacity","stage-capacity","Host cache budget: one capacity model (allocator, plan, executor, last-use victims), declared capacity table deleted","-",H+"h175")
A(H+"own",H+"stage-ownership","stage-ownership","Cache ownership: images capped at 32 GiB, declared owner and age policy per cache directory, lane-held eviction, ticket ownership (ticket_close deletes), 24 h retention; after capacity","stage-capacity",B2)
M=H+"merged";shutil.rmtree(M,ignore_errors=True)
for d in("stage-capacity","stage-ownership"): shutil.copytree(H+d+"/tree",M,dirs_exist_ok=True)
