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
os.makedirs(H+"empty",exist_ok=True)
shutil.rmtree(H+"h175",ignore_errors=True);os.makedirs(H+"h175")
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
    os.makedirs(os.path.dirname(dest+rel),exist_ok=True);shutil.copy(LIVE+rel,dest+rel);return dest+rel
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
# ownership: the sweep's age reason names no value, only the pressure reason names the free space (the strict catalog refuses the extra value)
sub(O+"🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts","handleTextV1(TICKET_GENERATED_TEXTS_V1,reason===\"pressure\"?\"sweep.pressure\":\"sweep.age\",lang,{free})","reason===\"pressure\"?handleTextV1(TICKET_GENERATED_TEXTS_V1,\"sweep.pressure\",lang,{free}):handleTextV1(TICKET_GENERATED_TEXTS_V1,\"sweep.age\",lang)")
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
bad=[os.path.join(d,f) for x in("h175","cap","own") for d,_,fs in os.walk(H+x) for f in fs if "<<<<<<< stage" in open(os.path.join(d,f),encoding="utf-8",errors="ignore").read()]
print("conflicts left",bad)
A=lambda *a:print(sh(S+"assemble.py",*a).strip())
A(H+"cap",H+"stage-capacity","stage-capacity","Host cache budget: one capacity model (allocator, plan, executor, last-use victims), declared capacity table deleted","-",H+"h175")
A(H+"own",H+"stage-ownership","stage-ownership","Cache ownership: images capped at 32 GiB, declared owner and age policy per cache directory, lane-held eviction, ticket ownership (ticket_close deletes), 24 h retention; after capacity","stage-capacity",B2)
M=H+"merged";shutil.rmtree(M,ignore_errors=True)
for d in("stage-capacity","stage-ownership"): shutil.copytree(H+d+"/tree",M,dirs_exist_ok=True)
