import{afterAll,expect,test}from"bun:test";
import openingCheckpointCases from "./🧾️opening-checkpoint.json" with {type:"json"};
import cancellationCases from "./🧾️cancellation.json" with {type:"json"};
import deadPinCases from "./🧾️dead-pin-grace.json" with {type:"json"};
import{closeSync,fstatSync,lstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,readSync,readdirSync,realpathSync,rmSync,utimesSync,writeFileSync,writeSync}from"node:fs";
import{createHash}from"node:crypto";
import{tmpdir}from"node:os";
import{dirname,join,relative}from"node:path";
import{runToolSyncV1}from"../../../../../../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🟦️.ts";
import{parseMemberIndexV1,recordMemberLeafV1}from"../../🟨️.mjs";
import storage from"../../../../../../../../../../🏗️build/📥️inputs/💾️storage/🧬️schema/🔣️.json"with{type:"json"};

const scan=await import(new URL("../../🔎️scan/🟦️.ts",import.meta.url).href) as typeof import("../../🔎️scan/🟦️.ts");
const roots:string[]=[],oracle=join(import.meta.dir,"🐍️.py"),policy=storage.definitions.OptionalQuota.definitions.DefaultPolicy.const,HOUR=3600000;
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const control=(cancelled=()=>false)=>({cancelled,progress:()=>{}});
const hex=(seed:number,length:number)=>Array.from({length},(_,i)=>"0123456789abcdef"[(seed*7+i*13+(seed>>3))%16]).join("");

type Spec={group:string;leaves:readonly{name:string;bytes:number}[];ageMs:number};
/** 🧪️ An image root whose groups hold the given optional leaves (indexed by the real member recorder) plus a mandatory receipt each; every leaf of a group carries the group's age. */
function image(specs:readonly Spec[],now:number):string{
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(parent,{recursive:true});
 const root=mkdtempSync(join(realpathSync(parent),"lru-"));roots.push(root);
 for(const spec of specs){const base=join(root,"inference",...(spec.group==="canonical"?[]:spec.group.split("/")));
  for(const leaf of spec.leaves){const path=join(base,leaf.name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(leaf.bytes,1));const at=(now-spec.ageMs)/1000;utimesSync(path,at,at);recordMemberLeafV1({openSync,fstatSync,readSync,writeSync,closeSync,lstatSync,readFileSync},root,path);}
  mkdirSync(join(base,"inference"),{recursive:true});writeFileSync(join(base,"inference","emoji-project-json.receipt.json"),"{}");}
 return root;
}
function files(root:string):string[]{const out:string[]=[];const walk=(at:string)=>{for(const entry of readdirSync(join(root,at),{withFileTypes:true})){const name=at?at+"/"+entry.name:entry.name;if(entry.isDirectory())walk(name);else out.push(name);}};walk("");return out.sort();}
const leasePort=(busy:ReadonlySet<string>,taken:string[],released:{count:number})=>({lease:async(kind:"selection"|"dataset"|"canonical",identity:string)=>{const group=kind==="canonical"?"canonical":(kind==="dataset"?"contexts/":"selections/")+identity;taken.push(group);return busy.has(group)?undefined:{release:()=>{released.count++;}};}});
const leaf=(index:number,kind:number)=>kind===0?"np/"+hex(index,24)+"-"+hex(index,12)+".json":kind===1?"np/ob/"+hex(index+101,64)+".br":kind===2?"mr/k"+index+"-"+index+"-"+hex(index+7,16)+".idx":"mr/k"+index+"-"+index+"-"+hex(index+7,16)+".pack";

