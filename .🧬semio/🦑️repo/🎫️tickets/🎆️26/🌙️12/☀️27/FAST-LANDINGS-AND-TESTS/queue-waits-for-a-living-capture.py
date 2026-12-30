"""🏗️ Builds `queue-waits-for-a-living-capture-stage` on top of `capture-survives-a-kill-stage`: a queued command waits while the holder of the shared snapshot shows progress, and a command that gives a verdict never falls back to the live tree. Usage: python3 -I queue-waits-for-a-living-capture.py"""
import os as _os;_os.environ['SEMIO_REPO_SELF_REINSTALL']='off'  # a direct call of repo may start its own reinstall on the hub (29 December)
import hashlib,json,os,shutil,sys
LIVE='/Users/ueli/Documents/semio/'
HOME=os.path.expanduser('~/.local/share/semio/')
BEFORE=HOME+'capture-survives-a-kill-stage/tree/'
STAGE=HOME+'queue-waits-for-a-living-capture-stage'
S='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/'
texts,bases,sources={},{},{}

def key(path):
    return path[1:] if path.startswith('/') else S+path
def load(path):
    if path not in texts:
        source=BEFORE+key(path) if os.path.exists(BEFORE+key(path)) else LIVE+key(path)
        data=open(source,'rb').read();bases[key(path)]=hashlib.sha256(data).hexdigest();sources[key(path)]=source;texts[path]=data.decode()
    return texts[path]
def sub(path,old,new,count=1):
    text=load(path);found=text.count(old)
    if found!=count:sys.exit('%s: %r found %d times, wanted %d'%(path,old[:90],found,count))
    texts[path]=text.replace(old,new)
def add(path,text):
    if os.path.exists(LIVE+key(path)) or os.path.exists(BEFORE+key(path)):sys.exit(path+' exists')
    bases[key(path)]=None;texts[path]=text

A='⏩️advance/🟦️.ts'
ARRIVED='arrived=now(),limit=arrived+limits.incremental.lockWaitSeconds*1000,poll=limits.incremental.queuePollMilliseconds;\n'
sub(A,ARRIVED+' let reportedAt=arrived;\n','arrived=now(),poll=limits.incremental.queuePollMilliseconds;\n let reportedAt=arrived;\n')
sub(A,'   if(now()>limit)throw Error("snapshot-base-lock-busy");\n   if(ports.wait!==undefined','   if(snapshotWaitOverV1({arrivedMs:arrived,signMs:snapshotLastSignMsV1(base,limits.incremental.lane),nowMs:now()},limits.incremental))throw Error("snapshot-base-lock-busy");\n   if(ports.wait!==undefined')
sub(A,ARRIVED+' let reportedAt=arrived,count=','arrived=now(),limit=arrived+limits.incremental.lockOuterSeconds*1000,poll=limits.incremental.queuePollMilliseconds;\n let reportedAt=arrived,count=')
sub(A,'  if(shared===undefined)await snapshotBaseReadersDrainV1(request.base,ports,limits);\n  const advance=shared??await advanceBase({...options,heavyMembers:heavy});\n','''  const beat=snapshotBeaterV1(request.base,limits.incremental.lane,now);beat();
  if(shared===undefined)await snapshotBaseReadersDrainV1(request.base,{...ports,wait:wait=>{beat();ports.wait?.(wait);}},limits);
  const advance=shared??await advanceBase({...snapshotBeatingPortsV1(options,beat),heavyMembers:heavy});
''')
load(A);first=texts[A].index('\nimport ')+1
texts[A]=texts[A][:first]+'import {snapshotBeaterV1,snapshotBeatingPortsV1,snapshotLastSignMsV1,snapshotWaitOverV1} from "../⏳️queue-wait/🟦️.ts";\n'+texts[A][first:]

# every poll gives the event loop a turn, whatever the sleep port does: a waiter of the same process would otherwise starve the holder's input and output
sub(A,'   try{const at=new Date(now());utimesSync(ticket,at,at);}catch{}\n   await sleep(poll);\n','   try{const at=new Date(now());utimesSync(ticket,at,at);}catch{}\n   await sleep(poll);await new Promise<void>(done=>setImmediate(done));\n')
sub(A,'  await sleep(poll);\n  count=snapshotBaseReadersV1(','  await sleep(poll);await new Promise<void>(done=>setImmediate(done));\n  count=snapshotBaseReadersV1(')

