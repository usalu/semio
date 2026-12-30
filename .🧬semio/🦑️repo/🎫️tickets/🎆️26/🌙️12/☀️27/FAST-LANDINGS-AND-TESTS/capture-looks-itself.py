"""🏗️ Builds `capture-looks-itself-stage` on top of `capture-survives-a-kill-stage` and `queue-waits-for-a-living-capture-stage`: a last full listing with a clock of its own, and a comparison of what a command needs at the moment of use. Usage: python3 -I capture-looks-itself.py"""
import os as _os;_os.environ['SEMIO_REPO_SELF_REINSTALL']='off'  # a direct call of repo may start its own reinstall on the hub (29 December)
import hashlib,json,os,shutil,sys
LIVE='/Users/ueli/Documents/semio/'
HOME=os.path.expanduser('~/.local/share/semio/')
BEFORE=[HOME+name+'-stage/tree/' for name in ('queue-waits-for-a-living-capture','capture-survives-a-kill')]
def earlier(path):
    return next((folder+S+path for folder in BEFORE if os.path.exists(folder+S+path)),None)
STAGE=HOME+'capture-looks-itself-stage'
S='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/'
texts,bases,sources={},{},{}

def load(path):
    if path not in texts:
        source=earlier(path) or LIVE+S+path
        data=open(source,'rb').read();bases[S+path]=hashlib.sha256(data).hexdigest();sources[S+path]=source;texts[path]=data.decode()
    return texts[path]
def sub(path,old,new,count=1):
    text=load(path);found=text.count(old)
    if found!=count:sys.exit('%s: %r found %d times, wanted %d'%(path,old[:90],found,count))
    texts[path]=text.replace(old,new)
def add(path,text):
    if os.path.exists(LIVE+S+path) or earlier(path):sys.exit(path+' exists')
    bases[S+path]=None;texts[path]=text

A='⏩️advance/🟦️.ts'
sub(A,'cursor:JournalCursorV1;verifiedAtMs:number;advancedAtMs?:number;','cursor:JournalCursorV1;listedAtMs?:number;advancedAtMs?:number;')
sub(A,'moment of the last full verification)','moment the last full listing of the checkout began)')
sub(A,'pending:number;witnessed:boolean;witness:"feed"|"scan";missed:number}>;','pending:number;witnessed:boolean;witness:"feed"|"scan";missed:number;listedAtMs?:number}>;')
sub(A,'now()-state.verifiedAtMs>limits.incremental.fullVerifySeconds*1000)return undefined;','snapshotListingDueV1(state.listedAtMs,now(),limits.incremental.fullVerifySeconds))return undefined;')
sub(A,'witness:state.feed===undefined?"scan":"feed",missed:0};','witness:state.feed===undefined?"scan":"feed",missed:0,listedAtMs:state.listedAtMs!};')
sub(A,'ports.fresh===true||!existsSync(paths.directory)||!viaFeed&&began-state.verifiedAtMs>declared.incremental.fullVerifySeconds*1000||','ports.fresh===true||!existsSync(paths.directory)||snapshotListingDueV1(state.listedAtMs,began,declared.incremental.fullVerifySeconds)||')
sub(A,'{...ports,base:request.base,heavyMembers:heavy,link:async()=>{},changed:','{...ports,base:request.base,heavyMembers:heavy,...state?.listedAtMs===undefined?{}:{changedSince:state.listedAtMs},link:async()=>{},changed:')
sub(A,'cursor:state?.cursor??start?.cursor??{},verifiedAtMs:now(),','cursor:state?.cursor??start?.cursor??{},listedAtMs:began,')
sub(A,'pending:unresolved.length,witnessed:true,witness:"scan",missed:0};','pending:unresolved.length,witnessed:true,witness:"scan",missed:0,listedAtMs:began};')
sub(A,'extra=new Set((ports.extraPaths??[]).filter(path=>snapshotInClosureV1(path,heavy,limits))),','forced=new Set(ports.stale??[]),extra=new Set([...ports.extraPaths??[],...forced].filter(path=>snapshotInClosureV1(path,heavy,limits))),')
sub(A,'else if(!known||known[0]!==snapshotFingerprintV1(live)||!snapshotEntryMaterializedV1(paths.directory,path,known)){','else if(forced.has(path)||!known||known[0]!==snapshotFingerprintV1(live)||!snapshotEntryMaterializedV1(paths.directory,path,known)){')
sub(A,'cursor,verifiedAtMs:viaFeed?began:state.verifiedAtMs,','cursor,listedAtMs:state.listedAtMs!,')
sub(A,'{...state,cursor,...viaFeed?{verifiedAtMs:began}:{},','{...state,cursor,')
sub(A,'witnessed:true,witness:viaFeed?"feed":"scan",missed};','witnessed:true,witness:viaFeed?"feed":"scan",missed,listedAtMs:state.listedAtMs!};')
sub(A,'named:(ports.extraDirectories?.length??0)>0}','named:(ports.extraDirectories?.length??0)+(ports.stale?.length??0)>0}')
sub(A,'consistent:advance.consistent,...advance.moved===undefined?{}:{moved:advance.moved},seconds:','consistent:advance.consistent,...advance.moved===undefined?{}:{moved:advance.moved},...advance.listedAtMs===undefined?{}:{listingAgeSeconds:Math.max(0,Math.round((now()-advance.listedAtMs)/1000))},seconds:')
first=texts[A].index('\nimport ')+1
texts[A]=texts[A][:first]+'import {snapshotListingDueV1} from "../🔎️look/⏱️due/🟦️.ts";\n'+texts[A][first:]