test("an over-limit optional cache retires least recently written groups down to the target, never busy, in-use or excluded ones, and keeps mandatory files and a compacted index",async()=>{
 const now=Date.now(),specs:Spec[]=[
  {group:"contexts/"+"a".repeat(64),leaves:[{name:leaf(1,0),bytes:4000},{name:leaf(1,1),bytes:3000}],ageMs:30*HOUR},
  {group:"selections/"+"b".repeat(64),leaves:[{name:leaf(2,0),bytes:2000},{name:leaf(2,2),bytes:100},{name:leaf(2,3),bytes:900}],ageMs:20*HOUR},
  {group:"contexts/"+"c".repeat(64),leaves:[{name:leaf(3,0),bytes:5000}],ageMs:10*HOUR},
  {group:"canonical",leaves:[{name:leaf(4,0),bytes:1000}],ageMs:5*HOUR},
  {group:"selections/"+"d".repeat(64),leaves:[{name:leaf(5,0),bytes:6000}],ageMs:60000}],root=image(specs,now),taken:string[]=[],released={count:0};
 const report=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(["contexts/"+"c".repeat(64)]),taken,released),control(),{targetBytes:9000,now});
 expect(report).toMatchObject({usedBytes:22000,maximumBytes:policy.maximumBytes,targetBytes:9000,retiredGroups:3,retiredFiles:6,retiredBytes:11000,remainingBytes:11000,busy:1,protected:1,excluded:0,cancelled:false});
 expect(taken).toEqual(["contexts/"+"a".repeat(64),"selections/"+"b".repeat(64),"contexts/"+"c".repeat(64),"canonical"]);expect(released.count).toBe(3);
 const left=files(root);
 for(const spec of specs){const prefix="inference/"+(spec.group==="canonical"?"":spec.group+"/"),gone=["contexts/"+"a".repeat(64),"selections/"+"b".repeat(64),"canonical"].includes(spec.group);
  for(const row of spec.leaves)expect(left.includes(prefix+row.name)).toBe(!gone);
  expect(left.includes(prefix+"inference/emoji-project-json.receipt.json")).toBe(true);
  const index=parseMemberIndexV1(readFileSync(join(root,prefix,"members.jsonl"),"utf8"),spec.group);expect(index.valid).toBe(true);expect(index.rows.size).toBe(gone?0:spec.leaves.length);}
 const again=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),[],{count:0}),control(),{targetBytes:9000,now});
 expect(again).toMatchObject({usedBytes:11000,retiredGroups:1,retiredBytes:5000,remainingBytes:6000,protected:0});
 const fresh=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),[],{count:0}),control(),{targetBytes:0,now});
 expect(fresh).toMatchObject({usedBytes:6000,retiredGroups:0,protected:1,remainingBytes:6000});
});

test("a dry run plans without leases or removals, the own namespace is excluded and a cancelled pass stops before the next group",async()=>{
 const now=Date.now(),specs:Spec[]=[{group:"contexts/"+"e".repeat(64),leaves:[{name:leaf(6,0),bytes:700}],ageMs:9*HOUR},{group:"selections/"+"f".repeat(64),leaves:[{name:leaf(7,0),bytes:800}],ageMs:8*HOUR},{group:"contexts/"+"0".repeat(64),leaves:[{name:leaf(8,0),bytes:900}],ageMs:7*HOUR}],root=image(specs,now),before=files(root),taken:string[]=[];
 const plan=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),taken,{count:0}),control(),{targetBytes:1000,dryRun:true,exclude:["contexts/"+"e".repeat(64)],now});
 expect(plan).toMatchObject({usedBytes:2400,retiredGroups:2,retiredBytes:1700,remainingBytes:700,excluded:1,retiredFiles:0});expect(taken).toEqual([]);expect(files(root)).toEqual(before);
 const released={count:0};const cut=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),[],released),control(()=>released.count>0),{targetBytes:0,now});
 expect(cut).toMatchObject({retiredGroups:1,cancelled:true,remainingBytes:1700});
 const within=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),taken,{count:0}),control(),{now});
 expect(within).toMatchObject({usedBytes:1700,targetBytes:policy.lowWaterBytes,retiredGroups:0,remainingBytes:1700});expect(taken).toEqual([]);
 await expect(scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),[],{count:0}),control(),{targetBytes:-1})).rejects.toThrow("exact-optional-graph-target-bytes-required");
});

