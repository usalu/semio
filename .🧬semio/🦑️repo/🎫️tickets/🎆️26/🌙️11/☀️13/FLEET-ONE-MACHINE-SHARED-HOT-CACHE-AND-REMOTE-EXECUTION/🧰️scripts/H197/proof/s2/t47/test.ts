import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import quota from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import policy from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json" with {type:"json"};
import ledgerSchema from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🧬️schema/🔣️.json" with {type:"json"};
import cachingPolicy from "../m50.json" with {type:"json"};
import unitCacheSchema from "../m69.json" with {type:"json"};
import {cacheAreaBudgetBytesV1,cacheNeedRequiredBytesV1,cachePartitionNeedsV1,readCacheLedgerV1,type CacheNeedV1} from "../m46.ts";
import budgetFile from "../m32.json" with {type:"json"};
const budgetPolicy={partitions:cachePartitionNeedsV1()};
import {readImageEnvelopeV1} from "../m148.ts";
import sweepSchema from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/♻️retirement/🧬️schema/🔣️json/🟦️.ts";
import metadataSchema from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/📦️metadata/🧬️schema/🔣️json/🟦️.ts";
import authoritySchema from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🧬️schema/📜️ticket/🔣️json/🟦️.ts";

const clone=<T>(value:T):T=>JSON.parse(JSON.stringify(value)),ledger=readCacheLedgerV1(policy),GIB=1024**3,unitCachePolicy=unitCacheSchema.definitions.Policy.const;

test("the need basis of every partition is its floor or need, the explicit nested budgets with the image overhead and the soft reclaim threshold, or the measured need with headroom, whichever is largest, aligned up (independent SQLite derivation from the raw ledger policy)",()=>{
 const database=new Database(":memory:"),basis=cachePartitionNeedsV1(),overhead=ledgerSchema.$defs.runtime.const.imageOverheadBytes,declared=budgetFile.partitions as Record<string,{needBytes?:Record<string,number>;logicalSlackBytes:number}>,elastic=budgetFile.elastic as Record<string,{floorBytes:number;needBytes:number}>;
 try{
  const nested=database.query("SELECT json_extract(a.value,'$.partition') AS id,SUM(CASE WHEN json_extract(a.value,'$.kind')='nested' THEN COALESCE(json_extract(a.value,'$.budget.bytes'),0) ELSE 0 END) AS explicit,MAX(COALESCE(json_extract(a.value,'$.reclaim.softAvailableBytes'),0)) AS soft,SUM(CASE WHEN json_extract(a.value,'$.kind')='nested' THEN COALESCE(json_extract(a.value,'$.budget.basisPoints'),0) ELSE 0 END) AS shares FROM json_each(?1,'$.areas') a WHERE json_extract(a.value,'$.partition') IS NOT NULL GROUP BY 1").all(JSON.stringify(policy)) as {id:string;explicit:number;soft:number;shares:number}[];
  const required=Object.fromEntries(ledger.needs!.map(row=>[row.partition,cacheNeedRequiredBytesV1(ledger,row)]));
  expect(Object.keys(basis).sort()).toEqual(Object.keys(declared).sort());
  for(const id of Object.keys(basis)){
   const row=nested.find(entry=>entry.id===id)??{explicit:0,soft:0,shares:0},rule=elastic[id],floor=rule?Math.max(rule.floorBytes,rule.needBytes):Math.max(0,...Object.values(declared[id]!.needBytes??{}));
   const sql=database.query("SELECT ((MAX(?1,(?2*10000-?3*?4+(10000-?3)-1)/(10000-?3),?5)+1048575)/1048576)*1048576 AS bytes").get(floor,(row.explicit>0||row.shares>0?row.explicit+2097152:0)+(row.soft>0?overhead+row.soft:0),row.shares,declared[id]!.logicalSlackBytes,required[id]??0) as {bytes:number};
   expect(basis[id]!.capacityBytes,id).toBe(sql.bytes);
   expect(basis[id]!.maximumLogicalBytes,id).toBe(sql.bytes-declared[id]!.logicalSlackBytes);
   expect((declared[id] as Record<string,unknown>).capacityBytes,id).toBeUndefined();
  }
 }finally{database.close();}
 expect(()=>readCacheLedgerV1(policy)).not.toThrow();
 expect(readCacheLedgerV1(policy,basis)).toBeDefined();
});