C='🟦️.ts'
sub(C,'import {snapshotResumeDropV1,','import {snapshotTouchedV1} from "./🔎️look/⏱️due/🟦️.ts";\nimport {snapshotResumeDropV1,')
sub(C,' beforeRound?:(round:number)=>void;afterCopy?:(path:string)=>void;',' beforeRound?:(round:number)=>void;afterCopy?:(path:string)=>void;changedSince?:number;stale?:readonly string[];')
sub(C,'''    for(const path of incomplete)if(!planned.has(path))todo.push(path);
   }
  }
''','''    for(const path of incomplete)if(!planned.has(path))todo.push(path);
   }
   if(ports.changedSince!==undefined||ports.stale?.length)for(const path of await snapshotTouchedV1(root,entriesOf(),new Set([...todo,...gone]),ports.changedSince,ports.stale,ports.signal))todo.push(path);
  }
''')
sub(C,'const acquire=async(signal?:AbortSignal)=>','const acquire=async(signal?:AbortSignal,stale?:readonly string[])=>')
sub(C,'extraPaths:request.extraPaths??[],extraDirectories:request.extraDirectories,fresh,','extraPaths:request.extraPaths??[],extraDirectories:request.extraDirectories,fresh,...stale===undefined?{}:{stale},')
sub(C,'''   writeModuleMemoV1(memoFile,memo,before);
  }
''','''   writeModuleMemoV1(memoFile,memo,before);
  }
  if(got!==undefined&&retained===undefined&&request.mode==="root"&&request.extraPaths?.length){
   const{snapshotLookV1}=await import("./🔎️look/🟦️.ts"),{snapshotInClosureV1}=await import("./⏩️advance/🟦️.ts");
   const closure=snapshotEffectiveLimitsV1(request.root,limits),look=(lane:string)=>profilePhaseV1("snapshot.look",()=>snapshotLookV1(request.root,lane,request.extraPaths!,path=>snapshotInClosureV1(path,heavyMembers,closure)));
   const differing=look(got.snapshotRoot),again=differing.length?await acquire(ports.signal,differing):undefined;
   if(again!==undefined){const left=look(again.snapshotRoot);got={...again,corrected:differing,...left.length?{consistent:false,moved:left.slice(0,limits.capture.movedExamples)}:{}};}
  }
''')
sub(C,'const graphDigest=snapshotGraphDigestV1(graphRowsOfEntriesV1(entriesOf())),receipt:SnapshotReceiptV1={version:1,digest,files,copied,removed,rounds,consistent,','const graphDigest=snapshotGraphDigestV1(graphRowsOfEntriesV1(entriesOf())),receipt:SnapshotReceiptV1={version:1,digest,files,copied,removed,rounds,consistent,listingAgeSeconds:0,')
sub(C,'consistent:boolean;graphDigest?:string;graphConsistent?:boolean;moved?:readonly string[];seconds:number;','consistent:boolean;graphDigest?:string;graphConsistent?:boolean;moved?:readonly string[];listingAgeSeconds?:number;corrected?:readonly string[];seconds:number;')
sub(C,''' return languages.map(language=>receipt.consistent?snapshotTextV1(language,receipt.mode==="digest"?"capture.done.digest":"capture.done",{digest,files:receipt.files,copied:receipt.copied,removed:receipt.removed,rounds:receipt.rounds,seconds:receipt.seconds}):snapshotTextV1(language,"capture.inconsistent",{digest,moved:receipt.moved?.length??0,first:receipt.moved?.[0]??"-"}));
''',''' const main=languages.map(language=>receipt.consistent?snapshotTextV1(language,receipt.mode==="digest"?"capture.done.digest":"capture.done",{digest,files:receipt.files,copied:receipt.copied,removed:receipt.removed,rounds:receipt.rounds,seconds:receipt.seconds}):snapshotTextV1(language,"capture.inconsistent",{digest,moved:receipt.moved?.length??0,first:receipt.moved?.[0]??"-"}));
 const listed=receipt.listingAgeSeconds===undefined?[]:languages.map(language=>snapshotTextV1(language,"capture.listing",{seconds:receipt.listingAgeSeconds!}));
 const corrected=receipt.corrected?.length?languages.map(language=>snapshotTextV1(language,"capture.corrected",{count:receipt.corrected!.length,first:receipt.corrected![0]!})):[];
 return [...main,...listed,...corrected];
''')