for(const row of cancellationCases)test(`cancellation during optional ${row.scope} inventory leaves the cache intact`,async()=>{
 const now=Date.now(),group="canonical",leaves=Array.from({length:row.leafCount},(_,i)=>({name:leaf(i,3),bytes:1}));
 const root=image([{group,leaves,ageMs:HOUR}],now),before=files(root),controller=new AbortController(),taken:string[]=[];
 const port=control(()=>controller.signal.aborted),options={targetBytes:row.targetBytes,now};
 const work=row.scope==="groups"
  ?scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),taken,{count:0}),port,options)
  :scan.retireBuildGraphOptionalEntriesLruV1(root,group,port,options);
 controller.abort();
 const result=await work;
 expect(result).toMatchObject({cancelled:true,retiredFiles:0});
 expect(taken).toEqual([]);
 expect(files(root)).toEqual(before);
});

test("the retired groups and the remaining bytes equal the independent Python model on 120 seeded caches",async()=>{
 const now=Math.floor(Date.now()/1000)*1000,cases:unknown[]=[],actual:unknown[]=[];let seed=17;const random=(n:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%n;};
 for(let index=0;index<120;index++){
  const count=1+random(6),specs:Spec[]=[],busy=new Set<string>(),exclude:string[]=[];
  for(let g=0;g<count;g++){const group=g===0&&random(2)?"canonical":(random(2)?"contexts/":"selections/")+hex(index*16+g,64);if(specs.some(spec=>spec.group===group))continue;specs.push({group,leaves:[...new Map(Array.from({length:1+random(3)},(_,l)=>({name:leaf(index*64+g*8+l,random(4)),bytes:1+random(3000)})).map(row=>[row.name,row])).values()],ageMs:random(3)===0?1000*random(500):HOUR+random(40)*HOUR});if(random(5)===0)busy.add(group);if(random(7)===0)exclude.push(group);}
  const targetBytes=random(6000),root=image(specs,now),before=new Set(specs.flatMap(spec=>spec.leaves.map(row=>spec.group+"|"+row.name)));
  const report=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(busy,[],{count:0}),control(),{targetBytes,exclude,now});
  const left=new Set(files(root)),retired=specs.filter(spec=>spec.leaves.every(row=>!left.has("inference/"+(spec.group==="canonical"?"":spec.group+"/")+row.name))).map(spec=>spec.group).sort();
  expect(before.size).toBe(specs.reduce((sum,spec)=>sum+spec.leaves.length,0));
  cases.push({targetBytes,now,protectedMs:600000,busy:[...busy],exclude,groups:specs.map(spec=>({group:spec.group,bytes:spec.leaves.reduce((sum,row)=>sum+row.bytes,0),newest:now-spec.ageMs}))});
  actual.push({retired,remainingBytes:report.remainingBytes});
  rmSync(root,{recursive:true,force:true});
 }
 const file=join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"lru-cases-"+process.pid+".json");writeFileSync(file,JSON.stringify({cases}));
 try{const run=runToolSyncV1("python",["-I",oracle,file],{encoding:"utf8",maxBuffer:1<<26});expect(run.status,run.stderr).toBe(0);expect(actual).toEqual(JSON.parse(run.stdout));}finally{rmSync(file,{force:true});}
},120000);

/** 🧪️ One group whose leaves each carry an age of their own (indexed by the real member recorder). */
function agedImage(group:string,rows:readonly{name:string;bytes:number;ageMs:number}[],now:number):string{
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(parent,{recursive:true});
 const root=mkdtempSync(join(realpathSync(parent),"lru-"));roots.push(root);const base=join(root,"inference",...(group==="canonical"?[]:group.split("/")));
 for(const row of rows){const path=join(base,row.name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(row.bytes,1));const at=(now-row.ageMs)/1000;utimesSync(path,at,at);recordMemberLeafV1({openSync,fstatSync,readSync,writeSync,closeSync,lstatSync,readFileSync},root,path);}
 return root;
}
const record=(index:number)=>"np/"+hex(index,24)+"-"+hex(index,12)+".json",pack=(index:number,which:string)=>record(index)+".records/m"+index+"-"+index+"-"+hex(index+3,16)+"."+which;