C='🟦️.ts'
sub(C,''' }catch(error){
  taken.release();
  if(ports.signal?.aborted)throw ports.signal.reason;
''',''' }catch(error){
  taken.release();
  if(ports.signal?.aborted)throw ports.signal.reason;
  if(request.mode==="root"&&(error as Error).message==="snapshot-base-lock-busy")throw new SnapshotRefusalV1(languages.map(language=>snapshotTextV1(language,"capture.gave-up",{silent:limits.incremental.lockSilentSeconds,outer:limits.incremental.lockOuterSeconds})).join("\\n"));
''')

sub('🔣️.json','"lockWaitSeconds": 120,','"lockSilentSeconds": 300,\n    "lockOuterSeconds": 3600,')
Q='🧬️schema/🔣️.json'
sub(Q,'            "lockWaitSeconds",\n','            "lockSilentSeconds",\n            "lockOuterSeconds",\n')
sub(Q,'''            "lockWaitSeconds": {
              "type": "integer",
              "minimum": 1
            },
''','''            "lockSilentSeconds": {
              "type": "integer",
              "minimum": 1
            },
            "lockOuterSeconds": {
              "type": "integer",
              "minimum": 1
            },
''')

T='📖️texts/🔣️.json'
load(T)
start=texts[T].index('    "wait.base-queue": {');end=texts[T].index('    "wait.base-readers": {')
texts[T]=texts[T][:start]+'''    "wait.base-queue": {
      "en": "Waiting for the shared source snapshot: {count}. in the queue behind the command that advances it ({seconds} s; reason: base-queue). The wait goes on while that command shows progress.",
      "de": "Warte auf die gemeinsame Quelltext-Momentaufnahme: {count}. in der Warteschlange hinter dem Befehl, der sie fortschreibt ({seconds} s; Grund: base-queue). Gewartet wird, solange dieser Befehl Fortschritt zeigt."
    },
'''+texts[T][end:]
sub(T,'    "capture.failed": {\n','''    "capture.gave-up": {
      "en": "The shared source snapshot did not come free: its holder showed no progress for {silent} s, or the wait passed {outer} s. This command gives a verdict, so it did not start and did not run on the live tree. Run it again.",
      "de": "Die gemeinsame Quelltext-Momentaufnahme wurde nicht frei: ihr Halter zeigte {silent} s lang keinen Fortschritt, oder die Wartezeit überschritt {outer} s. Dieser Befehl liefert ein Urteil, deshalb wurde er nicht gestartet und lief nicht auf dem lebenden Baum. Führe ihn erneut aus."
    },
    "capture.failed": {
''')

E='⏩️advance/🧪️tests/🟦️.ts'
sub(E,'expect(waits.length).toBe(Math.floor(policy.incremental.lockWaitSeconds/policy.capture.waitReportSeconds));','expect(waits.length).toBe(Math.floor(policy.incremental.lockSilentSeconds/policy.capture.waitReportSeconds));')

