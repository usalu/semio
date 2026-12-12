import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,rmSync,symlinkSync,unlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {acquireConcurrentPinsV1,readConcurrentPointersV1,writeConcurrentPointerV1}from "../../🚦️concurrent/💾️storage/🟦️.ts";
import {concurrentPinResourceV1,concurrentProtocolV1,sealConcurrentPointerV1}from "../../🚦️concurrent/🟦️.ts";
import {acquireResourceLease}from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {inspectDependencyGenerationCollectionV1,dependencyGenerationsInUseV1,danglingDependencyEntryV1,unbindUnresolvedDependencyLinksV1,discardDependencyGenerationsV1,planDependencyGenerationCollectionV1,collectUnpinnedDependencyGenerationsV1,collectDependencyGenerationsV1,dependencyGenerationCollectionPolicyV1 as policy,holdDependencyGenerationsV1,planDependencyGenerationRetirementV1,readBoundDependencyGenerationsV1,readDependencyBindingFactsV1,readHeldDependencyGenerationsV1,readDeadDependencyGenerationsV1,repointDeadDependencyGenerationsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import {javascriptDependencyBindingsV1} from "../../💾️storage/🟦️.ts";
import {dependencyConsumerNeutralRootV1,readDependencyConsumersV1,registerDependencyConsumerV1} from "../../🔗️consumers/🟦️.ts";
import cases from "./🔣️.json";
import deadCases from "./💀️dead-roots.json";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const ajv=new Ajv({strict:false}).addSchema(schema),validate=(name:string,value:unknown)=>ajv.getSchema(schema.$id+"#/$defs/"+name)!(value);
const K=(c:string)=>c.repeat(20),HOUR=3600;

test("the plan equals the python oracle on every case and satisfies its schema",()=>{
 const oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dirname,"🐍️.py")],{input:JSON.stringify({policy,cases:cases.cases}),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout);
 cases.cases.forEach((row,index)=>{expect(validate("Plan",{generations:row.generations,current:row.current,retained:row.retained,held:row.held,bound:row.bound,pressure:row.pressure})).toBe(true);const plan=planDependencyGenerationRetirementV1(row);expect(plan,row.name).toEqual(expected[index]);expect(validate("Retirement",plan)).toBe(true);});
});

const store=()=>{
 const root=mkdtempSync(join(tmpdir(),"dgc-")),make=(key:string,ready:boolean,ageSeconds:number)=>{const directory=join(root,"j",key);mkdirSync(join(directory,"node_modules"),{recursive:true});writeFileSync(join(directory,"node_modules","x.js"),"1");if(ready)writeFileSync(join(directory,"bindings.json"),"{}");const at=new Date(Date.now()-ageSeconds*1000);utimesSync(join(directory,"node_modules"),at,at);if(ready)utimesSync(join(directory,"bindings.json"),at,at);utimesSync(directory,at,at);};
 mkdirSync(join(root,"pointer"),{recursive:true});writeFileSync(join(root,"pointer","s.pointer.json"),JSON.stringify({version:1,purpose:"dependency-generation-pointer",scope:".",generation:K("a")+"0123",retired:[{generation:K("b")}]}));
 return{root,make};
};