test("the own group sheds the accelerator packs of its least recently written units first, keeps every record while that is enough, keeps shared observation blocks and protected units, and compacts its index",async()=>{
 const now=Date.now(),group="selections/"+"9".repeat(64),rows=[
  {name:record(1),bytes:100,ageMs:30*HOUR},{name:pack(1,"pack"),bytes:4000,ageMs:30*HOUR},{name:pack(1,"idx"),bytes:200,ageMs:30*HOUR},
  {name:record(2),bytes:100,ageMs:20*HOUR},{name:pack(2,"pack"),bytes:3000,ageMs:25*HOUR},
  {name:record(3),bytes:100,ageMs:60000},{name:pack(3,"pack"),bytes:5000,ageMs:60000},
  {name:leaf(4,1),bytes:700,ageMs:40*HOUR},{name:leaf(5,3),bytes:300,ageMs:10*HOUR}],root=agedImage(group,rows,now);
 const total=rows.reduce((sum,row)=>sum+row.bytes,0),before=files(root);
 const plan=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:6600,otherBytes:500,dryRun:true,now});
 expect(plan).toMatchObject({usedBytes:total+500,shedUnits:3,shedBytes:7500,retiredEntries:0,retiredFiles:0,protected:0,remainingBytes:6500});expect(files(root)).toEqual(before);
 const report=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:6600,otherBytes:500,now});
 expect(report).toMatchObject({shedUnits:3,shedBytes:7500,retiredEntries:0,retiredFiles:4,retiredBytes:0,protected:0,cancelled:false});
 const left=files(root).map(name=>name.slice(("inference/"+group+"/").length));
 for(const gone of[pack(1,"pack"),pack(1,"idx"),pack(2,"pack"),leaf(5,3)])expect(left.includes(gone)).toBe(false);
 for(const kept of[record(1),record(2),record(3),pack(3,"pack"),leaf(4,1)])expect(left.includes(kept)).toBe(true);
 const index=parseMemberIndexV1(readFileSync(join(root,"inference",...group.split("/"),"members.jsonl"),"utf8"),group);expect(index.valid).toBe(true);expect(index.rows.size).toBe(5);
 const within=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:1000000,now});expect(within).toMatchObject({shedUnits:0,retiredEntries:0,retiredFiles:0});
 let calls=0;const cut=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(()=>calls++>0),{targetBytes:0,now});expect(cut.cancelled).toBe(true);
 await expect(scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:-1})).rejects.toThrow("exact-optional-graph-target-bytes-required");
});

test("a finished owner record outlives the packs of every owner: a cache that cannot hold the packs keeps all headers, and only a cache that cannot hold the headers retires the oldest of them",async()=>{
 const now=Date.now(),group="selections/"+"8".repeat(64),count=40,unique=(index:number,which?:string)=>"np/"+createHash("sha256").update("owner"+index).digest("hex").slice(0,24)+"-aaaaaaaaaaaa.json"+(which?".records/m"+index+"-"+index+"-"+createHash("sha256").update("pack"+index).digest("hex").slice(0,16)+"."+which:""),rows=Array.from({length:count},(_,index)=>[{name:unique(index+1),bytes:7000,ageMs:(100-index)*HOUR},{name:unique(index+1,"pack"),bytes:300000,ageMs:(100-index)*HOUR},{name:unique(index+1,"idx"),bytes:20000,ageMs:(100-index)*HOUR}]).flat(),root=agedImage(group,rows,now);
 const headers=count*7000,packs=count*320000,target=headers+1000000;
 const report=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:target,now});
 expect(report.retiredEntries).toBe(0);expect(report.remainingBytes).toBeLessThanOrEqual(target);expect(report.shedBytes).toBe(headers+packs-report.remainingBytes);
 const left=new Set(files(root).map(name=>name.slice(("inference/"+group+"/").length)));
 for(let index=1;index<=count;index++)expect(left.has(unique(index)),"record "+index).toBe(true);
 expect(left.has(unique(1,"pack"))).toBe(false);expect(left.has(unique(count,"pack"))).toBe(true);
 const tight=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:headers-3*7000-1,now});
 expect(tight.retiredEntries).toBe(4);expect(tight.remainingBytes).toBeLessThanOrEqual(headers-3*7000-1);
 const last=new Set(files(root).map(name=>name.slice(("inference/"+group+"/").length)));
 for(let index=1;index<=4;index++)expect(last.has(unique(index)),"oldest record "+index).toBe(false);for(let index=5;index<=count;index++)expect(last.has(unique(index)),"record "+index).toBe(true);
});

