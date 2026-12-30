"""🚫️ Builds `test-copies-never-publish-stage`: a job's copy of the checkout runs the machine's stored tools and publishes none. Takes in `cargo-jobs-publish-nothing-stage`. Page section 14. Usage: python3 -I test-copies-never-publish-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='test-copies-never-publish-stage';S=H+ID+'/';CARGO=H+'cargo-jobs-publish-nothing-stage/tree/'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';E=B+'🏛️sealed/';C=B+'🌐️remote-execution/🚀️offload/🔬️checkout-test/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
sha=lambda b:hashlib.sha256(b).hexdigest()
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):assert not os.path.exists(R+p),p;bases[p]=None;put(p,t)
def edit(p,*pairs,source=R):
    b=open(R+p,'rb').read();bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);t=open(source+p,encoding='utf8').read()
    for a,c in pairs:assert t.count(a)==1,(p[-60:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
dumps=lambda v:json.dumps(v,ensure_ascii=False,indent=1)+'\n'

edit(E+'🔣️.json',('"stored": {"environment": "SEMIO_REPO_STORED_ROOT"},','''"stored": {"environment": "SEMIO_REPO_STORED_ROOT", "exit": 75, "notVerified": "[implementation:not-verified]", "removed": ["SEMIO_REPO_SEAL", "SEMIO_REPO_STORED_ROOT", "SEMIO_SEALED_", "SEMIO_READY_", "SEMIO_REPO_INSTALL_", "SEMIO_REPO_SELF_REINSTALL", "SEMIO_CACHE_BACKGROUND"], "job": {"SEMIO_REPO_SELF_REINSTALL": "off"}, "copies": {"inside": [".land-overlay"], "beside": [".remote-owned"], "besideBase": [".checkout"]}},'''),
('"refused": {\n','''"storedRefused": {
      "en": "[implementation:not-verified] A copy of the checkout runs only the stored tools of this machine and publishes none; they cannot serve this run: {what}. Nothing was verified: run it elsewhere.",
      "de": "[implementation:not-verified] Eine Kopie des Checkouts läuft nur mit den gespeicherten Werkzeugen dieses Rechners und veröffentlicht keine; diesen Lauf können sie nicht bedienen: {what}. Nichts wurde geprüft: anderswo ausführen."
    },
    "refused": {
'''))
schema=open(R+E+'🧬️schema/🔣️.json',encoding='utf8').read()
start=schema.index('        "stored": {\n          "description"');depth=0;i=schema.index('{',start)
while True:
    depth+={'{':1,'}':-1}.get(schema[i],0)
    if depth==0: break
    i+=1
block={"description":"🗃️ EN: A copy of the checkout runs stored tools: a process whose `environment` names its own root, or whose root carries a mark of a copy (`copies`) while its store lies outside it, publishes nothing whatever the mode; it runs the stored snapshot of the checkout that owns the store, else ends with `exit` and `notVerified`. `removed` are the prefixes of the variables a job does not inherit, `job` what every job gets. DE: Eine Kopie des Checkouts läuft mit gespeicherten Werkzeugen: Ein Prozess, dessen `environment` seine eigene Wurzel nennt oder dessen Wurzel das Kennzeichen einer Kopie (`copies`) trägt, während sein Speicher außerhalb liegt, veröffentlicht in keinem Modus etwas; er führt den gespeicherten Schnappschuss des Checkouts aus, dem der Speicher gehört, sonst endet er mit `exit` und `notVerified`. `removed` sind die Präfixe der Variablen, die ein Auftrag nicht erbt, `job` was jeder Auftrag bekommt.","type":"object","additionalProperties":False,"required":["environment","exit","notVerified","removed","job","copies"],"properties":{"environment":{"type":"string","minLength":1},"exit":{"type":"integer","minimum":1,"maximum":255},"notVerified":{"type":"string","minLength":1},"removed":{"type":"array","minItems":1,"items":{"type":"string","minLength":1}},"job":{"type":"object","additionalProperties":{"type":"string"}},"copies":{"type":"object","additionalProperties":False,"required":["inside","beside","besideBase"],"properties":{k:{"type":"array","items":{"type":"string","minLength":1}} for k in ["inside","beside","besideBase"]}}}}
def texts(rest):
    for old,new in(('        "refused",\n','        "storedRefused",\n        "refused",\n'),('        "refused": {\n','        "storedRefused": {\n          "$ref": "#/definitions/Text"\n        },\n        "refused": {\n')):
        assert rest.count(old)==1,(rest.count(old),old);rest=rest.replace(old,new)
    return rest
b=open(R+E+'🧬️schema/🔣️.json','rb').read();bases[E+'🧬️schema/🔣️.json']=sha(b);open(S+'base/'+sha(b),'wb').write(b)
put(E+'🧬️schema/🔣️.json',schema[:start]+'        "stored": '+json.dumps(block,ensure_ascii=False)+texts(schema[i+1:]))

edit(E+'🟦️.ts',
('stored?:Readonly<{environment:string}>','stored?:Readonly<{environment:string;exit:number;notVerified:string;removed:readonly string[];job:Readonly<Record<string,string>>;copies:Readonly<{inside:readonly string[];beside:readonly string[];besideBase:readonly string[]}>}>'),
('import{join,relative,resolve,sep}from"node:path";','import{dirname,isAbsolute,join,relative,resolve,sep}from"node:path";'),
('import{constants,chmodSync,closeSync,','import{constants,chmodSync,closeSync,existsSync,'),
('/** 🛟️ The environment a `current` command continues with','''/** 🪞️ Whether `root` is a copy of a checkout (it carries a mark of `promotion.stored.copies`) whose store lies outside it by its real path, so anything published there would be published into another checkout.
 * @see ./🧪️tests/🚫️copy-publication/🐍️.py */
export function sealedCopyOfForeignStoreV1(root:string,policy:SealedPolicyV1=sealedPolicyV1):boolean{
 const marks=policy.promotion.stored?.copies,here=resolve(root);
 if(marks===undefined||![...marks.inside.map(name=>join(here,name)),...marks.beside.map(suffix=>here+suffix),...marks.besideBase.map(suffix=>dirname(here)+suffix)].some(path=>existsSync(path)))return false;
 let store=join(here,...policy.cacheDirectory.split("/"));
 while(!existsSync(store))store=dirname(store);
 const inside=relative(realpathSync(here),realpathSync(store));
 return inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside);
}
/** 🚫️ Whether a process of `root` may only run stored tools: it was told so by name, or it is a copy of another checkout's store. */
export const sealedRunsStoredV1=(root:string,environment:Readonly<Record<string,string|undefined>>,policy:SealedPolicyV1=sealedPolicyV1):boolean=>sealedStoredJobV1(root,environment,policy)||sealedCopyOfForeignStoreV1(root,policy);
/** 🏠️ The checkout that owns the store `root` reaches: `root` itself unless its store is a link into another checkout, whose snapshots name that checkout as their source. */
export function sealedStoreOwnerV1(root:string,policy:SealedPolicyV1=sealedPolicyV1):string{
 const parts=policy.cacheDirectory.split("/"),held=realpathSync(join(resolve(root),...parts)),suffix=sep+parts.join(sep);
 return held===join(realpathSync(root),...parts)||!held.endsWith(suffix)?resolve(root):held.slice(0,-suffix.length);
}
/** 🧼️ The environment of a job that runs `root`: nothing inherited that could ask for a publication or a reinstall, the default mode, and the stored tools of that very root. */
export function sealedStoredJobEnvironmentV1(environment:Readonly<Record<string,string>>,root:string,policy:SealedPolicyV1=sealedPolicyV1):Record<string,string>{
 const stored=policy.promotion.stored!;
 return {...Object.fromEntries(Object.entries(environment).filter(([name])=>!stored.removed.some(prefix=>name.toUpperCase().startsWith(prefix)))),...stored.job,[policy.modeVariable]:policy.defaultMode,[stored.environment]:root};
}
/** 🛟️ The environment a `current` command continues with'''))

edit(E+'🔀️partition/📌️retention/🟦️.ts',('next=candidate&&matches(candidate)&&!quarantinedV1(db,candidate)','next=candidate&&!sealedCopyOfForeignStoreV1(root,policy)&&matches(candidate)&&!quarantinedV1(db,candidate)'),
('import {sealedStoreDirectoryV1,','import {sealedCopyOfForeignStoreV1,sealedStoreDirectoryV1,'))

P=E+'📤️promotion/🟦️.ts';text=open(R+P,encoding='utf8').read()
head='export async function resolveSealedImplementationV1(workspace:string,entry:SealedEntryV1,dependencies:SealedDepsV1):Promise<SealedResolutionV1>{\n'
commit=text[text.index('export async function commitStagedSealedV1'):];commit=commit[:commit.index('\n')+1]
edit(P,(head,head+' refuseCopyV1(workspace,dependencies);\n'),(commit,commit+' refuseCopyV1(workspace,dependencies);\n'),
('/** 🧪️ Moves the pointer of a staged candidate','''/** 🚫️ The last lock: nothing is published from a copy of a checkout into the store of another one, whoever asks. */
function refuseCopyV1(workspace:string,dependencies:Readonly<{policy?:SealedPolicyV1;environment?:Readonly<Record<string,string|undefined>>}>):void{
 const policy=dependencies.policy??sealedPolicyV1;
 if(sealedCopyOfForeignStoreV1(workspace,policy))throw Object.assign(Error(sealedTextV1(sealedLanguagesV1(dependencies.environment??process.env,policy),"storedRefused",{what:"publication / Veröffentlichung"},policy)),{code:"SEMIO_IMPLEMENTATION_COPY"});
}

/** 🧪️ Moves the pointer of a staged candidate'''),
('import{readLiveFileV1,','import{sealedCopyOfForeignStoreV1,readLiveFileV1,'))

T_=E+'🚦️trampoline/🟦️.ts'
edit(T_,
('sealedStageCommandV1,sealedStoredJobV1,sealedEntryOfV1,','sealedStageCommandV1,sealedRunsStoredV1,sealedStoreOwnerV1,sealedEntryOfV1,'),
('acquirePartitionGroupV1,adoptPartitionPinV1,partitionGroupDigestV1,partitionGroupV1,','acquirePartitionGroupV1,adoptPartitionPinV1,partitionGroupDigestV1,partitionGroupV1,pinPartitionCandidateV1,'),
(' const storedOnly=recoveryStored||mode==="sealed"&&sealedStoredJobV1(root,environment,policy)&&readSealedPointerV1(store)!==undefined&&allKernels.every(path=>readSealedPointerV1(sealedEntryOfV1(root,path,policy))!==undefined);\n',' const storedOnly=recoveryStored;\n'),
('/** 🛰️ Starts the front door and supervises its restarts','''/** 🗃️ The start of a copy of a checkout: the front door runs from the stored snapshots of the checkout that owns the store, working on `root`. No branch here promotes, refreshes, retires, withdraws or records a check; a reader pin, removed at the end, is its only write. What the store cannot serve ends the command as not verified. */
async function startStoredV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv,options:TrampolineOptionsV1):Promise<void>{
 const policy=options.policy??sealedPolicyV1,languages=sealedLanguagesV1(environment,policy),kernelArgs=argv[0]==="repo"?argv.slice(1):argv;
 const refuse=(what:string):void=>{process.stderr.write(sealedTextV1(languages,"storedRefused",{what},policy)+"\\n");process.exitCode=75;};
 const named=(path:string):string=>path.split("/").slice(-2).join("/");
 let owner="",pin:string|undefined;
 try{
  const plan=options.entry?undefined:repositoryCommandPartitionPlanV1(kernelArgs,environment),entry=options.entry??repositoryCommandKernelKeyV1(fileURLToPath(new URL("../🚪️entry/🟦️.ts",import.meta.url)));
  const kernels=options.entry?[]:partitionKernelEntriesV1(plan,everyKernelEntryV1(),false),entryKernel=plan===undefined?undefined:repositoryCommandKernelKeyV1(plan.hostEntry??plan.entry);
  owner=sealedStoreOwnerV1(root,policy);
  const pointers=[entry,...kernels].map(path=>{const held=readSealedPointerV1(sealedEntryOfV1(owner,path,policy));if(!held)throw Error(named(path));return held;});
  let pointer=pointers[0]!,pinned:string|undefined;
  if(kernels.length){
   let admission:ReturnType<typeof acquirePartitionGroupV1>|undefined;
   try{admission=acquirePartitionGroupV1(owner,entry,kernels,undefined,policy,owner,entryKernel);}catch{}
   if(admission?.missing.length){releasePartitionPinV1(owner,admission.token,policy);admission=undefined;}
   const group=admission?.group??partitionGroupV1(pointer,pointers.slice(1));
   pin=admission?.token??pinPartitionCandidateV1(owner,group,policy);
   if(pin===undefined)throw Error(named(entry));
   pinned=partitionGroupDigestV1(group);pointer=group.door;
  }
  const store=sealedEntryOfV1(owner,entry,policy),loader=readSealedLoaderV1(store,pointer);
  if(loader===undefined)throw Error(named(entry));
  const launch=capturedLoaderArgumentsV1(loader,[pointer.digest,doorRoleV1,...argv],store.directory);
  let readsGraph=false;try{readsGraph=repositoryCommandMemoryCappedV1(kernelArgs,environment);}catch{}
  const code=await runSealedDoorV1({launch,snapshotPath:store.snapshot(pointer.digest),root,environment:{...replacementEnvironmentV1(environment),[policy.modeVariable]:policy.defaultMode,...entryKernel===undefined?{}:{[kernelSchema.properties.door.const.kernelVariable]:entryKernel},...plan?.namedFleetRun?{[kernelSchema.properties.nesting.const.namedFleetRun.fallbackEnvironment]:kernelSchema.properties.nesting.const.namedFleetRun.fallbackOff}:{}},readsGraph,...pin&&pinned?{pin,pinned,pinRoot:owner}:{},startReportMilliseconds:policy.startReportMilliseconds});
  if(code===undefined)refuse(named(entry));else process.exitCode=code;
 }catch(error){refuse(sealedErrorTextV1(error,languages).replace(/\\s+/gu," ").slice(0,200));}
 finally{if(pin)releasePartitionPinV1(owner,pin,policy);}
}

/** 🛰️ Starts the front door and supervises its restarts'''),
(' const once=async(next:readonly string[],env:NodeJS.ProcessEnv)=>{\n',' const once=async(next:readonly string[],env:NodeJS.ProcessEnv)=>{\n  if(sealedRunsStoredV1(root,env,policy)){await startStoredV1(root,next,env,options);return;}\n'))

W=C+'👷️worker/🟦️.ts'
edit(W,
('env:cargo?environment:{...environment,[sealed.promotion.stored.environment]:built.directory},','env:sealedStoredJobEnvironmentV1(environment,built.directory),'),
('env:{...Object.fromEntries(Object.entries(input.environment).filter((row):row is [string,string]=>row[1]!==undefined)),[policy.environment.mode]','env:sealedStoredJobEnvironmentV1({...Object.fromEntries(Object.entries(input.environment).filter((row):row is [string,string]=>row[1]!==undefined)),[policy.environment.mode]'),
('[verdictVariable]:verdict,[sealed.promotion.stored.environment]:input.root,','[verdictVariable]:verdict,'),
('stretchEnvironmentV1(request.stretchBasisPoints),...request.environment},\n   dispose,','stretchEnvironmentV1(request.stretchBasisPoints),...request.environment},input.root),\n   dispose,'),
('    try{text=readFileSync(verdict,"utf8");}catch{text=undefined;}finally{dispose();}\n','    try{text=readFileSync(verdict,"utf8");}catch{text=undefined;}finally{dispose();}\n    requireStoredToolsServedV1(streams.exitCode,new TextDecoder().decode(streams.stderr));\n'),
('     const text=built.text?.();\n     release();\n     const decoder=new TextDecoder(),tail=decoder.decode(streams.stdout)+decoder.decode(streams.stderr);\n',
 '     const text=built.text?.();\n     release();\n     const decoder=new TextDecoder(),tail=decoder.decode(streams.stdout)+decoder.decode(streams.stderr);\n     requireStoredToolsServedV1(streams.exitCode,tail);\n'),
('/** 🔏️ The implementation port of a real worker','''/** 🚫️ A job whose stored tools could not serve it verified nothing: the run fails as a fault of this worker, never as a verdict on the code. */
export function requireStoredToolsServedV1(exitCode:number,output:string):void{
 const {exit,notVerified}=sealed.promotion.stored;
 if(exitCode===exit&&output.includes(notVerified))throw Error(output.split("\\n").find(line=>line.includes(notVerified))!);
}

/** 🔏️ The implementation port of a real worker'''),
('import {proveSealedLiveExactV1}','import {sealedStoredJobEnvironmentV1} from "../../../../🏛️sealed/🟦️.ts";\nimport {proveSealedLiveExactV1}'))

J=C+'🧪️tests/🗃️stored-job/'
cargo=lambda p:open(CARGO+p,encoding='utf8').read()
jobs=cargo(J+'🔣️.json');assert jobs.count('"reinstall": null')==1
edit(J+'🔣️.json',('"reinstall": null','"reinstall": "off"'),source=CARGO)
edit(J+'🐍️.py',('["folder" if row["job"] in GATES else "checkout","off" if row["job"] in GATES else None]','["folder" if row["job"] in GATES else "checkout","off"]'),
('and a gate, which runs code that is not landed, also starts no reinstall','and none starts a reinstall'),source=CARGO)
edit(C+'🧪️tests/🟦️.ts',('and a gate starts no reinstall"','and none starts a reinstall"'),source=CARGO)

O=E+'🧪️tests/🗃️stored-job/'
edit(O+'🔣️.json',('''"name": "a machine that never published",
   "mode": "sealed",
   "names": "root",
   "published": false,
   "promotions": 1''','''"name": "a machine that never published: the job is not verified and publishes nothing",
   "mode": "sealed",
   "names": "root",
   "published": false,
   "promotions": 0'''))
edit(O+'🐍️.py',('a start publishes unless it is sealed, was told that this very root takes the stored tools, and has them','a start publishes unless it was told that this very root takes the stored tools'),
('[0 if row["mode"]=="sealed" and row["names"]=="root" and row["published"] else 1 for row in F["starts"]]','[0 if row["names"]=="root" else 1 for row in F["starts"]]'))

K=E+'🧪️tests/🚫️copy-publication/'
case={"environment":{"inherited":{"SEMIO_REPO_SEAL":"promote","SEMIO_SEALED_BACKGROUND_PROMOTION":"1","SEMIO_SEALED_PARTITION_PIN":"x","SEMIO_READY_STAGE":"1","SEMIO_REPO_INSTALL_SOURCE":"heal","SEMIO_REPO_SELF_REINSTALL":"on","SEMIO_CACHE_BACKGROUND":"1","SEMIO_REPO_STORED_ROOT":"/elsewhere","SEMIO_REPO_BINARY":"/bin/repo","PATH":"/bin"},
  "job":{"PATH":"/bin","SEMIO_REPO_BINARY":"/bin/repo","SEMIO_REPO_SEAL":"sealed","SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_REPO_STORED_ROOT":"/copy"}},
 "starts":[
  {"name":"a job that inherited promote","mode":"promote","named":True,"store":"held","served":True},
  {"name":"a copy nobody named: its mark and the linked store are enough","mode":"promote","named":False,"store":"held","served":True},
  {"name":"a sealed job","mode":"sealed","named":True,"store":"held","served":True},
  {"name":"a mode no version knows","mode":"live","named":True,"store":"held","served":True},
  {"name":"a background refresh","mode":"promote","named":True,"store":"held","served":True,"background":True},
  {"name":"a nested command that inherited a pin","mode":"promote","named":True,"store":"held","served":True,"pinned":True},
  {"name":"an entry that was never published","mode":"promote","named":True,"store":"empty","served":False},
  {"name":"an unreadable pointer","mode":"sealed","named":True,"store":"torn","served":False}],
 "copies":[
  {"name":"a marked folder with a linked store","mark":"inside","store":"linked","copy":True},
  {"name":"a worker overlay","mark":"beside","store":"linked","copy":True},
  {"name":"an overlay below a recorded base","mark":"besideBase","store":"linked","copy":True},
  {"name":"a copy with a store of its own","mark":"inside","store":"own","copy":False},
  {"name":"a checkout whose cache is a link, without a mark","mark":None,"store":"linked","copy":False}]}
new(K+'🔣️.json',dumps(case))
new(K+'🐍️.py','''"""🚫️ Independent Python oracle of `🔣️.json`: the environment a job inherits and which folders are copies of another checkout's store. Usage: python3 -I 🐍️.py"""
import json,os,sys,tempfile
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
REMOVED=("SEMIO_REPO_SEAL","SEMIO_REPO_STORED_ROOT","SEMIO_SEALED_","SEMIO_READY_","SEMIO_REPO_INSTALL_","SEMIO_REPO_SELF_REINSTALL","SEMIO_CACHE_BACKGROUND")
job={name:value for name,value in F["environment"]["inherited"].items() if not name.startswith(REMOVED)}
job.update({"SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_REPO_SEAL":"sealed","SEMIO_REPO_STORED_ROOT":"/copy"})
MARKS={"inside":lambda root:os.path.join(root,".land-overlay"),"beside":lambda root:root+".remote-owned","besideBase":lambda root:os.path.dirname(root)+".checkout"}
def link(target,path):
    if sys.platform=="win32":
        import _winapi;_winapi.CreateJunction(target,path)
    else: os.symlink(target,path)