test("retires unfinished and superseded generations that no live process holds, while other processes use the store",async()=>{
 const{root,make}=store();
 try{
  make(K("a"),true,99999);make(K("b"),true,99999);make(K("c"),true,99999);make(K("d"),true,99999);make(K("e"),false,99999);make(K("f"),false,60);make(K("1"),true,30);
  holdDependencyGenerationsV1(root,[K("d")],process.pid);
  expect(readHeldDependencyGenerationsV1(root)).toEqual([K("d")]);
  const dry=(await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:true}));expect(dry.retired.map(row=>row.key)).toEqual([K("c"),K("e")]);expect(readdirSync(join(root,"j")).length).toBe(7);
  const done=(await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false}));
  expect(done.retired).toEqual([{key:K("c"),reason:"superseded"},{key:K("e"),reason:"unfinished"}]);
  expect(readdirSync(join(root,"j")).sort()).toEqual([K("1"),K("a"),K("b"),K("d"),K("f")].sort());
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a hold of a dead process protects nothing and is removed; the hold file satisfies its schema",async()=>{
 const{root,make}=store();
 try{
  make(K("c"),true,99999);
  holdDependencyGenerationsV1(root,[K("c")],424242);
  const file=join(root,policy.holdDirectory,K("c")+".424242.json");expect(existsSync(file)).toBe(true);
  expect(validate("Hold",JSON.parse(require("node:fs").readFileSync(file,"utf8")))).toBe(true);
  expect(readHeldDependencyGenerationsV1(root,pid=>pid===process.pid)).toEqual([]);expect(existsSync(file)).toBe(false);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,alive:()=>false})).retired.map(row=>row.key)).toEqual([K("c")]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a generation that a live process runs from survives without hold, pointer or pin, whatever the separator and case, and goes once the process is gone; an unreadable process table retires nothing",async()=>{
 const{root,make}=store();
 try{
  make(K("c"),true,99999);make(K("d"),true,99999);make(K("e"),true,99999);
  const server="bun C:/semio/.cache/b/d/m/j/"+K("c")+"/node_modules/vite/bin/vite.js",other=["node D:","store","J",K("d").toUpperCase(),"node_modules","x.js"].join(String.fromCharCode(92));
  expect([...dependencyGenerationsInUseV1([K("c"),K("d"),K("e")],()=>[server])!]).toEqual([K("c")]);
  expect([...dependencyGenerationsInUseV1([K("d")],()=>[other])!]).toEqual([K("d")]);
  expect([...dependencyGenerationsInUseV1([K("c")],()=>["bun /j/"+K("c")+"f/x.js"])!]).toEqual([]);
  expect(dependencyGenerationsInUseV1([K("c")],()=>undefined)).toBeUndefined();
  const running=await collectDependencyGenerationsV1(root,{freeFraction:()=>1,dryRun:false,commands:()=>[server,other]});
  expect(running.retired.map(row=>row.key)).toEqual([K("e")]);expect(readdirSync(join(root,"j")).sort()).toEqual([K("c"),K("d")]);
  const blind=await collectDependencyGenerationsV1(root,{freeFraction:()=>1,dryRun:false,commands:()=>undefined});
  expect(blind.retired).toEqual([]);expect(blind.refused).toContain("process table");expect(readdirSync(join(root,"j")).sort()).toEqual([K("c"),K("d")]);
  const gone=await collectDependencyGenerationsV1(root,{freeFraction:()=>1,dryRun:false,commands:()=>[]});
  expect(gone.retired.map(row=>row.key)).toEqual([K("c"),K("d")]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a real process started from a generation directory keeps it through the real process table",async()=>{
 const{root,make}=store();
 try{
  make(K("c"),true,99999);make(K("d"),true,99999);
  const child=require("node:child_process").spawn(process.execPath,["-e","setTimeout(()=>{},60000)",join(root,"j",K("c"),"node_modules","vite","bin","vite.js")],{stdio:"ignore",windowsHide:true});
  try{
   await new Promise(accept=>setTimeout(accept,500));
   const live=await collectDependencyGenerationsV1(root,{freeFraction:()=>1,dryRun:true});
   expect(live.refused).toBeUndefined();expect(live.retired.map(row=>row.key)).toEqual([K("d")]);
  }finally{child.kill();}
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test("nothing is retired when no pointer can be read, and a cancellation stops between generations",async()=>{
 const{root,make}=store();
 try{
  make(K("c"),true,99999);make(K("e"),false,99999);
  const stop=new AbortController();stop.abort();
  await expect(collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,signal:stop.signal})).rejects.toThrow();
  expect(readdirSync(join(root,"j")).length).toBe(2);
  rmSync(join(root,"pointer"),{recursive:true});
  const refused=(await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false}));expect(refused.retired).toEqual([]);expect(refused.refused).toContain("pointer");expect(readdirSync(join(root,"j")).length).toBe(2);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an installer holds its generation from the first byte, so a live unfinished install of any age is never retired",async()=>{
 const{root,make}=store(),workspace=mkdtempSync(join(tmpdir(),"dgw-"));
 try{
  const generation="9".repeat(64);
  make("9".repeat(20),false,99999);make(K("e"),false,99999);
  javascriptDependencyBindingsV1(workspace,root,"scope",["../shared","local"],generation);
  expect(readHeldDependencyGenerationsV1(root)).toEqual(["9".repeat(20)]);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false})).retired.map(row=>row.key)).toEqual([K("e")]);
  expect(existsSync(join(root,"j","9".repeat(20)))).toBe(true);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,alive:()=>false})).retired.map(row=>row.key)).toEqual(["9".repeat(20)]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});