test("the shed units, the retired units and the remaining bytes of one group equal the independent Python model on 120 seeded groups",async()=>{
 const now=Math.floor(Date.now()/1000)*1000,cases:unknown[]=[],actual:unknown[]=[];let seed=29;const random=(n:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%n;};
 for(let index=0;index<120;index++){
  const group="selections/"+hex(index+500,64),names=new Set<string>(),rows:{name:string;bytes:number;ageMs:number}[]=[];
  for(let u=0;u<1+random(7);u++){const kind=random(4),base=index*32+u,age=random(3)?(1+random(40))*HOUR:random(4)*60000,members=kind===0?[record(base),pack(base,"pack"),pack(base,"idx")]:kind===1?[leaf(base,1)]:kind===2?[leaf(base,2),leaf(base,3)]:[record(base)];
   for(const name of members){if(names.has(name))continue;names.add(name);rows.push({name,bytes:1+random(900),ageMs:age+random(3)*1000});}}
  const targetBytes=random(4000),otherBytes=random(1500),root=agedImage(group,rows,now),report=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes,otherBytes,now});
  const left=new Set(files(root).map(name=>name.slice(("inference/"+group+"/").length))),unit=(name:string)=>scan.optionalEntryOfV1(name),lost=rows.filter(row=>unit(row.name)!==undefined&&!left.has(row.name)),keys=(list:readonly{name:string}[])=>[...new Set(list.map(row=>unit(row.name)!))].sort(),shed=keys(lost.filter(row=>scan.optionalAcceleratorV1(row.name))),retired=keys(lost.filter(row=>!scan.optionalAcceleratorV1(row.name)));
  cases.push({targetBytes,otherBytes,now,protectedMs:600000,leaves:rows.map(row=>({name:row.name,bytes:row.bytes,newest:now-row.ageMs}))});
  actual.push({shed,retired,remainingBytes:report.remainingBytes});rmSync(root,{recursive:true,force:true});
 }
 const file=join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"lru-entries-"+process.pid+".json");writeFileSync(file,JSON.stringify({cases}));
 try{const run=runToolSyncV1("python",["-I",oracle,file,"entries"],{encoding:"utf8",maxBuffer:1<<26});expect(run.status,run.stderr).toBe(0);expect(actual).toEqual(JSON.parse(run.stdout));}finally{rmSync(file,{force:true});}
},120000);