add('⏳️queue-wait/🟦️.ts','''import {mkdirSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {join} from "node:path";

/** 💓️ How often at most the holder of the shared snapshot writes its sign, and how often while a clone is pending. */
export const SNAPSHOT_BEAT_MS_V1=1000;

const beatFile=(base:string,lane:string):string=>join(base,lane+".beat");

/** ⌛️ Whether a queued command gives up: the holder has shown no sign for the declared silence (counted from the arrival at the earliest), or the whole wait passed its outer limit. A holder that died needs no rule: its lease is taken over.
 * @see ./🧪️tests/🔣️.json the language-agnostic vectors */
export const snapshotWaitOverV1=(wait:Readonly<{arrivedMs:number;signMs:number;nowMs:number}>,limits:Readonly<{lockSilentSeconds:number;lockOuterSeconds:number}>):boolean=>
 wait.nowMs-wait.arrivedMs>limits.lockOuterSeconds*1000||wait.nowMs-Math.max(wait.arrivedMs,Math.min(wait.signMs,wait.nowMs))>limits.lockSilentSeconds*1000;

/** 📡️ The newest sign of progress beside the shared snapshot: the holder's beat or the list of the capture it runs. */
export function snapshotLastSignMsV1(base:string,lane:string):number{
 return Math.max(0,...[beatFile(base,lane),join(base,lane+".resume.jsonl")].map(path=>statSync(path,{throwIfNoEntry:false})?.mtimeMs??0));
}

/** 🥁️ The holder's beat: each call that follows real progress writes the sign, at most once per `SNAPSHOT_BEAT_MS_V1`; no timer of its own, so a holder that hangs falls silent. */
export function snapshotBeaterV1(base:string,lane:string,now:()=>number=Date.now):()=>void{
 let last=-Infinity;
 return ()=>{
  const at=now();
  if(at-last<SNAPSHOT_BEAT_MS_V1)return;
  last=at;
  try{mkdirSync(base,{recursive:true});writeFileSync(beatFile(base,lane),String(process.pid));utimesSync(beatFile(base,lane),new Date(at),new Date(at));}catch{}
 };
}

type BeatPortsV1=Readonly<{progress?:(settled:number)=>void;beforeRound?:(round:number)=>void;phase?:(name:never)=>void;clone?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>}>;

/** 🪞️ The seams of the beat of a clone: the clone used when no port is given, and the timer that beats while one is pending. */
export type SnapshotCloneSeamsV1=Readonly<{clone?:(source:string,target:string,signal?:AbortSignal,progress?:(settled:number)=>void)=>Promise<void>;start?:(tick:()=>void,milliseconds:number)=>()=>void}>;

const cloneTree=async(source:string,target:string,signal?:AbortSignal,progress?:(settled:number)=>void):Promise<void>=>{
 const{snapshotCloneTreeV1}=await import("../🪟️copy/🟦️.ts");
 await snapshotCloneTreeV1(source,target,signal,progress===undefined?{}:{progress});
};
const every=(tick:()=>void,milliseconds:number):(()=>void)=>{const timer=setInterval(tick,milliseconds);return ()=>clearInterval(timer);};

/** 🔌️ The ports of an advance with the beat on every sign of progress; a pending clone, which is one opaque call in a process of its own, beats while it runs, whether the command gave a clone port or the default clone is used. */
export function snapshotBeatingPortsV1<P extends BeatPortsV1>(ports:P,beat:()=>void,seams:SnapshotCloneSeamsV1={}):P&Required<Pick<BeatPortsV1,"clone">>{
 const progress=(settled:number):void=>{beat();ports.progress?.(settled);};
 const clone=ports.clone??((source:string,target:string,signal?:AbortSignal)=>(seams.clone??cloneTree)(source,target,signal,progress));
 return {...ports,progress,
  beforeRound:(round:number)=>{beat();ports.beforeRound?.(round);},
  phase:(name:never)=>{beat();ports.phase?.(name);},
  clone:async(source:string,target:string,signal?:AbortSignal)=>{const stop=(seams.start??every)(beat,SNAPSHOT_BEAT_MS_V1);try{await clone(source,target,signal);}finally{stop();}}};
}
''')

vectors={"limits":{"lockSilentSeconds":300,"lockOuterSeconds":3600},"cases":[
 {"id":"just arrived, never a sign","arrivedMs":1000,"signMs":0,"nowMs":2000,"over":False},
 {"id":"silent for exactly the limit","arrivedMs":1000,"signMs":0,"nowMs":301000,"over":False},
 {"id":"silent past the limit","arrivedMs":1000,"signMs":0,"nowMs":301001,"over":True},
 {"id":"slow but moving","arrivedMs":1000,"signMs":900000,"nowMs":1000000,"over":False},
 {"id":"moved once, then silent","arrivedMs":1000,"signMs":400000,"nowMs":700001,"over":True},
 {"id":"a sign from the future counts as now","arrivedMs":1000,"signMs":9000000,"nowMs":2000,"over":False},
 {"id":"moving but past the outer limit","arrivedMs":1000,"signMs":3601000,"nowMs":3601001,"over":True}]}