moved='''        "moved": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "seconds": {
'''
sub('🧬️schema/🔣️.json',moved,moved.replace('        "seconds": {\n','''        "listingAgeSeconds": {
          "type": "integer",
          "minimum": 0
        },
        "corrected": {
          "type": "array",
          "items": {
            "type": "string"
          }
        },
        "seconds": {
'''))
T='📖️texts/🔣️.json'
sub(T,'    "capture.failed": {\n','''    "capture.listing": {
      "en": "Last full listing of the checkout: {seconds} s ago.",
      "de": "Letzte vollständige Auflistung des Checkouts: vor {seconds} s."
    },
    "capture.corrected": {
      "en": "{count} needed files differed from the snapshot and were copied anew (first: {first}).",
      "de": "{count} benötigte Dateien wichen von der Momentaufnahme ab und wurden neu kopiert (erste: {first})."
    },
    "capture.failed": {
''')

add('🔎️look/⏱️due/🟦️.ts','''import {lstatSync} from "node:fs";
import {join} from "node:path";

/** ⏱️ How far before a listing began a change time still counts as after it, for file systems with coarse times. */
export const SNAPSHOT_CTIME_MARGIN_MS_V1=2000;

/** 📅️ Whether the whole checkout must be listed and compared again: there was no full listing yet, or the last one began longer ago than the declared seconds. Only a full listing renews this clock, never an advance that trusts a change feed.
 * @see ../🧪️tests/🔣️.json the language-agnostic vectors */
export const snapshotListingDueV1=(listedAtMs:number|undefined,nowMs:number,seconds:number):boolean=>listedAtMs===undefined||nowMs-listedAtMs>seconds*1000;

/** 🕰️ Whether a file whose size, time of last write and inode may be unchanged has to be copied again: its change time, which no tool can set back, is at or after the last full listing. */
export const snapshotChangedSinceV1=(ctimeMs:number,sinceMs:number):boolean=>ctimeMs>=sinceMs-SNAPSHOT_CTIME_MARGIN_MS_V1;

/** 🔎️ The entries a full listing copies although their identity did not move: the named stale paths and every file changed since the last full listing. */
export async function snapshotTouchedV1(root:string,entries:Readonly<Record<string,unknown>>,planned:ReadonlySet<string>,sinceMs:number|undefined,stale:readonly string[]=[],signal?:AbortSignal):Promise<string[]>{
 const forced=new Set(stale),found:string[]=[];
 let seen=0;
 for(const path of sinceMs===undefined?forced:new Set([...forced,...Object.keys(entries)])){
  if(++seen%4096===0){signal?.throwIfAborted();await new Promise<void>(done=>setImmediate(done));}
  if(planned.has(path))continue;
  const row=lstatSync(join(root,path),{throwIfNoEntry:false});
  if(row!==undefined&&!row.isDirectory()&&(forced.has(path)||snapshotChangedSinceV1(row.ctimeMs,sinceMs!)))found.push(path);
 }
 return found;
}
''')