test("a generation that a registered consumer binds survives without pointer and without hold, one whose root is gone does not, and a receipt of an older shape is never judged",async()=>{
 const{root,make}=store(),first=mkdtempSync(join(tmpdir(),"dgb-")),second=mkdtempSync(join(tmpdir(),"dgb-"));
 try{
  make(K("c"),true,99999);make(K("7"),true,99999);make(K("8"),true,99999);make(K("9"),true,99999);
  const link=join(first,"node_modules");symlinkSync(join(root,"j",K("7"),"node_modules"),link);
  registerDependencyConsumerV1(root,first,[{scope:".",generation:FULL("7"),links:["node_modules"]}]);
  registerDependencyConsumerV1(root,second,[{scope:"x",generation:FULL("8"),links:["x/node_modules"]}]);
  writeFileSync(join(root,"j",K("9"),policy.readyMarker),JSON.stringify({bindings:[{sourceDirectory:join(first,"elsewhere"),targetDirectory:join(root,"j",K("9"),"node_modules")}]}));
  const old=new Date(Date.now()-99999000);for(const key of["7","8","9"]){utimesSync(join(root,"j",K(key)),old,old);utimesSync(join(root,"j",K(key),policy.readyMarker),old,old);}
  expect(readBoundDependencyGenerationsV1(root)).toEqual([K("7"),K("8"),K("9")]);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false})).retired.map(row=>row.key)).toEqual([K("c")]);
  expect(readdirSync(join(root,"j")).sort()).toEqual([K("7"),K("8"),K("9")]);
  rmSync(second,{recursive:true,force:true});
  expect(readDependencyBindingFactsV1(root)!.dead.length).toBe(1);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false})).retired.map(row=>row.key)).toEqual([K("8")]);
  expect(readDependencyConsumersV1(root).consumers.map(row=>row.value.root)).toEqual([first]);
  rmSync(first,{recursive:true,force:true});
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false})).retired.map(row=>row.key)).toEqual([K("7")]);
  expect(readDependencyConsumersV1(root).consumers).toEqual([]);expect(readdirSync(join(root,"j"))).toEqual([K("9")]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(first,{recursive:true,force:true});rmSync(second,{recursive:true,force:true});}
});

test("a link that a consumer moved to another generation keeps that generation pinned, and the one it left goes once its row names the new one",async()=>{
 const{root,make}=store(),workspace=mkdtempSync(join(tmpdir(),"dgb-"));
 try{
  make(K("1"),true,99999);make(K("2"),true,99999);
  symlinkSync(join(root,"j",K("1"),"node_modules"),join(workspace,"node_modules"));
  registerDependencyConsumerV1(root,workspace,[{scope:".",generation:FULL("2"),links:["node_modules"]}]);
  expect(readBoundDependencyGenerationsV1(root)).toEqual([K("1"),K("2")]);
  unlinkSync(join(workspace,"node_modules"));symlinkSync(join(root,"j",K("2"),"node_modules"),join(workspace,"node_modules"));
  expect(readBoundDependencyGenerationsV1(root)).toEqual([K("2")]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});

test("nothing is retired when a binding record cannot be read, and a recently written unfinished install is not dead",async()=>{
 const{root,make}=store();
 try{
  make(K("c"),true,99999);make(K("e"),false,99999);
  writeFileSync(join(root,"j",K("c"),policy.readyMarker),"{not json");
  const refused=(await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false}));expect(refused.retired).toEqual([]);expect(refused.refused).toContain("binding");
  writeFileSync(join(root,"j",K("c"),policy.readyMarker),"{}");
  const old=new Date(Date.now()-99999000);utimesSync(join(root,"j",K("c"),policy.readyMarker),old,old);utimesSync(join(root,"j",K("c")),old,old);
  writeFileSync(join(root,"j",K("e"),"node_modules","y.js"),"2");utimesSync(join(root,"j",K("e")),old,old);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false})).retired.map(row=>row.key)).toEqual([K("c")]);
  expect(existsSync(join(root,"j",K("e")))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a live shared pin lease keeps a generation, an unreadable lease registry retires nothing, and the pins are released afterwards",async()=>{
 const{root,make}=store();
 try{
  make(K("c"),true,99999);make(K("d"),true,99999);
  const released:string[]=[],claim=(pinned:Set<string>)=>async(key:string)=>pinned.has(key)?null:{release:()=>{released.push(key);}};
  const done=await collectUnpinnedDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,acquire:claim(new Set([K("c")]))});
  expect(done.retired.map(row=>row.key)).toEqual([K("d")]);expect(readdirSync(join(root,"j")).sort()).toEqual([K("c")]);expect(released).toEqual([K("d")]);
  make(K("e"),true,99999);released.length=0;
  const broken=await collectUnpinnedDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,acquire:async key=>{if(key===K("e"))throw Error("registry unreadable");return{release:()=>{released.push(key);}};}});
  expect(broken.retired).toEqual([]);expect(broken.refused).toContain("lease");expect(readdirSync(join(root,"j")).sort()).toEqual([K("c"),K("e")]);
  const dry=await collectUnpinnedDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:true,acquire:claim(new Set())});expect(dry.retired.map(row=>row.key)).toEqual([K("c"),K("e")]);expect(readdirSync(join(root,"j")).length).toBe(2);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("real pin leases: a reader of an older binary that holds the shared pin keeps its generation, and it goes once the pin is released",async()=>{
 const{root,make}=store(),directory=mkdtempSync(join(tmpdir(),"dgl-")),workspace=mkdtempSync(join(tmpdir(),"dgw-")),signal=new AbortController().signal;
 try{
  make(K("c"),true,99999);make(K("d"),true,99999);
  const reader=await acquireConcurrentPinsV1(directory,workspace,[K("c")+"0".repeat(44)],undefined,signal);
  const acquire=async(key:string)=>{try{return await acquireResourceLease({directory,resource:concurrentPinResourceV1(workspace,key),mode:"exclusive",signal,timeoutMs:0});}catch(error){if(/timed out/iu.test(String((error as Error).message)))return null;throw error;}};
  expect((await collectUnpinnedDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,acquire})).retired.map(row=>row.key)).toEqual([K("d")]);
  expect(readdirSync(join(root,"j"))).toEqual([K("c")]);
  for(const lease of reader)lease.release();
  expect((await collectUnpinnedDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,acquire})).retired.map(row=>row.key)).toEqual([K("c")]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(directory,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});

