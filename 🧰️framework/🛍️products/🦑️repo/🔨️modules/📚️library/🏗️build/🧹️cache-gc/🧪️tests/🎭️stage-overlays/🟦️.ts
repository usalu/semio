/** 🛡️ Contract: the idle `repo stage` overlays of the overlay volume are declared in the cache ledger (a budget, a status row) and `repo cache gc` collects them by age, budget and pressure, never while the writer lock of one is held and never a sibling before its overlay.
 * @see ../../../🚉️land/🎭️stage-run/🧹️retention/🟦️.ts */
import {afterEach,beforeEach,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import policy from "../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};
import {cacheLedgerV1,readCacheLedgerV1,type CacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {cacheRunnerPortsV1,cacheSnapshotHolderV1,collectCacheV1,reportCacheLedgerV1} from "../../🏃️runner/🟦️.ts";
import {stageOverlayLockV1} from "../../../🚉️land/🎭️stage-run/🟦️.ts";
import {stageOverlayPartsV1} from "../../../🚉️land/🎭️stage-run/🧹️retention/🟦️.ts";
import watermark from "../../../🌡️host-capacity/🧹️disk-watermark/🔣️.json" with {type:"json"};

const HOUR=3600000,now=Date.now();
let workspace="";
const mutated=(budget?:number):CacheLedgerV1=>{
 const value=structuredClone(policy) as any;
 value.roots.overlays.directory="ov";value.roots.host.directory="hl";
 for(const area of value.areas)if(area.id==="stage-overlays"&&budget!==undefined)area.budget.bytes=budget;
 return readCacheLedgerV1(value);
};
const base=(name:string="3f08"):string=>join(workspace,"ov",name);
function overlay(stem:string,ageMs:number,bytes:number=1000,siblings:readonly string[]=[".lock",".sync.json",".real"],parent:string=base()):void{
 const time=(now-ageMs)/1000,touch=(path:string)=>utimesSync(path,time,time);
 mkdirSync(join(parent,stem),{recursive:true});writeFileSync(join(parent,stem,"payload"),"x".repeat(bytes));touch(join(parent,stem,"payload"));touch(join(parent,stem));
 for(const suffix of siblings){const path=join(parent,stem+suffix);if(suffix===".real"){mkdirSync(path,{recursive:true});writeFileSync(join(path,"file"),"y");touch(join(path,"file"));}else writeFileSync(path,suffix===".lock"?"":"{}");touch(path);}
}
const ports=()=>cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>now,progress:async()=>{},exclusive:async()=>({release:()=>{}}),alive:()=>false});
const collect=(ledger:CacheLedgerV1,request:Partial<Parameters<typeof collectCacheV1>[2]>={})=>collectCacheV1(workspace,ledger,{dryRun:false,only:new Set(["stage-overlays"]),...request},ports(),{write:()=>{},language:"en"});
const names=(parent:string=base()):readonly string[]=>readdirSync(parent).sort();

beforeEach(()=>{workspace=mkdtempSync(join(tmpdir(),"cgc-stage-"));mkdirSync(base(),{recursive:true});});
afterEach(()=>{rmSync(workspace,{recursive:true,force:true});});

