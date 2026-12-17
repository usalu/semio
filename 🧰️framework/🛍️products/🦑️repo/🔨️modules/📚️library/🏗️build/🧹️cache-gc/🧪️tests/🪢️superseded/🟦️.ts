import {afterAll,beforeAll,expect,test} from "bun:test";
import {runToolSyncV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🟦️.ts";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cacheLedgerV1,planCacheCollectionV1,readCacheLedgerV1,readCacheSupersedeManifestV1,type CacheTargetV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {cacheRunnerPortsV1,collectCacheV1} from "../../🏃️runner/🟦️.ts";

const corpus=JSON.parse(readFileSync(join(import.meta.dir,"🔣️.json"),"utf8")) as any,HOUR=3600000,DAY=24*HOUR,purpose={en:"p",de:"q"};
const model=((): any=>{const run=runToolSyncV1("python",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8",maxBuffer:1<<26});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);})();
const partitions={alpha:{directory:".cache/b/a",capacityBytes:1<<30,maximumLogicalBytes:1<<30}};
const document=():any=>({
 version:1,
 roots:{repository:{directory:"r/cache",maximumBytes:1<<30,undeclaredUnusedAgeMs:14*DAY,undeclaredQuietMs:HOUR,ignored:[]},native:{directory:".cache",maximumBytes:1<<20,undeclaredUnusedAgeMs:7*DAY,undeclaredQuietMs:HOUR,ignored:[]},rust:{directory:".r",maximumBytes:0,undeclaredUnusedAgeMs:1000,undeclaredQuietMs:0,ignored:[]}},
 areas:[
  {id:"alpha",root:"native",kind:"partition",directory:"b/a",partition:"alpha",managed:{owner:"image"},recreate:"derived",writers:["w"],purpose},
  {id:"builds",root:"native",kind:"nested",directory:"components",partition:"alpha",budget:{bytes:1<<20},collect:{unusedAgeMs:7*DAY,quietMs:2*HOUR,custody:"quiet",units:"^[A-Za-z0-9]{7}$",supersede:{manifest:corpus.manifest}},writers:["w"],purpose}
 ],
 retirements:[]
});
const rows=(plan:{kept:readonly {name:string;reason:string}[]})=>plan.kept.map(entry=>({name:entry.name,reason:entry.reason})).sort((a,b)=>a.name<b.name?-1:1);
let workspace="";
beforeAll(()=>{workspace=mkdtempSync(join(tmpdir(),"cgc-superseded-"));});
afterAll(()=>{rmSync(workspace,{recursive:true,force:true});});

test("a collection removes every older build of a set at once, whatever its age, exactly as the independent Python model does",()=>{
 corpus.plans.forEach((row:any,at:number)=>{
  const[plan]=planCacheCollectionV1([row.target as CacheTargetV1],row.nowMs),removed=plan!.removals.map(entry=>entry.name).sort();
  expect(removed,row.name).toEqual(row.removed);
  expect(rows(plan!),row.name).toEqual(row.kept);
  expect({removed,kept:rows(plan!)},row.name).toEqual(model.plans[at]);
  for(const entry of plan!.removals)if(row.target.units.find((unit:any)=>unit.name===entry.name)?.family!==undefined&&entry.reason!=="age")expect(entry.reason,row.name).toBe("superseded");
 });
});

test("a build marker names a set and a start, and every other text names none, exactly as the Python model reads it",()=>{
 corpus.manifests.forEach((row:any,at:number)=>{
  const read=readCacheSupersedeManifestV1(row.text);
  expect(read===null?null:read.family,row.name).toBe(row.family);
  if(row.startedMs!==undefined)expect(read!.startedMs,row.name).toBe(row.startedMs);
  expect(model.manifests[at]===null?null:model.manifests[at].family,row.name).toBe(row.family);
 });
});

test("the ledger refuses a superseding area that cannot name a build marker and the authored component builds supersede by the marker the writer names",()=>{
 expect(()=>readCacheLedgerV1(document(),partitions)).not.toThrow();
 const refused:Array<[string,(value:any)=>void]>=[
  ["an empty marker",value=>{value.areas[1].collect.supersede.manifest="";}],
  ["a marker path",value=>{value.areas[1].collect.supersede.manifest="a/b.json";}],
  ["a pid area",value=>{value.areas[1].collect.custody="pid";value.areas[1].collect.units="^(?<pid>[0-9]+)$";}],
  ["a lease area",value=>{value.areas[1].collect.custody="lease";value.areas[1].collect.lease="x";}]
 ];
 for(const[name,mutate]of refused){const value=document();mutate(value);expect(()=>readCacheLedgerV1(value,partitions),name).toThrow();}
 expect(cacheLedgerV1().areas.find(area=>area.id==="component-builds")!.collect?.supersede).toEqual({manifest:corpus.manifest});
});

test("collecting a real directory keeps the newest build of each set and removes the older ones with their bytes",async()=>{
 const now=Date.now(),ledger=readCacheLedgerV1(document(),partitions),ports=cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>now,progress:async()=>{},exclusive:async()=>({release:()=>{}}),alive:()=>false}),output={write:(_line:string)=>{},language:"en" as const};
 for(const[at,row]of corpus.scenarios.entries()){
  const root=join(workspace,"s"+at),base=join(root,".cache/b/a/m/components");mkdirSync(base,{recursive:true});
  for(const unit of row.units){
   const directory=join(base,unit.name),payload=join(directory,"payload.bin"),files=[payload];mkdirSync(directory,{recursive:true});writeFileSync(payload,"x".repeat(1000));
   if(unit.set!==null){const marker=join(directory,corpus.manifest);writeFileSync(marker,JSON.stringify({version:1,set:unit.set,startedMs:now-unit.startedAgoMs}));files.push(marker);}
   for(const file of files){const time=(now-unit.ageMs)/1000;utimesSync(file,time,time);}
  }
  const names=row.units.map((unit:any)=>unit.name).sort(),dry=await collectCacheV1(root,ledger,{dryRun:true,only:new Set(["builds"])},ports,output,partitions);
  expect(readdirSync(base).sort()).toEqual(names);
  expect(dry.removed.map(entry=>entry.name).sort(),row.name).toEqual(row.removed);
  const real=await collectCacheV1(root,ledger,{dryRun:false,only:new Set(["builds"])},ports,output,partitions);
  expect(real.failed).toEqual([]);
  expect(real.removed.map(entry=>entry.name).sort(),row.name).toEqual(row.removed);
  expect(readdirSync(base).sort(),row.name).toEqual(names.filter((name:string)=>!row.removed.includes(name)));
  expect(model.scenarios[at],row.name).toEqual(row.removed);
 }
});