test("a bound node_modules with a dangling top-level link is found like the python walk finds it, hidden entries and real packages are not",()=>{
 const directory=mkdtempSync(join(tmpdir(),"dgd-"));
 try{
  mkdirSync(join(directory,"typescript"));mkdirSync(join(directory,"@scope","pkg"),{recursive:true});symlinkSync(join(directory,"typescript"),join(directory,"alias"));symlinkSync(join(directory,"missing-target"),join(directory,".bin-gone"));
  const walk=()=>spawnSync(requireTestToolV1("python"),["-I","-c","import os,sys\nd=sys.argv[1]\nprint(sorted(n for n in os.listdir(d) if not n.startswith('.') and not os.path.exists(os.path.join(d,n))))",directory],{encoding:"utf8"}).stdout.trim();
  expect(danglingDependencyEntryV1(directory)).toBeUndefined();expect(walk()).toBe("[]");
  symlinkSync(join(directory,"gone"),join(directory,"zod"));
  expect(danglingDependencyEntryV1(directory)).toBe("zod");expect(walk()).toBe("['zod']");
  rmSync(join(directory,"typescript"),{recursive:true});
  expect(danglingDependencyEntryV1(directory)).toBe("alias");expect(walk()).toBe("['alias', 'zod']");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("discarding removes every synchronization receipt and the ready marker of each current generation, so the next synchronization rebuilds; it never throws on an empty store",()=>{
 const{root,make}=store();
 try{
  make(K("a"),true,99999);make(K("b"),true,99999);
  mkdirSync(join(root,"generation"));writeFileSync(join(root,"generation","1.x.sync.json"),"{}");writeFileSync(join(root,"generation","1.x.receipt.json"),"{}");
  expect(discardDependencyGenerationsV1(root)).toEqual({receipts:1,generations:1});
  expect(existsSync(join(root,"j",K("a"),policy.readyMarker))).toBe(false);expect(existsSync(join(root,"j",K("b"),policy.readyMarker))).toBe(true);expect(existsSync(join(root,"generation","1.x.receipt.json"))).toBe(true);
  expect(discardDependencyGenerationsV1(join(root,"nothing"))).toEqual({receipts:0,generations:0});
 }finally{rmSync(root,{recursive:true,force:true});}
});

const fat=(root:string,key:string,packages:number,ageSeconds=99999)=>{
 const directory=join(root,"j",key);
 for(let index=0;index<packages;index++){mkdirSync(join(directory,"node_modules","p"+index,"lib"),{recursive:true});for(let file=0;file<20;file++)writeFileSync(join(directory,"node_modules","p"+index,"lib","f"+file+".js"),"1");}
 const at=new Date(Date.now()-ageSeconds*1000);for(const path of [join(directory,"node_modules"),directory])utimesSync(path,at,at);
};
const entriesOf=(path:string):number=>Number(spawnSync(requireTestToolV1("python"),["-I","-c","import os,sys\nprint(sum(len(d)+len(f) for _,d,f in os.walk(sys.argv[1])))",path],{encoding:"utf8"}).stdout.trim());
const setPointer=(root:string,retired:readonly {generation:string;atMs:number}[],current=K("a"))=>writeFileSync(join(root,"pointer","s.pointer.json"),JSON.stringify({version:1,purpose:"dependency-generation-pointer",scope:".",generation:current+"0123",retired}));

test("the policy equals the retention of the concurrent storage protocol it replaces for the retained generations",()=>{
 const retention=concurrentProtocolV1.retention;
 expect(policy.retainedGraceSeconds*1000).toBe(retention.graceMilliseconds);expect(policy.rollbackSeconds*1000).toBe(retention.rollbackMilliseconds);expect(policy.pressureFreeFraction).toBe(retention.pressureFreeFraction);
});

test("a retained generation goes after its retention, the newest of a scope after the rollback time, and under pressure at once",()=>{
 const{root,make}=store(),now=Date.now(),H=3600000;
 try{
  for(const c of ["b","c","d","e"])make(K(c),true,99999);
  setPointer(root,[{generation:K("b"),atMs:now-7*H},{generation:K("c"),atMs:now-8*H},{generation:K("d"),atMs:now-30*H}]);
  const plan=(freeFraction:number)=>planDependencyGenerationCollectionV1(root,{commands:()=>[],freeFraction:()=>freeFraction,now:()=>now}).retire.map(row=>row.key);
  expect(plan(1)).toEqual([K("c"),K("d"),K("e")]);
  expect(plan(0.1)).toEqual([K("b"),K("c"),K("d"),K("e")]);
  setPointer(root,[{generation:K("b"),atMs:now-25*H}]);expect(plan(1)).toEqual([K("b"),K("c"),K("d"),K("e")]);
  expect(planDependencyGenerationCollectionV1(root,{commands:()=>[],freeFraction:()=>0.1,now:()=>now}).pressure).toBe(true);expect(planDependencyGenerationCollectionV1(root,{commands:()=>[],freeFraction:()=>0.25,now:()=>now}).pressure).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a store of any size is paged through in bounded batches with progress and never deferred wholesale",async()=>{
 const{root,make}=store();
 try{
  for(const c of ["c","d","e"]){make(K(c),true,99999);fat(root,K(c),40);}
  const total=entriesOf(join(root,"j")),rows:number[]=[];
  const result=await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,batchEntries:128,progress:row=>{rows.push(row.entries);}});
  expect(result.retired.map(row=>row.key)).toEqual([K("c"),K("d"),K("e")]);expect(result.more).toBe(false);expect(result.finished).toEqual([]);
  expect(result.entries).toBeGreaterThan(128*3);expect(result.entries).toBe(total-3);
  expect(rows.length).toBeGreaterThan(Math.floor(result.entries/128));expect(rows).toEqual([...rows].sort((left,right)=>left-right));
  expect(readdirSync(join(root,"j"))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a cancelled removal leaves a tombstone that the next run finishes first, entry for entry",async()=>{
 const{root,make}=store();
 try{
  make(K("c"),true,99999);fat(root,K("c"),60);
  const total=entriesOf(join(root,"j")),stop=new AbortController();let last=0,ticks=0;
  await expect(collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,batchEntries:128,signal:stop.signal,progress:row=>{last=row.entries;if(++ticks===3)stop.abort();}})).rejects.toThrow();
  expect(readdirSync(join(root,"j"))).toEqual([policy.tombstonePrefix+K("c")]);expect(last).toBe(384);
  expect(planDependencyGenerationCollectionV1(root,{commands:()=>[],freeFraction:()=>1}).tombstones).toEqual([K("c")]);
  const dry=await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:true});expect(dry.finished).toEqual([K("c")]);expect(readdirSync(join(root,"j")).length).toBe(1);
  const again=await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,batchEntries:128});
  expect(again.finished).toEqual([K("c")]);expect(again.retired).toEqual([]);expect(again.entries+last+1).toBe(total);expect(readdirSync(join(root,"j"))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a time budget stops between batches without losing anything, says more follow, and the next run resumes",async()=>{
 const{root,make}=store();
 try{
  make(K("c"),true,99999);make(K("d"),true,99999);fat(root,K("c"),40);fat(root,K("d"),40);
  let time=0;const first=await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false,batchEntries:64,maximumMilliseconds:25,clock:()=>time,progress:()=>{time+=10;}});
  expect(first.more).toBe(true);expect(first.retired).toEqual([]);expect(readdirSync(join(root,"j")).sort()).toEqual([policy.tombstonePrefix+K("c"),K("d")]);
  const second=await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false});
  expect(second.more).toBe(false);expect(second.finished).toEqual([K("c")]);expect(second.retired.map(row=>row.key)).toEqual([K("d")]);expect(readdirSync(join(root,"j"))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("under pressure the retired generations of a pointer are collected, a held one is not, and the finished tree is gone on the python side too",async()=>{
 const{root,make}=store(),now=Date.now();
 try{
  make(K("a"),true,99999);make(K("b"),true,99999);make(K("c"),true,99999);
  setPointer(root,[{generation:K("b"),atMs:now-1000},{generation:K("c"),atMs:now-2000}]);holdDependencyGenerationsV1(root,[K("c")],process.pid);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false})).retired).toEqual([]);
  const done=await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>0.05,dryRun:false});
  expect(done.pressure).toBe(true);expect(done.retired.map(row=>row.key)).toEqual([K("b")]);
  const gone=spawnSync(requireTestToolV1("python"),["-I","-c","import os,sys\nprint(sorted(os.listdir(sys.argv[1])))",join(root,"j")],{encoding:"utf8"}).stdout.trim();
  expect(gone).toBe("['"+K("a")+"', '"+K("c")+"']");
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("read-only inspection and dry-run preserve dead holds and declare pin uncertainty",async()=>{
 const fixture=JSON.parse(await Bun.file(join(import.meta.dir,"inspection.json")).text()) as {live:string;dead:string;expectedCandidates:{key:string;reason:string}[];pinStatus:string};
 const{root,make}=store();
 try{
  make(fixture.live,true,99999);make(fixture.dead,true,99999);const holds=join(root,policy.holdDirectory);mkdirSync(holds,{recursive:true});
  const live=join(holds,fixture.live+".111.json"),dead=join(holds,fixture.dead+".222.json");writeFileSync(live,"live");writeFileSync(dead,"dead");
  const options={commands:()=>[],freeFraction:()=>1,alive:(pid:number)=>pid===111};
  const inspection=inspectDependencyGenerationCollectionV1(root,options);
  expect(validate("Inspection",inspection)).toBe(true);expect(validate("Inspection",{...inspection,pinStatus:"verified"})).toBe(false);expect(inspection.pinStatus).toBe(fixture.pinStatus);expect(inspection.candidates).toEqual(fixture.expectedCandidates);
  expect(readdirSync(holds).sort()).toEqual([fixture.live+".111.json",fixture.dead+".222.json"].sort());
  const direct=await collectDependencyGenerationsV1(root,{...options,dryRun:true});expect(direct.retired).toEqual(fixture.expectedCandidates);expect(existsSync(dead)).toBe(true);
  const dry=await collectUnpinnedDependencyGenerationsV1(root,{...options,dryRun:true,acquire:async()=>{throw Error("dry run must not take a pin");}});
  expect(dry.retired).toEqual(fixture.expectedCandidates);expect(existsSync(dead)).toBe(true);expect(existsSync(live)).toBe(true);
  const oracle=spawnSync(requireTestToolV1("python"),["-I","-c","import json,sys; v=json.load(sys.stdin); print(json.dumps([{'key':v['dead'],'reason':'superseded'}]))"],{input:JSON.stringify(fixture),encoding:"utf8"});
  expect(oracle.status).toBe(0);expect(inspection.candidates).toEqual(JSON.parse(oracle.stdout));
 }finally{rmSync(root,{recursive:true,force:true});}
});