test("the graph partition is declared large enough for its measured need, derived from the caps of its parts",()=>{
 const need=ledger.needs!.find(row=>row.partition==="graph")!,required=cacheNeedRequiredBytesV1(ledger,need);
 const caps=need.components.map(part=>part.area?cacheAreaBudgetBytesV1(ledger,ledger.areas.find(area=>area.id===part.area)!)!:part.bytes!);
 const database=new Database(":memory:");
 try{
  const row=database.query("SELECT CAST((?1+0.0)*(100+?2)/100 + 0.999999 AS INTEGER)+?3 AS bytes").get(caps.reduce((sum,value)=>sum+value,0),need.headroomPercent,need.floorBytes) as {bytes:number};
  expect(required).toBe(row.bytes);
 }finally{database.close();}
 expect(budgetPolicy.partitions.graph.capacityBytes).toBeGreaterThanOrEqual(required);
 for(const part of need.components)expect(part.measuredBytes).toBeLessThanOrEqual(part.area?cacheAreaBudgetBytesV1(ledger,ledger.areas.find(area=>area.id===part.area)!)!:part.bytes!);
 expect(need.floorBytes).toBe(quota.definitions.OptionalQuota.definitions.DefaultPolicy.const.minimumAvailableBytes);
 const reclaim=ledger.areas.find(area=>area.id==="graph-inference")!.reclaim!;
 expect(reclaim.softAvailableBytes).toBeGreaterThan(need.floorBytes);
 expect(budgetPolicy.partitions.graph.maximumLogicalBytes).toBe(budgetPolicy.partitions.graph.capacityBytes-1048576);
 expect(ledger.areas.find(area=>area.id==="graph")!.recreate).toBe("derived");
});

test("a partition smaller than its measured need, a bad reclaim and a bad recreate declaration are refused",()=>{
 const small:any=clone(budgetPolicy.partitions);small.graph.capacityBytes=4*GIB;small.graph.maximumLogicalBytes=4*GIB-1048576;
 expect(()=>readCacheLedgerV1(policy,small)).toThrow("Closed cache ledger required");
 const unreclaimed:any=clone(policy);delete unreclaimed.areas.find((row:any)=>row.id==="graph-inference").reclaim;
 expect(()=>readCacheLedgerV1(unreclaimed,small)).toThrow("smaller than its measured need");
 expect(()=>readCacheLedgerV1(unreclaimed)).not.toThrow();
 const mutations:Array<[string,(document:any)=>void]>=[
  ["soft not below target",document=>{const area=document.areas.find((row:any)=>row.id==="graph-inference");area.reclaim.softAvailableBytes=area.reclaim.targetAvailableBytes;}],
  ["target beyond the headroom schema",document=>{document.areas.find((row:any)=>row.id==="graph-inference").reclaim.targetAvailableBytes=3*GIB;}],
  ["soft above what the caps leave free",document=>{const area=document.areas.find((row:any)=>row.id==="graph-inference");area.reclaim.softAvailableBytes=2*GIB+1;area.reclaim.targetAvailableBytes=2*GIB+2;document.areas.find((row:any)=>row.id==="graph-closures").budget={bytes:3*GIB};}],
  ["reclaim on a tree",document=>{const area=document.areas.find((row:any)=>row.id==="go");area.reclaim={softAvailableBytes:1,targetAvailableBytes:2};}],
  ["recreate on a nested area",document=>{document.areas.find((row:any)=>row.id==="graph-inference").recreate="derived";}],
  ["need for an unknown partition",document=>{document.needs[0].partition="nowhere";}],
  ["need for an unknown area",document=>{document.needs[0].components[0].area="nowhere";}],
  ["unknown recreate mode",document=>{document.areas.find((row:any)=>row.id==="graph").recreate="always";}]
 ];
 for(const[name,mutate]of mutations){const document=clone(policy);mutate(document);expect(()=>readCacheLedgerV1(document),name).toThrow();}
});