test("the ledger declares the stage overlays of the overlay volume and of the host folder with a budget, an age, a quiet time and the lock guard",()=>{
 const ledger=cacheLedgerV1();
 for(const [id,root] of [["stage-overlays","overlays"],["stage-overlays-host","host"]] as const){
  const area=ledger.areas.find(row=>row.id===id)!;
  expect([area.root,area.kind,area.collect?.guard,area.collect?.depth,area.collect?.custody]).toEqual([root,"tree","stage",2,"quiet"]);
  expect(area.budget).toEqual({bytes:expect.any(Number)} as never);
  expect(area.collect!.unusedAgeMs).toBeLessThanOrEqual(24*HOUR);
  const units=new RegExp(area.collect!.units!,"u");
  for(const name of ["3f08/st-agent-0a1b2c","3f08/st-agent-0a1b2c.lock","3f08/st-agent-0a1b2c.sync.json","3f08/st-agent-0a1b2c.sync.json.77","3f08/st-agent-0a1b2c.real"])expect(units.test(name),name).toBe(true);
  for(const name of ["3f08/s","3f08/c","3f08/warm-0","3f08/warm-0.sync.json","3f08.checkout","3f08/st-agent-0a1b2c.tmp","3f08/.retire-st-agent-0a1b2c-1-ab","3f08/s/st-agent-0a1b2c"])expect(units.test(name),name).toBe(false);
  for(const name of ["st-agent-0a1b2c","st-agent-0a1b2c.lock","st-agent-0a1b2c.sync.json","st-agent-0a1b2c.sync.json.77","st-agent-0a1b2c.real"])expect(stageOverlayPartsV1(name),name).toBeDefined();
 }
 expect(ledger.roots.overlays.directory).toBe("~/.lv/o");
});

test("the warden collects the stage overlays at the soft and the inode level and by name at every level, and the hard level takes every area",()=>{
 expect(watermark.levels.soft.areas).toEqual(expect.arrayContaining(["stage-overlays","stage-overlays-host"]));
 expect(watermark.inodes.areas).toEqual(expect.arrayContaining(["stage-overlays","stage-overlays-host"]));
 expect(watermark.levels.hard.areas).toEqual([]);
});

test("status counts only the overlays against the budget, not the lanes and the cut store beside them",async()=>{
 overlay("st-agent-0a1b2c",HOUR,3000);
 for(const sibling of ["s","c","warm-0"]){mkdirSync(join(base(),sibling));writeFileSync(join(base(),sibling,"big"),"z".repeat(50000));}
 const report=await reportCacheLedgerV1(workspace,mutated(),ports(),undefined,new Set(["stage-overlays"]),{deep:true});
 const row=report.areas.find(area=>area.id==="stage-overlays")!;
 expect(row.root).toBe("overlays");expect(row.present).toBe(true);
 expect(row.usedBytes).toBeGreaterThanOrEqual(3000);expect(row.usedBytes).toBeLessThan(40000);expect(row.budgetBytes).toBe(12884901888);
 expect(report.roots.map(root=>root.id)).toContain("overlays");
});

test("an idle overlay goes with its lock, manifest and set-aside folder while a held one, a fresh one and the lanes beside them stay",async()=>{
 overlay("st-agent-aaaaaa",48*HOUR);
 overlay("st-agent-bbbbbb",48*HOUR);
 overlay("st-agent-cccccc",60000);
 overlay("st-agent-dddddd",48*HOUR,1000,[".sync.json.99"]);
 for(const lane of ["s","c","warm-0"]){mkdirSync(join(base(),lane));const old=(now-72*HOUR)/1000;utimesSync(join(base(),lane),old,old);}
 const release=stageOverlayLockV1(join(base(),"st-agent-bbbbbb"));
 try{
  const plan=await collect(mutated(),{dryRun:true});
  expect(plan.removed.map(row=>row.name).sort()).toEqual(["3f08/st-agent-aaaaaa","3f08/st-agent-aaaaaa.lock","3f08/st-agent-aaaaaa.real","3f08/st-agent-aaaaaa.sync.json","3f08/st-agent-dddddd","3f08/st-agent-dddddd.sync.json.99"]);
  const result=await collect(mutated());
  expect(result.failed).toEqual([]);
  expect(names()).toEqual(["c","s","st-agent-bbbbbb","st-agent-bbbbbb.lock","st-agent-bbbbbb.real","st-agent-bbbbbb.sync.json","st-agent-cccccc","st-agent-cccccc.lock","st-agent-cccccc.real","st-agent-cccccc.sync.json","warm-0"]);
 }finally{release();}
 const after=await collect(mutated());
 expect(after.failed).toEqual([]);
 expect(names().filter(name=>name.startsWith("st-agent-bbbbbb"))).toEqual([]);
 expect(existsSync(join(base(),"st-agent-cccccc"))).toBe(true);
});