add('🔎️look/🟦️.ts','''import {lstatSync,readdirSync,readFileSync} from "node:fs";
import {join,relative,resolve,sep} from "node:path";
import {landClosureV1} from "../../🚉️land/🔁️recheck/🟦️.ts";
import {memberDirectoryOfTestV1,verdictReuseSetupV1,VERDICT_REUSE_POLICY_V1} from "../../🔁️verdict-reuse/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};

const slash=(path:string):string=>path.split(sep).join("/");

function walk(root:string,folder:string,found:Set<string>):void{
 let rows;try{rows=readdirSync(join(root,folder),{withFileTypes:true});}catch{return;}
 for(const row of rows){
  if(policy.excludedSegments.includes(row.name))continue;
  if(row.isDirectory())walk(root,folder+"/"+row.name,found);else found.add(folder+"/"+row.name);
 }
}

/** 🧺️ What the files a command names need, as checkout paths: themselves, their import closure read from the live tree, for a test every file of the member it tests (live or in the lane, so a removed fixture shows) and the setup files no import names. The one place that says what must be right at the moment of use. */
export function snapshotNeededV1(root:string,lane:string,named:readonly string[]):readonly string[]{
 const files=named.map(path=>resolve(root,path)),found=new Set<string>(files.map(path=>slash(relative(root,path))));
 for(const path of landClosureV1(root,[...found],root))found.add(path);
 for(const file of files){
  if(!slash(file).includes("/"+VERDICT_REUSE_POLICY_V1.testsFolder+"/"))continue;
  const member=slash(relative(root,memberDirectoryOfTestV1(file)));
  if(member===""||member.startsWith(".."))continue;
  walk(root,member,found);walk(lane,member,found);
 }
 for(const path of verdictReuseSetupV1(files,resolve(root)).files)found.add(slash(relative(root,path)));
 return [...found].sort();
}

function same(live:string,held:string):boolean{
 const left=lstatSync(live,{throwIfNoEntry:false}),right=lstatSync(held,{throwIfNoEntry:false});
 if(left===undefined||right===undefined)return left===right;
 if(!left.isFile()||!right.isFile())return true;
 return left.size===right.size&&readFileSync(live).equals(readFileSync(held));
}

/** 👀️ The needed files whose bytes in the lane are not those of the live tree, whatever any change feed said; `belongs` leaves out what the snapshot never copies. */
export const snapshotLookV1=(root:string,lane:string,named:readonly string[],belongs:(path:string)=>boolean):readonly string[]=>snapshotNeededV1(root,lane,named).filter(path=>belongs(path)&&!same(join(root,path),join(lane,path)));
''')

vectors={"marginMs":2000,"intervalSeconds":1800,
 "due":[{"listedAtMs":None,"nowMs":10,"due":True},{"listedAtMs":1000,"nowMs":1000,"due":False},{"listedAtMs":1000,"nowMs":1801000,"due":False},{"listedAtMs":1000,"nowMs":1801001,"due":True},{"listedAtMs":9000000,"nowMs":1000,"due":False}],
 "changed":[{"ctimeMs":5000,"sinceMs":5000,"changed":True},{"ctimeMs":3000,"sinceMs":5000,"changed":True},{"ctimeMs":2999,"sinceMs":5000,"changed":False},{"ctimeMs":9000,"sinceMs":5000,"changed":True}]}