test("the record headers of the newest generation (or of its parent while the pointer is a quarantine) and every unit of a live builder are never retired, whichever pass runs",async()=>{
 const now=Date.now(),group="selections/"+"7".repeat(64),independent=(root:string)=>{const run=runToolSyncV1("python",["-I","-c","import hashlib,sys;print(hashlib.sha256(sys.argv[1].encode()).hexdigest()[:24])",root],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return String(run.stdout).trim();};
 const pinned="np/"+independent("pkg/pinned")+"-aaaaaaaaaaaa.json",loose="np/"+independent("pkg/loose")+"-aaaaaaaaaaaa.json",fresh="np/"+hex(77,24)+"-"+hex(77,12)+".json",pinnedOther="np/"+independent("pkg/pinned")+"-bbbbbbbbbbbb.json";
 const rows=[{name:pinned,bytes:900,ageMs:50*HOUR},{name:pinnedOther,bytes:900,ageMs:51*HOUR},{name:loose,bytes:900,ageMs:49*HOUR},{name:fresh,bytes:900,ageMs:3*HOUR}],root=agedImage(group,rows,now),generations=join(root,"generations"),digest="a".repeat(64);
 mkdirSync(join(generations,"m"),{recursive:true});mkdirSync(join(generations,"s"),{recursive:true});
 writeFileSync(join(generations,"m",digest+".json"),JSON.stringify({owners:{"@x/pinned":{root:"pkg/pinned"}}}));
 writeFileSync(join(generations,"current.json"),JSON.stringify({version:1,generation:9,manifest:null,parent:digest,reason:"closure-missing"}));
 const pins=scan.pinnedOptionalUnitsV1(root);expect([...pins.keys]).toEqual(["np/"+independent("pkg/pinned")]);expect(pins.sinceMs).toBeUndefined();
 const own=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:0,now});
 expect(own).toMatchObject({retiredEntries:2,protected:2});
 let left=files(root).filter(name=>name.startsWith("inference/")).map(name=>name.slice(("inference/"+group+"/").length));
 expect(left).toContain(pinned);expect(left).toContain(pinnedOther);expect(left).not.toContain(loose);expect(left).not.toContain(fresh);
 const groups=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),[],{count:0}),control(),{targetBytes:0,now});
 expect(groups).toMatchObject({retiredGroups:0,protected:1});
 expect(files(root).some(name=>name.endsWith(pinned))).toBe(true);
 writeFileSync(join(generations,"current.json"),JSON.stringify({version:1,generation:9,manifest:null,parent:null,reason:"closure-missing"}));
 const started=now-2*HOUR;
 writeFileSync(join(generations,"s","b".repeat(24)+".json"),JSON.stringify({state:"held",holder:{pid:process.pid,startedMs:started}}));
 writeFileSync(join(generations,"s","c".repeat(24)+".json"),JSON.stringify({state:"held",holder:{pid:2147483000,startedMs:now-90*HOUR}}));
 expect(scan.pinnedOptionalUnitsV1(root)).toEqual({keys:new Set(),sinceMs:started,groups:new Set(),graceGroups:new Set()});
 const live=agedImage(group,[{name:loose,bytes:900,ageMs:3*HOUR},{name:fresh,bytes:900,ageMs:HOUR},{name:record(5),bytes:900,ageMs:5*HOUR}],now);
 mkdirSync(join(live,"generations","s"),{recursive:true});writeFileSync(join(live,"generations","s","b".repeat(24)+".json"),JSON.stringify({state:"held",holder:{pid:process.pid,startedMs:now-2*HOUR}}));
 const cut=await scan.retireBuildGraphOptionalEntriesLruV1(live,group,control(),{targetBytes:0,now});
 expect(cut).toMatchObject({retiredEntries:2,protected:1});
 left=files(live).filter(name=>name.startsWith("inference/")).map(name=>name.slice(("inference/"+group+"/").length));
 expect(left).toContain(fresh);expect(left).not.toContain(loose);expect(left).not.toContain(record(5));
});

const ocPack=(index:number)=>"oc/"+index.toString(16).padStart(2,"0")+".pack";