const FULL=(c:string)=>c.repeat(64),LANE=(root:string,key:string,scope:string,pinned:boolean,stamp:number,shape:"neutral"|"legacy"="neutral",consumer?:string)=>{
 const directory=join(root,"j",K(key));
 mkdirSync(join(directory,"node_modules"),{recursive:true});writeFileSync(join(directory,"node_modules","x.js"),"1");
 const source=shape==="neutral"?join(dependencyConsumerNeutralRootV1(root),scope,"node_modules"):join(tmpdir(),"legacy-checkout",scope,"node_modules");
 writeFileSync(join(directory,policy.readyMarker),JSON.stringify({scope,generation:FULL(key),bindings:[{sourceDirectory:source,targetDirectory:join(directory,"node_modules")}]}));
 if(pinned)registerDependencyConsumerV1(root,consumer!,[{scope:scope+"/"+key,generation:FULL(key),links:[]}]);
 const at=new Date(Date.now()-stamp*1000);utimesSync(join(directory,policy.readyMarker),at,at);utimesSync(directory,at,at);
};

test("dead generations equal the python oracle on every fixture row",()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️dead-roots.py")],{input:JSON.stringify(deadCases),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as {dead:string[];bound:string[]}[];
 deadCases.cases.forEach((row,index)=>{
  const{root}=store(),consumer=mkdtempSync(join(tmpdir(),"dgd-"));
  try{
   row.generations.forEach((generation,position)=>LANE(root,generation.key,generation.scope,generation.pinned,99999-position,generation.shape as "neutral"|"legacy",consumer));
   const facts=readDependencyBindingFactsV1(root)!;
   expect(readDeadDependencyGenerationsV1(root,facts.consumers).map(dead=>dead.key.slice(0,1)),row.name).toEqual(expected[index]!.dead);
   expect(facts.bound.map(key=>key.slice(0,1)).sort(),row.name).toEqual(expected[index]!.bound);
  }finally{rmSync(root,{recursive:true,force:true});rmSync(consumer,{recursive:true,force:true});}
 });
});