add('🔎️look/🧪️tests/🔣️.json',json.dumps(vectors,indent=1)+'\n')
add('🔎️look/🧪️tests/🐍️.py','''"""🔮️ Decides the listing and change-time vectors on its own, as the oracle of the TypeScript rules."""
import json,sys

v=json.load(open(sys.argv[1],encoding='utf8'))
due=[row['listedAtMs'] is None or row['nowMs']-row['listedAtMs']>v['intervalSeconds']*1000 for row in v['due']]
changed=[row['ctimeMs']-row['sinceMs']>=-v['marginMs'] for row in v['changed']]
print(json.dumps({'due':due,'changed':changed}))
''')
add('🔎️look/🧪️tests/🟦️.ts','''import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import policy from "../../🔣️.json" with {type:"json"};
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {snapshotAcquireV1,snapshotBasePathsV1} from "../../⏩️advance/🟦️.ts";
import {snapshotFingerprintV1,snapshotRunV1,snapshotStatV1} from "../../🟦️.ts";
import {snapshotTestRepoV1} from "../../🧪️tests/🚪️gate/🟦️.ts";

const interval=policy.incremental.fullVerifySeconds*1000;
const scratch=(run:(directory:string,store:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-look-")),store=join(directory,"store");try{mkdirSync(store,{recursive:true});await storeGateV1.settle(store);await run(directory,store);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(root:string,file:string,text:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);};
const unit="🧰️framework/m/🧪️tests/t.test.ts",imported="🧰️framework/x/x.ts",fixture="🧰️framework/m/🧫️fixtures/f.json",outside="🧰️framework/z/w.ts";
const entry=`import {readFileSync,writeFileSync} from "node:fs";
writeFileSync(process.env.PROBE,JSON.stringify(Object.fromEntries(${JSON.stringify([imported,fixture,outside])}.map(path=>[path,readFileSync(path,"utf8")]))));
`;
const live=(directory:string)=>{
 const root=join(directory,"live");
 write(root,unit,'import "../../x/x.ts";\\n');write(root,imported,"one");write(root,fixture,"one");write(root,outside,"one");
 write(root,"✏️s/Cargo.toml","[workspace]\\n");write(root,"package.json","{}");write(root,"repo.mjs",entry);
 return root;
};
const silent=()=>{let token=0;return async()=>({token:"t"+ ++token,paths:[] as string[]});};
const common=(directory:string,store:string)=>({base:join(directory,"base"),store,heavyMembers:[] as string[],link:async()=>{},sleep:async()=>{},feed:silent()});
const listed=(base:string)=>(JSON.parse(readFileSync(snapshotBasePathsV1(base).state,"utf8")) as {listedAtMs?:number}).listedAtMs;

test("a feed that answers 'nothing changed' cannot hide what the command needs, and hides the rest only until the full listing is due",scratch(async(directory,store)=>{
 const root=live(directory),probe=join(directory,"probe.json"),start=Date.now(),lines:string[]=[],shared=common(directory,store);
 const run=async(at:number)=>{
  const environment={...process.env,PROBE:probe} as NodeJS.ProcessEnv;delete environment.SEMIO_SOURCE_SNAPSHOT;
  const outcome=await snapshotRunV1({root,cwd:root,operation:["test-file",unit],mode:"root",entry:join(root,"repo.mjs"),arguments:["test-file",unit],environment,lane:"look",extraPaths:[unit]},{...shared,repoCommand:snapshotTestRepoV1,now:()=>at,notice:(line:string)=>lines.push(line)} as never);
  if(outcome.kind!=="spawned")throw Error(lines.join("\\n"));
  return {seen:JSON.parse(readFileSync(probe,"utf8")) as Record<string,string>,receipt:outcome.receipt};
 };
 await run(start);
 write(root,imported,"two");write(root,fixture,"two");write(root,outside,"two");
 const soon=await run(start+60000);
 expect([soon.seen[imported],soon.seen[fixture]]).toEqual(["two","two"]);
 expect([...soon.receipt.corrected??[]].sort()).toEqual([fixture,imported].sort());
 expect(soon.receipt.listingAgeSeconds).toBeGreaterThanOrEqual(60);
 expect(lines.some(line=>line.includes("Last full listing"))&&lines.some(line=>line.includes("Letzte vollständige Auflistung"))).toBe(true);
 const due=await run(start+interval+60000);
 expect(due.seen[outside]).toBe("two");
 expect(due.receipt.listingAgeSeconds).toBe(0);
}),120000);

test("an advance that trusts the feed does not renew the clock of the full listing",scratch(async(directory,store)=>{
 const root=live(directory),start=Date.now(),shared=common(directory,store);
 const at=(now:number)=>snapshotAcquireV1({root,lane:"lane",mode:"root",base:shared.base,build:true},{...shared,now:()=>now} as never);
 await at(start);
 expect((await at(start+interval-1000))!.via).toBe("journal");
 expect(listed(shared.base)).toBe(start);
 expect((await at(start+interval+1000))!.via).toBe("listing");
 expect(listed(shared.base)).toBe(start+interval+1000);
}),120000);

test("a change that keeps size, time of last write and inode is found by its change time at the next full listing",scratch(async(directory,store)=>{
 const root=live(directory),start=Date.now(),shared=common(directory,store),file=join(root,outside);
 const at=(now:number)=>snapshotAcquireV1({root,lane:"lane",mode:"root",base:shared.base,build:true},{...shared,now:()=>now} as never);
 await at(start);
 const before=snapshotFingerprintV1(snapshotStatV1(file)!),times=lstatSync(file,{bigint:true});
 writeFileSync(file,"two");
 const restored=spawnSync("python3",["-I","-c","import os,sys; os.utime(sys.argv[1],ns=(int(sys.argv[2]),int(sys.argv[3])))",file,String(times.atimeNs),String(times.mtimeNs)],{encoding:"utf8"});
 expect(restored.status,restored.stderr).toBe(0);
 expect(snapshotFingerprintV1(snapshotStatV1(file)!)).toBe(before);
 const found=(await at(start+interval+1000))!;
 expect(readFileSync(join(found.snapshotRoot,outside),"utf8")).toBe("two");
}),120000);
''')