test("a group whose owner checkpoint is pinned by a live pid keeps its oc packs through the group pass and the own-group pass, a dead pid pins nothing, and both equal the independent Python model",async()=>{
 const now=Date.now(),group="selections/"+"e".repeat(64),rows=[{name:record(1),bytes:100,ageMs:30*HOUR},{name:pack(1,"pack"),bytes:900,ageMs:30*HOUR},{name:ocPack(0),bytes:5000,ageMs:40*HOUR},{name:ocPack(1),bytes:3000,ageMs:35*HOUR}];
 const python=(mode:string,cases:unknown)=>{const file=join(realpathSync(tmpdir()),"lru-pin-"+process.pid+"-"+mode+".json");writeFileSync(file,JSON.stringify({cases}));try{const run=runToolSyncV1("python",["-I",oracle,file,mode],{encoding:"utf8",maxBuffer:1<<26});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);}finally{rmSync(file,{force:true});}};
 for(const pinned of [true,false]){
  const root=agedImage(group,rows,now),release=pinned?scan.pinInflightOptionalGroupV1(root,group):()=>undefined;
  try{
   expect(scan.pinnedOptionalUnitsV1(root).groups.has(group)).toBe(pinned);
   const leaves=rows.map(row=>({name:row.name,bytes:row.bytes,newest:now-row.ageMs}));
   const model=python("group",[{leaves,pinned}])[0];
   const report=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),[],{count:0}),control(),{targetBytes:0,now});
   const left=files(root).filter(name=>name.startsWith("inference/"+group+"/")).map(name=>name.slice(("inference/"+group+"/").length)).filter(name=>name.startsWith("oc/"));
   expect(left,"pinned="+pinned).toEqual(pinned?[ocPack(0),ocPack(1)]:[]);
   expect(report.retiredFiles).toBe(model.retiredFiles.length);
   expect(report.remainingBytes).toBe(model.remainingBytes);
  }finally{release();}
 }
 const entries=(pinned:boolean)=>{const leaves=rows.map(row=>({name:row.name,bytes:row.bytes,newest:now-row.ageMs}));return{leaves,otherBytes:0,targetBytes:0,now,protectedMs:3600000,pinned};};
 for(const pinned of [true,false]){
  const root=agedImage(group,rows,now),release=pinned?scan.pinInflightOptionalGroupV1(root,group):()=>undefined;
  try{
   const report=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:0,otherBytes:0,now}),model=python("entries",[entries(pinned)])[0];
   expect({shed:report.shedUnits,retired:report.retiredEntries,remaining:report.remainingBytes}).toEqual({shed:model.shed.length,retired:model.retired.length,remaining:model.remainingBytes});
   expect(files(root).some(name=>name.includes("/oc/")),"pinned="+pinned).toBe(pinned);
  }finally{release();}
 }
});

test("the own-group pass of a full group sheds the oldest pinned oc packs only as far as the target needs, so the newest packs stay and new checkpoints are not declined for ever",async()=>{
 const now=Date.now(),group="selections/"+"d".repeat(64),rows=[{name:ocPack(0),bytes:5000,ageMs:40*HOUR},{name:ocPack(1),bytes:3000,ageMs:35*HOUR},{name:ocPack(2),bytes:1000,ageMs:30*HOUR}],root=agedImage(group,rows,now),release=scan.pinInflightOptionalGroupV1(root,group);
 try{
  const held=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:4000,now});
  expect(held.retiredFiles).toBe(0);
  const shed=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:4000,now,shedCheckpoints:true});
  expect(shed).toMatchObject({shedUnits:1,remainingBytes:4000});
  expect(files(root).filter(name=>name.includes("/oc/")).map(name=>name.slice(name.indexOf("oc/")))).toEqual([ocPack(1),ocPack(2)]);
 }finally{release();}
});