test("the Bazel workspaces reclaim rule may aim beyond the graph headroom schema, but never leave less free space than its soft threshold or stand on the wrong partition",()=>{
 const rule=policy.areas.find(row=>row.id==="bazel-workspaces")?.reclaim;if(!rule)throw Error("The Bazel workspaces area declares a reclaim rule");
 expect(rule.targetAvailableBytes).toBeGreaterThan(2684354560);expect(()=>readCacheLedgerV1(policy)).not.toThrow();
 const beyond:any=clone(policy);beyond.areas.find((row:any)=>row.id==="bazel-workspaces").reclaim.softAvailableBytes=22*GIB;beyond.areas.find((row:any)=>row.id==="bazel-workspaces").reclaim.targetAvailableBytes=23*GIB;
 expect(()=>readCacheLedgerV1(beyond)).toThrow();
 const inverted:any=clone(policy);Object.assign(inverted.areas.find((row:any)=>row.id==="bazel-workspaces").reclaim,{softAvailableBytes:rule.targetAvailableBytes,targetAvailableBytes:rule.softAvailableBytes});
 expect(()=>readCacheLedgerV1(inverted)).toThrow();
});

test("the shares of a partition leave its reclaiming area at least the soft free space on the authored capacity, so a sibling added without taking a share from the others is refused",()=>{
 const rule=policy.areas.find(row=>row.id==="bazel-workspaces")!,partition=budgetPolicy.partitions.products,nested=policy.areas.filter(row=>row.kind==="nested"&&row.partition==="products");
 const shares=nested.reduce((sum,row)=>sum+((row.budget as {basisPoints?:number}).basisPoints??0),0),explicit=nested.reduce((sum,row)=>sum+((row.budget as {bytes?:number}).bytes??0),0);
 const room=partition.capacityBytes-ledgerSchema.$defs.runtime.const.imageOverheadBytes-explicit-Math.floor(partition.maximumLogicalBytes*shares/10000);
 expect(room).toBeGreaterThanOrEqual(rule.reclaim!.softAvailableBytes);expect(shares).toBeLessThan(10000);
 const grown:any=clone(policy);grown.areas.find((row:any)=>row.id==="semio-actions").budget={basisPoints:2700};
 expect(()=>readCacheLedgerV1(grown)).toThrow("soft reclaim threshold of bazel-workspaces");
});

test("the envelope an image was born with is read from its image.json, and nothing else counts",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"cgn-"));
 try{
  expect(await readImageEnvelopeV1(directory)).toBeNull();
  writeFileSync(join(directory,"image.json"),JSON.stringify({version:1,maximumPhysicalBytes:4294967296}));
  expect(await readImageEnvelopeV1(directory)).toBe(4294967296);
  writeFileSync(join(directory,"image.json"),JSON.stringify({maximumPhysicalBytes:"4"}));
  expect(await readImageEnvelopeV1(directory)).toBeNull();
  writeFileSync(join(directory,"image.json"),"not json");
  expect(await readImageEnvelopeV1(directory)).toBeNull();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the measured need is a closed document in the schema",()=>{
 const need:CacheNeedV1={partition:"graph",measuredOn:"2026-10-21",headroomPercent:0,floorBytes:0,components:[{id:"x",bytes:10,measuredBytes:1}]};
 expect(cacheNeedRequiredBytesV1(ledger,need)).toBe(10);
 expect(cacheNeedRequiredBytesV1(ledger,{...need,headroomPercent:25,floorBytes:5})).toBe(18);
});