test("a pointer that names a generation of a vanished lane moves to the live generation of its scope and the dead one is retired at once, even without pressure",async()=>{
 const{root}=store();
 try{
  rmSync(join(root,"pointer"),{recursive:true});
  const consumer=mkdtempSync(join(tmpdir(),"dgd-"));LANE(root,"a","hub",false,99999);LANE(root,"b","hub",true,99999,"neutral",consumer);LANE(root,"c","other",true,99999,"neutral",consumer);
  writeConcurrentPointerV1(root,sealConcurrentPointerV1(null,"hub",FULL("a"),1000,111));
  writeConcurrentPointerV1(root,sealConcurrentPointerV1(null,"other",FULL("c"),1000,222));
  const dry=await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:true});
  expect(dry.retired.map(row=>row.key)).toEqual([K("a")]);expect(readConcurrentPointersV1(root).find(pointer=>pointer.scope==="hub")!.generation).toBe(FULL("a"));
  const done=await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false});
  expect(done.retired).toEqual([{key:K("a"),reason:"superseded"}]);
  expect(readdirSync(join(root,"j")).sort()).toEqual([K("b"),K("c")]);
  const hub=readConcurrentPointersV1(root).find(pointer=>pointer.scope==="hub")!;
  expect(hub.generation).toBe(FULL("b"));expect(hub.bytes).toBe(111);expect(hub.retired.map(row=>row.generation)).toEqual([FULL("a")]);
  expect(readConcurrentPointersV1(root).find(pointer=>pointer.scope==="other")!.generation).toBe(FULL("c"));
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a dead generation whose pointer cannot be rewritten stays, because a pointer still names it",async()=>{
 const{root}=store();
 try{
  rmSync(join(root,"pointer"),{recursive:true});
  const consumer=mkdtempSync(join(tmpdir(),"dgd-"));LANE(root,"a","hub",false,99999);LANE(root,"b","hub",true,99999,"neutral",consumer);
  writeConcurrentPointerV1(root,sealConcurrentPointerV1(null,"hub",FULL("a"),1000,1));
  expect(repointDeadDependencyGenerationsV1(root,[{key:K("a"),scope:"hub",replacement:FULL("b"),replacementKey:K("b")}],5000)).toEqual(["hub"]);
  expect(readConcurrentPointersV1(root)[0]!.generation).toBe(FULL("b"));
  expect(repointDeadDependencyGenerationsV1(root,[{key:K("a"),scope:"hub",replacement:FULL("b"),replacementKey:K("b")}],6000)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a provider generation that a retained generation aliases into survives the collector, and is collected once nothing aliases it",async()=>{
 if(process.platform==="win32")return;
 const{root,make}=store(),first=mkdtempSync(join(tmpdir(),"dgb-"));
 try{
  make(K("7"),true,99999);make(K("8"),true,99999);make(K("9"),true,99999);
  mkdirSync(join(root,"j",K("8"),"node_modules","react"),{recursive:true});mkdirSync(join(root,"j",K("7"),"node_modules"),{recursive:true});
  symlinkSync(join(root,"j",K("8"),"node_modules","react"),join(root,"j",K("7"),"node_modules","react"));
  symlinkSync(join(root,"j",K("7"),"node_modules"),join(first,"node_modules"));
  registerDependencyConsumerV1(root,first,[{scope:".",generation:FULL("7"),links:["node_modules"]}]);
  const old=new Date(Date.now()-99999000);for(const key of["7","8","9"]){utimesSync(join(root,"j",K(key),"node_modules"),old,old);utimesSync(join(root,"j",K(key)),old,old);utimesSync(join(root,"j",K(key),policy.readyMarker),old,old);}
  expect(readBoundDependencyGenerationsV1(root)).toEqual([K("7"),K("8")]);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false})).retired.map(row=>row.key)).toEqual([K("9")]);
  expect(readdirSync(join(root,"j")).sort()).toEqual([K("7"),K("8")]);expect(existsSync(join(root,"j",K("7"),"node_modules","react"))).toBe(true);
  unlinkSync(join(root,"j",K("7"),"node_modules","react"));
  for(const key of["7","8"]){const at=new Date(Date.now()-99999000);utimesSync(join(root,"j",K(key),"node_modules"),at,at);utimesSync(join(root,"j",K(key)),at,at);}
  expect(readBoundDependencyGenerationsV1(root)).toEqual([K("7")]);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false})).retired.map(row=>row.key)).toEqual([K("8")]);
  expect(readdirSync(join(root,"j"))).toEqual([K("7")]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(first,{recursive:true,force:true});}
});