add('⏳️queue-wait/🧪️tests/🔣️.json',json.dumps(vectors,indent=1)+'\n')
add('⏳️queue-wait/🧪️tests/🐍️.py','''"""🔮️ Decides on its own whether the waits of the vectors are over, as the oracle of the TypeScript rule."""
import json,sys

v=json.load(open(sys.argv[1],encoding='utf8'));silent=v['limits']['lockSilentSeconds']*1000;outer=v['limits']['lockOuterSeconds']*1000
print(json.dumps([row['nowMs']-row['arrivedMs']>outer or row['nowMs']-max(row['arrivedMs'],min(row['signMs'],row['nowMs']))>silent for row in v['cases']]))
''')
add('⏳️queue-wait/🧪️tests/rules.test.ts','''import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import vectors from "./🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import texts from "../../📖️texts/🔣️.json" with {type:"json"};
import {snapshotWaitOverV1} from "../🟦️.ts";

test("the rule of a queued wait matches the vectors, an independent oracle and the declared limits",()=>{
 expect(vectors.limits).toEqual({lockSilentSeconds:policy.incremental.lockSilentSeconds,lockOuterSeconds:policy.incremental.lockOuterSeconds});
 const over=vectors.cases.map(row=>snapshotWaitOverV1(row,vectors.limits));
 expect(over).toEqual(vectors.cases.map(row=>row.over));
 const result=Bun.spawnSync(["repo","tools","exec","--light","python","--",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 expect(JSON.parse(result.stdout.toString())).toEqual(over);
 for(const language of ["en","de"] as const){expect(texts.messages["capture.gave-up"][language].length).toBeGreaterThan(0);expect(texts.messages["wait.base-queue"][language]).toContain("base-queue");}
});
''')
add('⏳️queue-wait/🧪️tests/🟦️.ts','''import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {snapshotAcquireV1,snapshotWithBaseLockV1} from "../../⏩️advance/🟦️.ts";
import {snapshotLeaseTakeV1} from "../../🔒️lease/🟦️.ts";
import {snapshotRunV1} from "../../🟦️.ts";

const scratch=(run:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-wait-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(root:string,file:string,text:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);};
const held=async(base:string)=>{mkdirSync(base,{recursive:true});const release=await snapshotLeaseTakeV1(base,"main",".lock");expect(release).toBeDefined();return release!;};
const clock=(step:number,each:(at:number,elapsed:number)=>void=()=>undefined)=>{const start=Date.now();let at=start;return {start,now:()=>at,sleep:async()=>{at+=step;each(at,at-start);}};};
const live=(directory:string)=>{const root=join(directory,"live");write(root,"🧰️framework/a/x.ts","export const x=1;\\n");write(root,"✏️s/Cargo.toml","[workspace]\\n");write(root,"package.json","{}");return root;};

test("a queued command waits for a holder that takes longer than two minutes and keeps making progress",scratch(async directory=>{
 const base=join(directory,"base"),release=await held(base),list=join(base,"main.resume.jsonl");
 let released=false,ran=false;
 const time=clock(1000,(at,elapsed)=>{
  if(released)return;
  writeFileSync(list,String(elapsed));utimesSync(list,new Date(at),new Date(at));
  if(elapsed>=600000){released=true;release();}
 });
 await snapshotWithBaseLockV1(base,async()=>{ran=true;},{now:time.now,sleep:time.sleep});
 expect(ran).toBe(true);
 expect(time.now()-time.start).toBeGreaterThanOrEqual(600000);
}),120000);

test("a holder that died is taken over at once",scratch(async directory=>{
 const base=join(directory,"base"),lock=join(base,"main.lock"),dead=spawnSync(process.execPath,["-e",""]).pid;
 mkdirSync(lock,{recursive:true});writeFileSync(join(lock,"owner"),String(dead));writeFileSync(join(lock,"generation"),dead+"-0");writeFileSync(join(lock,"started-at"),"1");
 const time=clock(1000);let ran=false;
 await snapshotWithBaseLockV1(base,async()=>{ran=true;},{now:time.now,sleep:time.sleep});
 expect(ran).toBe(true);
 expect(time.now()).toBe(time.start);
}));

test("a holder that is silent ends the wait after the declared silence",scratch(async directory=>{
 const base=join(directory,"base"),release=await held(base),time=clock(1000);
 try{await expect(snapshotWithBaseLockV1(base,async()=>{},{now:time.now,sleep:time.sleep})).rejects.toThrow("snapshot-base-lock-busy");}finally{release();}
 expect(time.now()-time.start).toBeGreaterThan(300000);
 expect(time.now()-time.start).toBeLessThanOrEqual(302000);
}),120000);

test("a command that gives a verdict refuses when the shared snapshot does not come free, and never runs on the live tree",scratch(async directory=>{
 const root=live(directory),base=join(directory,"base"),store=join(directory,"store"),lines:string[]=[];
 mkdirSync(store,{recursive:true});await storeGateV1.settle(store);
 const release=await held(base),time=clock(10000);
 try{
  const error=await snapshotRunV1({root,cwd:root,operation:["cargo"],mode:"root",entry:join(root,"repo.mjs"),arguments:["cargo","--","check"],environment:{} as NodeJS.ProcessEnv,lane:"look"},{base,store,heavyMembers:[],link:async()=>{},now:time.now,sleep:time.sleep,notice:(line:string)=>{lines.push(line);}} as never).then(outcome=>outcome,reason=>reason as Error);
  expect(error,lines.join("\\n")).toBeInstanceOf(Error);
  expect((error as Error).message).toContain("did not start");
  expect((error as Error).message).toContain("nicht gestartet");
 }finally{release();}
}),120000);

test("the default clone of an advance beats while it is pending: a queued command waits through a clone longer than the silence limit",scratch(async directory=>{
 const{snapshotBeaterV1,snapshotBeatingPortsV1}=await import("../🟦️.ts");
 const base=join(directory,"base"),release=await held(base);
 let tick=():void=>{},finish=():void=>{},stopped=false,released=false,ran=false;
 const time=clock(1000,(_at,elapsed)=>{
  tick();
  if(!released&&elapsed>=600000){released=true;finish();release();}
 });
 const ports=snapshotBeatingPortsV1({},snapshotBeaterV1(base,"main",time.now),{clone:()=>new Promise<void>(done=>{finish=done;}),start:beat=>{tick=beat;return ()=>{stopped=true;tick=()=>{};};}});
 const cloned=ports.clone("source","target");
 await snapshotWithBaseLockV1(base,async()=>{ran=true;},{now:time.now,sleep:time.sleep});
 await cloned;
 expect([ran,stopped]).toEqual([true,true]);
 expect(time.now()-time.start).toBeGreaterThanOrEqual(600000);
}),120000);

test("an advance leaves a sign of its progress beside the shared snapshot",scratch(async directory=>{
 const root=live(directory),base=join(directory,"base"),store=join(directory,"store");
 mkdirSync(store,{recursive:true});await storeGateV1.settle(store);
 await snapshotAcquireV1({root,lane:"lane",mode:"root",base,build:true},{store,heavyMembers:[],link:async()=>{},sleep:async()=>{},feed:async()=>undefined} as never);
 expect(existsSync(join(base,"main.beat"))).toBe(true);
}),120000);
''')

exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'queue-live-tree-part.py'),encoding='utf8').read())
shutil.rmtree(STAGE,ignore_errors=True)
for path,text in texts.items():
    target=os.path.join(STAGE,'tree',key(path));os.makedirs(os.path.dirname(target),exist_ok=True);open(target,'w').write(text)
os.makedirs(STAGE+'/base',exist_ok=True)
for path,digest in bases.items():
    if digest:shutil.copyfile(sources[path],STAGE+'/base/'+digest)
json.dump({"version":1,"id":"queue-waits-for-a-living-capture-stage","lane":"agent","title":"A queued command waits while the holder of the shared snapshot shows progress, and a command that gives a verdict never falls back to the live tree","after":["capture-survives-a-kill-stage"],"bases":bases,"deletes":[]},open(STAGE+'/stage.json','w'),ensure_ascii=False,indent=1)
print(len(texts),'files')