add('🔎️look/🧪️tests/rules.test.ts','''import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import vectors from "./🔣️.json" with {type:"json"};
import texts from "../../📖️texts/🔣️.json" with {type:"json"};
import {SNAPSHOT_CTIME_MARGIN_MS_V1,snapshotChangedSinceV1,snapshotListingDueV1} from "../⏱️due/🟦️.ts";

test("the listing and change-time rules match the vectors and an independent oracle",()=>{
 expect(vectors.marginMs).toBe(SNAPSHOT_CTIME_MARGIN_MS_V1);
 const due=vectors.due.map(row=>snapshotListingDueV1(row.listedAtMs??undefined,row.nowMs,vectors.intervalSeconds)),changed=vectors.changed.map(row=>snapshotChangedSinceV1(row.ctimeMs,row.sinceMs));
 expect(due).toEqual(vectors.due.map(row=>row.due));
 expect(changed).toEqual(vectors.changed.map(row=>row.changed));
 const result=Bun.spawnSync(["repo","tools","exec","--light","python","--",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 expect(JSON.parse(result.stdout.toString())).toEqual({due,changed});
 for(const key of ["capture.listing","capture.corrected"] as const)expect(texts.messages[key].en.length*texts.messages[key].de.length).toBeGreaterThan(0);
});
''')

F='⏩️advance/🧪️tests/📡️feed.test.ts'
sub(F,'{feed?:string;verifiedAtMs:number;generation:number}','{feed?:string;listedAtMs:number;generation:number}')
sub(F,'test("a valid feed replaces the periodic full verification, and without one the declared interval still forces it"','test("a valid feed never replaces the periodic full listing, and only the listing renews its clock"')
sub(F,''' const late=(await acquire(root,"lane",{...ports,now:()=>start+interval+5000}))!;
 expect([late.via,late.witness]).toEqual(["journal","feed"]);
 expect(state(ports).verifiedAtMs).toBe(start+interval+5000);
''',''' const soon=(await acquire(root,"lane",{...ports,now:()=>start+interval-5000}))!;
 expect([soon.via,soon.witness,state(ports).listedAtMs]).toEqual(["journal","feed",start]);
 const late=(await acquire(root,"lane",{...ports,now:()=>start+interval+5000}))!;
 expect([late.via,late.witness,state(ports).listedAtMs]).toEqual(["listing","scan",start+interval+5000]);
''')
G='🧪️tests/🤝️shared-generation/🟦️.ts'
sub(G,'...patch.verifiedAtMs===undefined?{}:{verifiedAtMs:fixture.nowMs+(patch.verifiedAtMs as number)}','...patch.listedAtMs===undefined?{}:{listedAtMs:fixture.nowMs+(patch.listedAtMs as number)}')
V='🧪️tests/🤝️shared-generation/🔣️.json'
sub(V,'"verifiedAtMs": 4000','"listedAtMs": 4000')
sub(V,'"patch": {"verifiedAtMs": -2000000}','"patch": {"listedAtMs": -2000000}')

shutil.rmtree(STAGE,ignore_errors=True)
for path,text in texts.items():
    target=os.path.join(STAGE,'tree',S+path);os.makedirs(os.path.dirname(target),exist_ok=True);open(target,'w').write(text)
os.makedirs(STAGE+'/base',exist_ok=True)
for path,digest in bases.items():
    if digest:shutil.copyfile(sources[path],STAGE+'/base/'+digest)
json.dump({"version":1,"id":"capture-looks-itself-stage","lane":"agent","title":"The snapshot lists the whole checkout on a clock of its own and compares what a command needs at the moment of use","after":["capture-survives-a-kill-stage","queue-waits-for-a-living-capture-stage"],"bases":bases,"deletes":[]},open(STAGE+'/stage.json','w'),ensure_ascii=False,indent=1)
print(len(texts),'files')