test("the rust partition is declared large enough for its measured need: caps of its parts, headroom, and the one compile that must always fit",async()=>{
 const need=ledger.needs!.find(row=>row.partition==="rust")!,required=cacheNeedRequiredBytesV1(ledger,need),rust=budgetPolicy.partitions.rust;
 const caps=need.components.map(part=>part.area?cacheAreaBudgetBytesV1(ledger,ledger.areas.find(area=>area.id===part.area)!)!:part.bytes!);
 const database=new Database(":memory:");
 try{
  const row=database.query("SELECT CAST((?1+0.0)*(100+?2)/100 + 0.999999 AS INTEGER)+?3 AS bytes").get(caps.reduce((sum,value)=>sum+value,0),need.headroomPercent,need.floorBytes) as {bytes:number};
  expect(required).toBe(row.bytes);
  const fit=database.query("SELECT ?1>=?2 AS fits,?1-?2 AS slack,?4+?5 AS logical,?6 AS declared").get(rust.capacityBytes,required,GIB,rust.maximumLogicalBytes,1048576,rust.capacityBytes) as {fits:number;slack:number;logical:number;declared:number};
  expect(fit).toEqual({fits:1,slack:rust.capacityBytes-required,logical:rust.capacityBytes,declared:rust.capacityBytes});
 }finally{database.close();}
 for(const part of need.components)expect(part.measuredBytes,part.id).toBeLessThanOrEqual(part.area?cacheAreaBudgetBytesV1(ledger,ledger.areas.find(area=>area.id===part.area)!)!:part.bytes!);
 const strict=cachingPolicy.storage.strictStorage;
 expect((strict as Record<string,unknown>).capacityBytes).toBeUndefined();expect((strict as Record<string,unknown>).filesystemBytes).toBeUndefined();
 expect(need.floorBytes).toBe(strict.maximumWorkspaceBytes);
 expect(need.components.find(part=>part.id==="compiler-workspaces")!.bytes).toBe(2*strict.maximumWorkspaceBytes);
 expect((budgetPolicy as Record<string,unknown>).maximumBytes).toBeUndefined();
});

test("the unit cache keeps its collection shares, one compile of room above the high-water mark and the carried content inside the rust partition's declared areas",()=>{
 const gc=unitCachePolicy.gc,strict={...cachingPolicy.storage.strictStorage,capacityBytes:budgetPolicy.partitions.rust.capacityBytes,filesystemBytes:budgetPolicy.partitions.rust.capacityBytes-1048576},budget=strict.capacityBytes-strict.maximumWorkspaceBytes,unit=ledger.areas.find(area=>area.id==="unit-cache")!;
 expect(Math.floor(budget*gc.laneShare)+GIB).toBeLessThanOrEqual(cacheAreaBudgetBytesV1(ledger,unit)!);
 expect(strict.filesystemBytes*(1-gc.highWaterShare)).toBeGreaterThanOrEqual(strict.maximumWorkspaceBytes);
 expect(strict.filesystemBytes*(1-gc.lowWaterShare)).toBeGreaterThan(strict.filesystemBytes*(1-gc.highWaterShare));
 const rust=ledger.areas.find(area=>area.id==="rust")!;
 expect(rust.recreate).toBe("carried");expect(rust.carry).toEqual(["cargo/home","u/o","u/e","u/a"]);
 for(const path of rust.carry!)expect(ledger.areas.some(area=>area.kind==="nested"&&area.partition==="rust"&&path.startsWith(area.directory+"/")||area.directory===path),path).toBe(true);
 const mutations:Array<[string,(document:any)=>void]>=[
  ["carry without carried",document=>{delete document.areas.find((row:any)=>row.id==="rust").recreate;}],
  ["carried without carry",document=>{delete document.areas.find((row:any)=>row.id==="rust").carry;}],
  ["carry outside every nested area",document=>{document.areas.find((row:any)=>row.id==="rust").carry=["somewhere/else"];}],
  ["carry that climbs",document=>{document.areas.find((row:any)=>row.id==="rust").carry=["u/../x"];}],
  ["reclaim share with soft at target",document=>{document.areas.find((row:any)=>row.id==="cargo-store").reclaimShare.softBasisPoints=2500;}],
  ["reclaim share with floors reversed",document=>{document.areas.find((row:any)=>row.id==="cargo-store").reclaimShare.softFloorBytes=8*GIB;}],
  ["reclaim share beside an absolute reclaim",document=>{document.areas.find((row:any)=>row.id==="cargo-store").reclaim={softAvailableBytes:1,targetAvailableBytes:2};}]
 ];
 for(const[name,mutate]of mutations){const document=clone(policy);mutate(document);expect(()=>readCacheLedgerV1(document),name).toThrow();}
 const small:any=clone(budgetPolicy.partitions);small.rust.capacityBytes=16*GIB;small.rust.maximumLogicalBytes=16*GIB-1048576;
 expect(()=>readCacheLedgerV1(policy,small)).toThrow("smaller than its measured need");
});

