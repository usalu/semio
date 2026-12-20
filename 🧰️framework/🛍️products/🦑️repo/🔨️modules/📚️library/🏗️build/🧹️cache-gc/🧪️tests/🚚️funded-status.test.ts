import {afterAll,beforeAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import shortBaseSchema from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};
import {cacheAreaImageDirectoryV1,cacheFundedImageDirectoriesV1,readCacheLedgerV1,type CacheLedgerV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {cacheRunnerPortsV1,createCacheImagesV1,reportCacheLedgerV1,type CacheRunnerPortsV1} from "../🏃️runner/🟦️.ts";

const variable=shortBaseSchema.definitions.Protocol.const.shortBase.variable,purpose={en:"p",de:"q"},GIB=1<<30;
const partitions={rust:{directory:".cache/b/r",capacityBytes:GIB,maximumLogicalBytes:GIB},lane:{directory:"x/p",placement:"short-root",capacityBytes:GIB,maximumLogicalBytes:GIB}};
const ledger:CacheLedgerV1=readCacheLedgerV1({
 version:1,
 roots:{repository:{directory:"r/cache",maximumBytes:GIB,undeclaredUnusedAgeMs:1000,undeclaredQuietMs:0,ignored:[]},native:{directory:".cache",maximumBytes:GIB,undeclaredUnusedAgeMs:1000,undeclaredQuietMs:0,ignored:[]},rust:{directory:".r",maximumBytes:0,undeclaredUnusedAgeMs:1000,undeclaredQuietMs:0,ignored:[]}},
 areas:[
  {id:"rust",root:"native",kind:"partition",directory:"b/r",partition:"rust",managed:{owner:"image"},writers:["w"],purpose},
  {id:"units",root:"rust",kind:"nested",directory:"u",partition:"rust",funded:{platforms:["darwin"],parent:"lane"},budget:{bytes:1<<20},managed:{owner:"cargo"},writers:["w"],purpose},
  {id:"store",root:"rust",kind:"nested",partition:"rust",budget:{remainder:true},managed:{owner:"cargo"},writers:["w"],purpose}
 ],
 retirements:[]
},partitions);

let workspace="",short="",previous:string|undefined;
const ports=(platform:NodeJS.Platform):CacheRunnerPortsV1=>cacheRunnerPortsV1({signal:new AbortController().signal,now:()=>Date.now(),progress:async()=>{},exclusive:async()=>({release:()=>{}}),platform});
beforeAll(()=>{workspace=mkdtempSync(join(tmpdir(),"cgf-"));short=mkdtempSync(join(tmpdir(),"cgs-"));previous=process.env[variable];process.env[variable]=short;});
afterAll(()=>{if(previous===undefined)delete process.env[variable];else process.env[variable]=previous;rmSync(workspace,{recursive:true,force:true});rmSync(short,{recursive:true,force:true});});

test("status measures the unit cache in the funded lane on darwin, and a lane image is no sibling of the rust partition in the remainder",async()=>{
 const units=ledger.areas.find(area=>area.id==="units")!,store=ledger.areas.find(area=>area.id==="store")!,lane=cacheAreaImageDirectoryV1(workspace,units,partitions,"darwin"),rust=join(workspace,".cache/b/r");
 expect(lane).not.toBe(rust);expect(lane.startsWith(short)).toBe(true);
 mkdirSync(join(lane,"m/u/l"),{recursive:true});writeFileSync(join(lane,"m/u/l/unit"),"x".repeat(4096));
 mkdirSync(join(rust,"m"),{recursive:true});writeFileSync(join(rust,"m/own"),"y".repeat(10000));
 const report=await reportCacheLedgerV1(workspace,ledger,ports("darwin"),partitions,new Set(["units"]),{deep:true});
 const row=report.areas.find(area=>area.id==="units")!;
 expect(row).toMatchObject({directory:join(lane,"m/u"),present:true,measurable:true,source:"walked"});
 expect(row.usedBytes).toBeGreaterThanOrEqual(4096);
 expect(store).toBeDefined();
 const elsewhere=await reportCacheLedgerV1(workspace,ledger,ports("linux"),partitions,new Set(["units"]),{deep:true});
 expect(elsewhere.areas.find(area=>area.id==="units")).toMatchObject({directory:join(rust,"m/u"),present:false});
});

test("the shared readers cover the funded lane image besides the declared partitions",()=>{
 const funded=cacheFundedImageDirectoriesV1(workspace,ledger,partitions,"darwin");
 expect(funded).toEqual([cacheAreaImageDirectoryV1(workspace,ledger.areas.find(area=>area.id==="units")!,partitions,"darwin")]);
 const images=createCacheImagesV1({workspace,partitions,funded,leaseDirectory:join(workspace,"leases"),signal:new AbortController().signal,timeoutMs:50});
 const inLane=join(funded[0]!,"m/u"),readers=new Set([images.reader(inLane),images.reader(join(workspace,".cache/b/r/m"))]);
 expect(readers.size).toBe(2);
 expect(images.reader(join(workspace,"elsewhere"))).toBe(images.reader(join(workspace,"elsewhere2")));
});

test("the Cargo reclaim of a gc run works on the funded lane on darwin and on the rust partition elsewhere",async()=>{
 const {cacheCargoImageV1}=await import("../⌨️command/🟦️.ts"),{cacheLedgerV1}=await import("../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts"),real=cacheLedgerV1(),unit=real.areas.find(area=>area.id==="unit-cache")!;
 const rust=join(workspace,".cache/b/r"),darwin=cacheCargoImageV1(workspace,rust,real,"darwin"),linux=cacheCargoImageV1(workspace,rust,real,"linux"),windows=cacheCargoImageV1(workspace,rust,real,"win32");
 expect(darwin).toEqual({directory:cacheAreaImageDirectoryV1(workspace,unit,undefined,"darwin"),funded:true});
 expect(darwin.directory.startsWith(short)).toBe(true);
 expect(linux).toEqual({directory:rust,funded:false});
 expect(windows).toEqual({directory:rust,funded:false});
});