test("a generation that a current, held or kept generation links into survives the collector, transitively and through scope folders, however old it is",async()=>{
 if(process.platform==="win32")return;
 const{root,make}=store();
 try{
  make(K("a"),true,99999);make(K("7"),true,99999);make(K("8"),true,99999);make(K("9"),true,99999);
  mkdirSync(join(root,"j",K("7"),"node_modules","@types","react"),{recursive:true});mkdirSync(join(root,"j",K("8"),"node_modules","react"),{recursive:true});
  mkdirSync(join(root,"j",K("a"),"node_modules","@types"),{recursive:true});
  symlinkSync(join(root,"j",K("7"),"node_modules","@types","react"),join(root,"j",K("a"),"node_modules","@types","react"));
  symlinkSync(join(root,"j",K("8"),"node_modules","react"),join(root,"j",K("7"),"node_modules","react"));
  const old=new Date(Date.now()-99999000);for(const key of["7","8","9"])for(const path of[join(root,"j",K(key)),join(root,"j",K(key),"node_modules"),join(root,"j",K(key),policy.readyMarker)])utimesSync(path,old,old);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:true})).retired.map(row=>row.key)).toEqual([K("9")]);
  expect((await collectDependencyGenerationsV1(root,{commands:()=>[],freeFraction:()=>1,dryRun:false})).retired.map(row=>row.key)).toEqual([K("9")]);
  expect(readdirSync(join(root,"j")).sort()).toEqual([K("7"),K("8"),K("a")]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a link inside a scope folder that no longer resolves is found, and an unresolved consumer link is unbound so the next synchronization relinks it",()=>{
 if(process.platform==="win32")return;
 const{root,make}=store(),workspace=mkdtempSync(join(tmpdir(),"dgw-"));
 try{
  make(K("7"),true,99999);
  mkdirSync(join(root,"j",K("7"),"node_modules","@types"),{recursive:true});
  symlinkSync(join(root,"j",K("c"),"node_modules","@types","react-dom"),join(root,"j",K("7"),"node_modules","@types","react-dom"));
  expect(danglingDependencyEntryV1(join(root,"j",K("7"),"node_modules"))).toBe(join("@types","react-dom"));
  mkdirSync(join(workspace,"hub"),{recursive:true});symlinkSync(join(root,"j",K("7"),"node_modules"),join(workspace,"hub","node_modules"));
  registerDependencyConsumerV1(root,workspace,[{scope:"hub",generation:K("7").padEnd(64,"7"),links:["hub/node_modules"]}]);
  expect(unbindUnresolvedDependencyLinksV1(root,workspace)).toEqual(["hub/node_modules"]);
  expect(()=>lstatSync(join(workspace,"hub","node_modules"))).toThrow();
  expect(unbindUnresolvedDependencyLinksV1(root,workspace)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});