test("a lock file that is old but taken by a live run keeps every part of its overlay however long the files were quiet",async()=>{
 overlay("st-agent-eeeeee",96*HOUR,1000,[".lock",".sync.json"]);
 const release=stageOverlayLockV1(join(base(),"st-agent-eeeeee"));
 try{
  const result=await collect(mutated(),{reclaimBytes:1<<30});
  expect(result.removed).toEqual([]);
  expect(result.kept).toBeGreaterThan(0);
  expect(names()).toEqual(["st-agent-eeeeee","st-agent-eeeeee.lock","st-agent-eeeeee.sync.json"]);
 }finally{release();}
});

test("above its budget the oldest overlays go first, young ones included, and the held one stays",async()=>{
 overlay("st-agent-111111",10*HOUR,4000,[".lock"]);
 overlay("st-agent-222222",8*HOUR,4000,[".lock"]);
 overlay("st-agent-333333",6*HOUR,4000,[".lock"]);
 overlay("st-agent-444444",4*HOUR,4000,[".lock"]);
 const release=stageOverlayLockV1(join(base(),"st-agent-111111"));
 try{
  const result=await collect(mutated(10000));
  expect(result.removed.filter(row=>row.reason==="budget"&&!row.name.endsWith(".lock")).map(row=>row.name)).toEqual(["3f08/st-agent-222222","3f08/st-agent-333333"]);
  expect(names().filter(name=>!name.endsWith(".lock"))).toEqual(["st-agent-111111","st-agent-444444"]);
 }finally{release();}
});

test("disk pressure and inode pressure reclaim idle overlays oldest first and the most files first, never a held one",async()=>{
 overlay("st-agent-555555",3*HOUR,5000,[".lock"]);
 overlay("st-agent-666666",2*HOUR,5000,[".lock"]);
 for(let index=0;index<40;index++){writeFileSync(join(base(),"st-agent-666666","f"+index),"");const time=(now-2*HOUR)/1000;utimesSync(join(base(),"st-agent-666666","f"+index),time,time);}
 overlay("st-agent-777777",1*HOUR,5000,[".lock"]);
 const release=stageOverlayLockV1(join(base(),"st-agent-555555"));
 try{
  const bytes=await collect(mutated(),{dryRun:true,reclaimBytes:5000});
  expect(bytes.removed.map(row=>row.name)).toEqual(["3f08/st-agent-666666"]);
  const files=await collect(mutated(),{dryRun:true,reclaimFiles:30});
  expect(files.removed.map(row=>row.name)).toEqual(["3f08/st-agent-666666"]);
 }finally{release();}
});

test("the same overlays below the host folder are collected by their own area",async()=>{
 overlay("st-agent-888888",48*HOUR,1000,[".lock"],join(workspace,"hl","3f08"));
 const result=await collectCacheV1(workspace,mutated(),{dryRun:false,only:new Set(["stage-overlays-host"])},ports(),{write:()=>{},language:"en"});
 expect(result.failed).toEqual([]);
 expect(readdirSync(join(workspace,"hl","3f08"))).toEqual([]);
});

test("a checkout folder that holds a running stage overlay is held for the snapshot collector too, and is free once the run ends",async()=>{
 overlay("st-agent-999999",48*HOUR,1000,[".lock"]);
 const unit=base(),holder=()=>cacheSnapshotHolderV1(unit,{alive:()=>false,mountPoints:async()=>[],platform:process.platform},true);
 expect(await holder()).toBeUndefined();
 const release=stageOverlayLockV1(join(unit,"st-agent-999999"));
 try{expect(await holder()).toBe("lock:st-agent-999999");}finally{release();}
 expect(await holder()).toBeUndefined();
});