test("the leases partition is declared large enough for the store the sweep keeps: entries at their bytes, the headroom file, the nested test stores and one claim turn of floor",()=>{
 const need=ledger.needs!.find(row=>row.partition==="leases")!,required=cacheNeedRequiredBytesV1(ledger,need),leases=budgetPolicy.partitions.leases,store=sweepSchema.definitions.Store.const,idle=sweepSchema.definitions.Idle.const,part=(id:string)=>need.components.find(row=>row.id===id)!;
 const database=new Database(":memory:");
 try{
  const caps=need.components.map(row=>row.bytes!),row=database.query("SELECT CAST((?1+0.0)*(100+?2)/100 + 0.999999 AS INTEGER)+?3 AS bytes").get(caps.reduce((sum,value)=>sum+value,0),need.headroomPercent,need.floorBytes) as {bytes:number};
  expect(required).toBe(row.bytes);
  const fit=database.query("SELECT ?1>=?2 AS fits,?1-?2<?3 AS tight,?4+?5 AS logical,?6 AS declared").get(leases.capacityBytes,required,16*1048576,leases.maximumLogicalBytes,4194304,leases.capacityBytes) as {fits:number;tight:number;logical:number;declared:number};
  expect(fit).toEqual({fits:1,tight:fit.tight,logical:leases.capacityBytes,declared:leases.capacityBytes});
  const mix=database.query("SELECT ?1*?2 AS resources,?3*?4 AS claims,?5*?6 AS nested").get(store.resourceEntries,store.databaseBytes,store.claimEntries,store.claimBytes,store.nestedStores,store.nestedStoreBytes) as {resources:number;claims:number;nested:number};
  expect(part("resources").bytes).toBe(mix.resources);expect(part("claims").bytes).toBe(mix.claims);expect(part("nested-stores").bytes).toBe(mix.nested);
 }finally{database.close();}
 expect(part("headroom").bytes).toBe(metadataSchema.properties.capacityBytes.const);
 expect(need.floorBytes).toBe(metadataSchema.properties.capacityBytes.const);
 expect(need.floorBytes).toBeGreaterThanOrEqual(authoritySchema.definitions.ClaimRetentionPolicy.properties.maximumClaimsPerTurn.const*store.claimBytes);
 expect(store.nestedStoreBytes).toBeGreaterThan(metadataSchema.properties.capacityBytes.const);
 for(const row of need.components)expect(row.measuredBytes,row.id).toBeLessThanOrEqual(row.bytes!);
 expect(idle.pressureFreeRatio*leases.capacityBytes).toBeGreaterThanOrEqual(need.floorBytes);
 expect(idle.nestedIdleMilliseconds).toBeGreaterThan(idle.idleMilliseconds);
 expect(ledger.areas.find(area=>area.id==="leases")!.recreate).toBe("derived");
 const small:any=clone(budgetPolicy.partitions);small.leases.capacityBytes=48*1048576;small.leases.maximumLogicalBytes=48*1048576-1048576;
 expect(()=>readCacheLedgerV1(policy,small)).toThrow("smaller than its measured need");
});