copies=[]
for row in F["copies"]:
    with tempfile.TemporaryDirectory() as temporary:
        live=os.path.join(temporary,"live","cache");root=os.path.join(temporary,"base","copy");os.makedirs(live);os.makedirs(root)
        link(live,os.path.join(root,"cache")) if row["store"]=="linked" else os.makedirs(os.path.join(root,"cache"))
        if row["mark"]: open(MARKS[row["mark"]](root),"w").write("1")
        marked=any(os.path.exists(mark(root)) for mark in MARKS.values())
        copies.append(marked and not os.path.realpath(os.path.join(root,"cache")).startswith(os.path.realpath(root)+os.sep))
print(json.dumps({"job":job,"copies":copies}))
''')
new(K+'🟦️.ts','''/** 🚫️ Contract: a copy of a checkout whose store is a link to the real one leaves that store as it was, whatever its environment asks, and runs the stored tools.
 * @see ../../🚦️trampoline/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{startImplementationV1}from"../../🚦️trampoline/🟦️.ts";
import{sealedEntryOfV1,type SealedPolicyV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import{landOverlayMarkerV1}from"../../../🚉️land/🪟️overlay/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";
import fixture from"./🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy:SealedPolicyV1={...testPolicyV1,promotion:{...testPolicyV1.promotion,spreadMilliseconds:0}};
const cache=policy.cacheDirectory.split("/");
const snapshot=(directory:string,found:Record<string,string>={},at=""):Record<string,string>=>{
 for(const entry of readdirSync(join(directory,at),{withFileTypes:true})){
  const path=at?`${at}/${entry.name}`:entry.name;
  if(/^(?:partition\\.sqlite|leases$)/u.test(entry.name))continue;
  if(entry.isDirectory())snapshot(directory,found,path);else found[path]=createHash("sha256").update(readFileSync(join(directory,path))).digest("hex");
 }
 return found;
};
const workspace=():string=>{const root=realpathSync(makeFixtureWorkspaceV1("A"));roots.push(root);return root;};
const scene=async(store:string)=>{
 const real=workspace(),copy=workspace(),entry=sealedEntryOfV1(real,fixtureEntryV1,policy),options={policy,capture:fixtureCaptureV1(real),loader:fixtureLoaderV1,environment:{SEMIO_LANGUAGE:"en"}};
 mkdirSync(join(real,...cache),{recursive:true});
 if(store!=="empty")await resolveSealedImplementationV1(real,entry,options);
 if(store==="torn")writeFileSync(entry.pointer,"{");
 rmSync(join(copy,...cache),{recursive:true,force:true});mkdirSync(dirname(join(copy,...cache)),{recursive:true});
 symlinkSync(join(real,...cache),join(copy,...cache),"junction");
 writeFileSync(join(copy,landOverlayMarkerV1),"1\\n");
 setFixtureTreeV1(copy,"B");
 return{real,copy};
};
const start=async(root:string,environment:Record<string,string>):Promise<{code:number;published:number}>=>{
 const exit=process.exitCode,entry=sealedEntryOfV1(root,fixtureEntryV1,policy);let published=0;
 try{
  process.exitCode=0;
  await startImplementationV1(root,["repo","run","os-hub-ts:two-client-e2e"],environment,{entry:fixtureEntryV1,policy,backgroundAdmission:(env,_stage,body)=>body(env),promotionCapacity:async(admitted,_write,signal,work)=>work(admitted,signal??new AbortController().signal),
   promote:async(_root,_entry,env,_write,stage,_generation,demand)=>{published++;return resolveSealedImplementationV1(root,entry,{policy,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,environment:env,signal:demand?.signal,stage}) as never;}});
  return{code:Number(process.exitCode??0),published};
 }finally{process.exitCode=exit??0;}
};

test("a copy whose store is the real one leaves it byte for byte, and runs the stored tools when they are there",async()=>{
 for(const row of fixture.starts){
  const{real,copy}=await scene(row.store),before=snapshot(join(real,...cache));
  const ran=await start(copy,{SEMIO_LANGUAGE:"en",SEMIO_REPO_SEAL:row.mode,...row.named?{SEMIO_REPO_STORED_ROOT:copy}:{},..."background" in row?{SEMIO_SEALED_BACKGROUND_PROMOTION:"1"}:{},..."pinned" in row?{SEMIO_SEALED_PARTITION_PIN:"gone",SEMIO_SEALED_PARTITION_ROOT:real}:{}});
  expect(snapshot(join(real,...cache)),row.name).toEqual(before);
  expect(ran.published,row.name).toBe(0);
  expect(ran.code===75,row.name).toBe(!row.served);
 }
},120_000);

test("the last lock refuses a publication from a copy without any variable",async()=>{
 const{real,copy}=await scene("held"),before=snapshot(join(real,...cache));
 await expect(resolveSealedImplementationV1(copy,sealedEntryOfV1(copy,fixtureEntryV1,policy),{policy,capture:fixtureCaptureV1(copy),loader:fixtureLoaderV1,environment:{SEMIO_LANGUAGE:"en"}})).rejects.toMatchObject({code:"SEMIO_IMPLEMENTATION_COPY"});
 expect(snapshot(join(real,...cache))).toEqual(before);
});

''')
new(K+'🧼️job/🟦️.ts','''/** 🧼️ The environment of a job and which folders are copies of another checkout's store, against the Python oracle.
 * @see ../../../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{sealedCopyOfForeignStoreV1,sealedPolicyV1,sealedStoredJobEnvironmentV1}from"../../../🟦️.ts";
import{landOverlayMarkerV1}from"../../../../🚉️land/🪟️overlay/🟦️.ts";
import{LAND_CHECKOUT_PROTOCOL_V1}from"../../../../🚉️land/🏷️checkout/🟦️.ts";
import custody from"../../../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🔣️.json"with{type:"json"};
import fixture from"../🔣️.json";

const roots:string[]=[],cache=sealedPolicyV1.cacheDirectory.split("/");
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("job environments and copies are those of the Python oracle, and the policy names the marks of the builders",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"../🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(sealedPolicyV1.promotion.stored!.copies).toEqual({inside:[landOverlayMarkerV1],beside:[custody.marker],besideBase:[LAND_CHECKOUT_PROTOCOL_V1.recordSuffix]});
 const job=sealedStoredJobEnvironmentV1(fixture.environment.inherited,"/copy");
 const copies=fixture.copies.map(row=>{
  const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-copy-")));roots.push(directory);
  const live=join(directory,"live/cache"),root=join(directory,"base/copy"),own=join(root,...cache);
  mkdirSync(live,{recursive:true});mkdirSync(dirname(own),{recursive:true});
  if(row.store==="linked")symlinkSync(live,own,"junction");else mkdirSync(own);
  if(row.mark!==null)writeFileSync(row.mark==="inside"?join(root,landOverlayMarkerV1):row.mark==="beside"?root+custody.marker:dirname(root)+LAND_CHECKOUT_PROTOCOL_V1.recordSuffix,"1");
  return sealedCopyOfForeignStoreV1(root);
 });
 expect(job).toEqual(fixture.environment.job);
 expect(copies).toEqual(fixture.copies.map(row=>row.copy));
 expect(JSON.parse(run.stdout)).toEqual({job,copies});
});
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"A copy of the checkout runs the stored tools and publishes none","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