test("a cache above its target after the strict round loses the oldest packs pinned only by the grace of a dead holder, while a live pin keeps its packs",async()=>{
 const now=Date.now(),dead="selections/"+"c".repeat(64),live="selections/"+"b".repeat(64),rows=[{name:ocPack(0),bytes:5000}],root=image([{group:dead,leaves:rows,ageMs:40*HOUR},{group:live,leaves:rows,ageMs:35*HOUR}],now),inflight=join(root,"inflight");
 mkdirSync(inflight,{recursive:true});
 writeFileSync(join(inflight,"a".repeat(24)+".999999.json"),JSON.stringify({version:1,group:dead,pid:2147483646,diedAt:now-HOUR}));
 const release=scan.pinInflightOptionalGroupV1(root,live);
 try{
  const pins=scan.pinnedOptionalUnitsV1(root,undefined,now);
  expect([...pins.graceGroups]).toEqual([dead]);expect(pins.groups.has(live)).toBe(true);
  const report=await scan.retireBuildGraphOptionalGroupsLruV1(root,leasePort(new Set(),[],{count:0}),control(),{targetBytes:0,now});
  expect(report).toMatchObject({retiredFiles:1,retiredGroups:1,remainingBytes:5000});
  const left=files(root).filter(name=>name.includes("/oc/"));
  expect(left.some(name=>name.includes(live))).toBe(true);expect(left.some(name=>name.includes(dead))).toBe(false);
 }finally{release();}
});

test("a pin outlives its dead holder by the declared grace only, so a retry resumes from the checkpoints of a worker the memory guard stopped",()=>{
 expect(scan.OPTIONAL_PIN_GRACE_MILLISECONDS_V1).toBe(deadPinCases.graceMilliseconds);
 for(const row of deadPinCases.cases){
  const root=mkdtempSync(join(realpathSync(tmpdir()),"lru-dead-pin-")),group="selections/"+"f".repeat(64),base=1800000000000;roots.push(root);
  const release=scan.pinInflightOptionalGroupV1(root,group,row.holderAlive?process.pid:2147483000);
  const seen=row.readsAtMs.map(at=>scan.pinnedOptionalUnitsV1(root,undefined,base+at).groups.has(group));
  expect(seen,row.name).toEqual(row.pinned);
  expect(readdirSync(join(root,"inflight")).length>0,row.name).toBe((row.pinned.at(-1)) as never);
  release();
 }
 const root=mkdtempSync(join(realpathSync(tmpdir()),"lru-pin-release-")),group="selections/"+"f".repeat(64);roots.push(root);
 scan.pinInflightOptionalGroupV1(root,group)();
 expect(scan.pinnedOptionalUnitsV1(root).groups.has(group)).toBe(false);
});

test("a held selected graph retains its checkpoints before the reader publishes its pin",async()=>{
 const now=Date.now(),group="selections/"+"9".repeat(64),rows=[
  {name:ocPack(0),bytes:100,ageMs:40*HOUR},{name:ocPack(1),bytes:45,ageMs:35*HOUR},
  {name:record(1),bytes:29,ageMs:30*HOUR},{name:pack(1,"pack"),bytes:12,ageMs:30*HOUR}];
 for(const row of openingCheckpointCases){
  const root=agedImage(group,rows,now);
  expect(scan.pinnedOptionalUnitsV1(root).groups.has(group)).toBe(false);
  const pins=scan.pinnedOptionalUnitsV1(root,row.held?group:undefined);
  const result=await scan.retireBuildGraphOptionalEntriesLruV1(root,group,control(),{targetBytes:0,now,pins});
  const retained=files(root).filter(name=>name.startsWith("inference/"+group+"/oc/")).map(name=>name.slice(("inference/"+group+"/").length));
  const leaves=rows.map(({name,bytes,ageMs})=>({name,bytes,newest:now-ageMs}));
  const request=join(root,"oracle.json");
  writeFileSync(request,JSON.stringify({cases:[{leaves,otherBytes:0,targetBytes:0,now,protectedMs:3600000,pinned:row.held}]}));
  const reference=runToolSyncV1("python",["-I",oracle,request,"entries"],{encoding:"utf8"});
  expect(reference.status,reference.stderr).toBe(0);
  expect(JSON.parse(reference.stdout)[0].remainingBytes).toBe(row.remaining);
  expect(result.remainingBytes).toBe(row.remaining);
  expect(result.retiredFiles).toBe(rows.length-row.expected.length);
  expect(retained).toEqual(row.expected);
 }
});
