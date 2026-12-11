/** 📈️ Contract: a compile is admitted to a lane only when the growth projected from earlier runs of its crate set fits the image above its floor (the lane's own incremental state counted as given back when the policy keeps none); incremental compilation is a lane policy of the schema, off for every verifying purpose and on only for the interactive loop. The rule is a table of vectors that an independent Python implementation and SQLite reproduce.
 * @see ../../🧹️gc/🔮️growth/🟦️.ts */
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {enterLaneV1,laneAffinityV1,readLaneSettledV1,readLaneV1,readLanePeaksV1,recordLaneSizeV1} from "../../🧵️lane/🟦️.ts";
import {laneIncrementalEnvironmentV1,laneIncrementalModeV1,lanePurposeOfCargoV1} from "../../🧵️lane/🌱️incremental-mode/🟦️.ts";
import {LANE_GROWTH_POLICY_V1,LaneGrowthRefusedV1,admitLaneGrowthV1,planLaneGrowthV1,recordLaneGrowthV1,type LaneGrowthInputV1} from "../../🧹️gc/🔮️growth/🟦️.ts";
import {noteLaneOutOfSpaceV1} from "../../🧹️gc/🚨️lane-full/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {recordForecastV1} from "../../🧹️gc/🔮️growth/🟦️forecast.ts";
import {GROWTH_RESERVATION_POLICY_V1,readGrowthReservationsV1,reservedByPeersV1,writeGrowthReservationV1} from "../../🧹️gc/🔮️growth/🟦️reservation.ts";

const ajv=new Ajv({strict:true});ajv.addSchema(schema);
const validator=(name:string)=>ajv.getSchema(`${schema.$id}#/definitions/${name}`)!;
const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(base,{recursive:true});
const vectors=fixture.growthVectors as unknown as {name:string;input:LaneGrowthInputV1;verdict:string;growthBytes:number;dropBytes:number;shortfallBytes:number}[];

function sqlite(input:LaneGrowthInputV1,margin:number):{verdict:string;growthBytes:number;dropBytes:number;shortfallBytes:number}{
 const db=new Database(":memory:");
 try{
  return db.query(`
   with i as (select ?1 as free,?2 as floor,?3 as lane,?4 as inc,?5 as mode,?6 as settled,?7 as peak,?8 as margin,?9 as reserved),
   d as (select *,case when mode='off' then inc else 0 end as dropped,case when mode='on' then peak else settled end as expected from i),
   g as (select *,case when expected is null then 0 else (max(0,expected-(lane-dropped))*(10000+margin)+9999)/10000 end as growth from d),
   s as (select *,case when growth>0 then max(0,growth+floor+reserved-(free+dropped)) else 0 end as short from g)
   select case when short>0 then 'short' else 'admit' end as verdict,growth as growthBytes,dropped as dropBytes,short as shortfallBytes from s`).get(input.freeBytes,input.floorBytes,input.laneBytes,input.laneIncrementalBytes,input.incremental,input.settledBytes,input.peakBytes,margin,input.reservedBytes) as never;
 }finally{db.close();}
}

test("the growth vectors validate against the schema and the TypeScript rule, an independent Python implementation and SQLite agree on every one",()=>{
 for(const row of vectors)expect(validator("LaneGrowthVector")(row),row.name).toBe(true);
 const margin=LANE_GROWTH_POLICY_V1.marginBasisPoints,run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({margin,inputs:vectors.map(row=>row.input),reservations:fixture.reservationVectors}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as {growth:{verdict:string;growthBytes:number;dropBytes:number;shortfallBytes:number}[];reservations:{reservedBytes:number;peers:number}[]},python=oracle.growth;
 for(const [index,row] of fixture.reservationVectors.entries()){expect(validator("ReservationVector")(row),row.name).toBe(true);const got=reservedByPeersV1({rows:row.rows,image:row.image,lane:row.lane,hostBound:row.hostBound,nowMs:row.nowMs},row.rampMilliseconds);expect({reservedBytes:got.reservedBytes,peers:got.peers},row.name).toEqual({reservedBytes:row.reservedBytes,peers:row.peers});expect(oracle.reservations[index],"python "+row.name).toEqual({reservedBytes:row.reservedBytes,peers:row.peers});}
 vectors.forEach((row,index)=>{
  const expected={verdict:row.verdict,growthBytes:row.growthBytes,dropBytes:row.dropBytes,shortfallBytes:row.shortfallBytes};
  expect(planLaneGrowthV1(row.input),row.name).toEqual(expected as never);
  expect(python[index],"python "+row.name).toEqual(expected);
  expect(sqlite(row.input,margin),"sqlite "+row.name).toEqual(expected);
 });
});

test("the incremental policy sets Cargo's own variable from the lane's purpose: off for every verifying subcommand, on for the interactive loop, whatever the caller's environment says",()=>{
 for(const row of fixture.incrementalModeVectors){
  expect(validator("IncrementalModeVector")(row),row.name).toBe(true);
  const purpose=lanePurposeOfCargoV1(row.subcommand??undefined);
  expect(purpose,row.name).toBe(row.purpose as never);expect(laneIncrementalModeV1(purpose),row.name).toBe(row.mode as never);
  expect(laneIncrementalEnvironmentV1(purpose),row.name).toEqual({[UNIT_CACHE_POLICY_V1.incremental.variable]:row.value});
 }
 expect(laneIncrementalModeV1()).toBe("off");
 expect(UNIT_CACHE_POLICY_V1.incremental.default).toBe("off");
});

const GIB=1024**3;
const lane=(root:string)=>enterLaneV1(root,"p1a2b3",undefined,["raster"],undefined,"/ws");
const affinityOf=(root:string):string=>{const record=readLaneV1(root,"p1a2b3");return laneAffinityV1(record?.workspace,record?.crateKey)!;};
const fill=(path:string,bytes:number)=>{mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,Buffer.alloc(bytes));};
const volume=(free:()=>number)=>()=>({volumeBytes:30*GIB,freeBytes:free()});

test("lane admission and its host constraint use the held build volume",async()=>{
 const vector=fixture.laneVolumeProbe;
 expect(validator("LaneVolumeProbe")(vector)).toBe(true);
 const root=mkdtempSync(join(base,"lg-volume-")),entered=lane(root),paths=entered.paths;
 try{
  recordForecastV1(root,affinityOf(root),{bytes:vector.forecastGiB*GIB,incrementalBytes:0},true);
  const measured:string[]=[],raw:string[]=[];
  const measure=(path:string)=>path===paths.base?{volumeBytes:vector.laneGiB*GIB,freeBytes:vector.laneFreeGiB*GIB}:{volumeBytes:vector.aggregateGiB*GIB,freeBytes:vector.aggregateFreeGiB*GIB};
  const db=new Database(":memory:");
  try{
   expect(db.query("select (?1 > ?3) as aggregateFits, (?2 > ?3) as laneFits").get(vector.aggregateFreeGiB,vector.laneFreeGiB,vector.forecastGiB)).toEqual({aggregateFits:1,laneFits:0});
  }finally{db.close();}
  const error=await admitLaneGrowthV1({root,ledger:join(root,"ledger"),lane:paths.id,capacityBytes:vector.aggregateGiB*GIB,incremental:"off",language:"en",report:()=>{},measure:path=>{measured.push(path);return measure(path);},raw:path=>{raw.push(path);return measure(path);},collect:(async()=>({running:false})) as never}).catch(failure=>failure);
  expect(error).toBeInstanceOf(LaneGrowthRefusedV1);
  expect([...new Set(measured)]).toEqual([paths.base]);
  expect([...new Set(raw)]).toEqual([paths.base]);
 }finally{entered.release();rmSync(root,{recursive:true,force:true});}
});

test("path-summed historical occupancy is not a physical growth forecast",async()=>{const root=mkdtempSync(join(base,"lg-old-")),entered=lane(root);try{recordLaneSizeV1(root,entered.paths.id,70*GIB,0,Date.now());let collected=0;const result=await admitLaneGrowthV1({root,lane:entered.paths.id,capacityBytes:30*GIB,incremental:"off",language:"en",report:()=>{},measure:volume(()=>20*GIB),collect:(async()=>{collected++;return{running:false};}) as never});expect(result.growthBytes).toBe(0);expect(collected).toBe(0);}finally{entered.release();rmSync(root,{recursive:true,force:true});}});

test("admission drops the incremental state of a lane whose purpose keeps none, projects from the recorded size history and refuses a compile the image cannot take, naming the lane and the image in both languages",async()=>{
 const root=mkdtempSync(join(base,"lg-")),entered=lane(root),paths=entered.paths;
 try{
  fill(join(paths.build,"debug","incremental","raster-abc","s-1","dep-graph.bin"),4096);fill(join(paths.build,"debug","deps","raster.rlib"),2048);
  recordLaneSizeV1(root,paths.id,10*1048576,6*1048576,Date.now());recordForecastV1(root,affinityOf(root),{bytes:10*1048576,incrementalBytes:6*1048576},true);
  expect(Object.values(readLaneSettledV1(root))).toEqual([4*1048576]);expect(Object.values(readLanePeaksV1(root))).toEqual([10*1048576]);
  const lines:string[]=[],collected:number[]=[];
  const refused=await admitLaneGrowthV1({root,ledger:join(root,"ledger"),lane:paths.id,capacityBytes:30*GIB,incremental:"off",language:"en",report:line=>lines.push(line),measure:volume(()=>GIB),collect:(async(_root:string,_capacity:number,options?:{demandBytes?:number})=>{collected.push(options?.demandBytes??0);return {running:false} as never;}) as never}).catch(error=>error);
  expect(refused).toBeInstanceOf(LaneGrowthRefusedV1);
  expect(refused.lane).toBe(paths.id);expect(refused.image).toBe(root);expect(refused.message).toContain(paths.id);expect(refused.message).toContain(root);
  expect(existsSync(join(paths.build,"debug","incremental"))).toBe(false);expect(existsSync(join(paths.build,"debug","deps","raster.rlib"))).toBe(true);
  expect(collected.length).toBe(LANE_GROWTH_POLICY_V1.reclaimRounds);expect(collected[0]).toBeGreaterThan(0);
  const german=await admitLaneGrowthV1({root,ledger:join(root,"ledger"),lane:paths.id,capacityBytes:30*GIB,incremental:"off",language:"de",report:()=>{},measure:volume(()=>GIB),collect:(async()=>({running:false})) as never}).catch(error=>error);
  expect(german.message).toContain("nicht gestartet");expect(german.message).toContain(root);
  const admitted=await admitLaneGrowthV1({root,ledger:join(root,"ledger"),lane:paths.id,capacityBytes:30*GIB,incremental:"off",language:"en",report:line=>lines.push(line),measure:volume(()=>20*GIB),collect:(async()=>{throw Error("no reclaim needed");}) as never});
  expect(admitted.growthBytes).toBeGreaterThanOrEqual(0);
 }finally{entered.release();rmSync(root,{recursive:true,force:true});}
});

test("admission reclaims through the collector before it refuses: free space that appears after the reclaim admits the compile",async()=>{
 const root=mkdtempSync(join(base,"lg-")),entered=lane(root),paths=entered.paths;
 try{
  recordLaneSizeV1(root,paths.id,0,0,Date.now());
  recordForecastV1(root,affinityOf(root),{bytes:10*1048576,incrementalBytes:0},true);
  let free=GIB;const demands:number[]=[],lines:string[]=[];
  const result=await admitLaneGrowthV1({root,ledger:join(root,"ledger"),lane:paths.id,capacityBytes:30*GIB,incremental:"off",language:"en",report:line=>lines.push(line),measure:volume(()=>free),collect:(async(_root:string,_capacity:number,options?:{demandBytes?:number})=>{demands.push(options?.demandBytes??0);free=20*GIB;return {running:false} as never;}) as never});
  expect(demands.length).toBe(1);expect(result.reclaimedBytes).toBeGreaterThan(0);expect(lines.join("\n")).toContain(paths.id);
 }finally{entered.release();rmSync(root,{recursive:true,force:true});}
});

test("admission waits for a collector another process runs and asks again instead of counting it as a collection that found nothing",async()=>{
 const root=mkdtempSync(join(base,"lg-")),entered=lane(root),paths=entered.paths;
 try{
  recordLaneSizeV1(root,paths.id,0,0,Date.now());
  recordForecastV1(root,affinityOf(root),{bytes:10*1048576,incrementalBytes:0},true);
  let free=GIB,calls=0,slept=0;
  const result=await admitLaneGrowthV1({root,ledger:join(root,"ledger"),lane:paths.id,capacityBytes:30*GIB,incremental:"off",language:"en",report:()=>{},measure:volume(()=>free),sleep:(async(milliseconds:number)=>{slept+=milliseconds;}) as never,collect:(async()=>{calls++;if(calls<3)return{running:true};free=20*GIB;return{running:false};}) as never});
  expect(calls).toBe(3);expect(slept).toBe(2*LANE_GROWTH_POLICY_V1.reclaimPollMilliseconds);expect(result.reclaimedBytes).toBeGreaterThan(0);
  const stuck=await admitLaneGrowthV1({root,ledger:join(root,"ledger"),lane:paths.id,capacityBytes:30*GIB,incremental:"off",language:"en",report:()=>{},measure:volume(()=>GIB),sleep:(async()=>{}) as never,collect:(async()=>({running:true})) as never}).catch(error=>error);
  expect(stuck).toBeInstanceOf(LaneGrowthRefusedV1);
 }finally{entered.release();rmSync(root,{recursive:true,force:true});}
});

test("the size of a lane is recorded when its compile ends, so the next admission of the crate set projects from it",()=>{
 const root=mkdtempSync(join(base,"lg-")),entered=lane(root),paths=entered.paths;
 try{
  fill(join(paths.build,"debug","incremental","raster-abc","s-1","dep-graph.bin"),3000);fill(join(paths.build,"debug","deps","raster.rlib"),1000);
  recordLaneGrowthV1(root,paths.id);
  const peak=Object.values(readLanePeaksV1(root))[0]!,settled=Object.values(readLaneSettledV1(root))[0]!;
  expect(peak).toBeGreaterThanOrEqual(4000);expect(settled).toBeGreaterThanOrEqual(1000);expect(peak-settled).toBe(3000);
 }finally{entered.release();rmSync(root,{recursive:true,force:true});}
});

test("a compiler call that failed with the operating system's out-of-space error is diagnosed with its crate, lane and image in both languages; any other failure and any success is left alone",()=>{
 const root=mkdtempSync(join(base,"lg-")),entered=lane(root);
 try{
  const written:string[]=[],measured:string[]=[],measure=(path:string)=>{measured.push(path);return{volumeBytes:30*GIB,freeBytes:GIB/2};},call=(status:number,stderr:string)=>noteLaneOutOfSpaceV1({root,lane:"p1a2b3",crate:"raster",status,stderr,measure:measure as never,write:line=>written.push(line)});
  expect(call(1,"error: couldn't write rlib: No space left on device (os error 28)")).toBe(true);
  const text=written.join("\n");for(const part of["raster","p1a2b3",root,"0.5 GiB free of 30.0 GiB","Platz"])expect(text).toContain(part);
  expect(call(1,"error[E0308]: mismatched types")).toBe(false);expect(call(0,"No space left on device")).toBe(false);expect(written.length).toBe(1);expect(measured).toEqual([entered.paths.base]);
 }finally{entered.release();rmSync(root,{recursive:true,force:true});}
});

test("a granted lane reserves its growth, so a peer admitted afterwards counts it and is refused or waits instead of starving the first; the reservation ends with the compile and a dead owner's row is dropped",async()=>{
 const root=mkdtempSync(join(base,"lg-res-")),ledger=join(root,"ledger"),first=lane(root),paths=first.paths;
 try{
  recordLaneSizeV1(root,paths.id,0,0,Date.now());recordForecastV1(root,affinityOf(root),{bytes:8*GIB,incrementalBytes:0},true);
  const lines:string[]=[],free=()=>20*GIB,options={root,ledger,lane:paths.id,capacityBytes:30*GIB,incremental:"off" as const,language:"en" as const,report:(line:string)=>lines.push(line),measure:volume(free),collect:(async()=>({running:false})) as never};
  const granted=await admitLaneGrowthV1(options);
  expect(granted.growthBytes).toBeGreaterThan(9.9*GIB);expect(granted.growthBytes).toBeLessThan(10.1*GIB);
  const rows=readGrowthReservationsV1(ledger);expect(rows).toHaveLength(1);expect(rows[0]).toMatchObject({image:root,lane:paths.id,bytes:granted.growthBytes,hostBound:false});
  expect(lines.some(line=>line.includes("reserved 10.0 GiB"))).toBe(true);
  const peer=enterLaneV1(root,"p9z9z9",undefined,["raster"],undefined,"/ws"),peerRecord=readLaneV1(root,"p9z9z9");
  expect(peerRecord).toBeDefined();
  const refused=await admitLaneGrowthV1({...options,lane:peer.paths.id,volumeFree:undefined,measure:volume(()=>12*GIB)} as never).catch(error=>error);
  expect(refused).toBeInstanceOf(LaneGrowthRefusedV1);expect(refused.message).toContain("10.0 GiB reserved");
  expect(readGrowthReservationsV1(ledger).map(row=>row.lane)).toEqual([paths.id]);
  const fits=await admitLaneGrowthV1({...options,lane:peer.paths.id,measure:volume(()=>25*GIB)});
  expect(Math.abs(fits.growthBytes-granted.growthBytes)).toBeLessThan(1048576);expect(readGrowthReservationsV1(ledger)).toHaveLength(2);
  recordLaneGrowthV1(root,peer.paths.id,Date.now(),false,ledger);recordLaneGrowthV1(root,paths.id,Date.now(),false,ledger);
  expect(readGrowthReservationsV1(ledger)).toHaveLength(0);
  const dead=join(ledger,"dead.json");writeFileSync(dead,JSON.stringify({version:1,image:root,lane:"x",bytes:1,hostBound:false,atMs:Date.now(),owner:{pid:2147483000,startMs:1}}));
  expect(readGrowthReservationsV1(ledger)).toHaveLength(0);expect(existsSync(dead)).toBe(false);
  writeGrowthReservationV1(ledger,{image:root,lane:"old",bytes:5,hostBound:false,atMs:Date.now()-GROWTH_RESERVATION_POLICY_V1.abandonedMilliseconds});
  expect(readGrowthReservationsV1(ledger)).toHaveLength(0);
 }finally{first.release();rmSync(root,{recursive:true,force:true});}
});

test("two admissions racing for one image cannot both be granted what only one fits: the ledger claim makes read, decision and write one step",async()=>{
 const root=mkdtempSync(join(base,"lg-race-")),ledger=join(root,"ledger"),a=lane(root),b=enterLaneV1(root,"p7y7y7",undefined,["raster"],undefined,"/ws");
 try{
  recordForecastV1(root,affinityOf(root),{bytes:8*GIB,incrementalBytes:0},true);
  const make=(id:string)=>admitLaneGrowthV1({root,ledger,lane:id,capacityBytes:30*GIB,incremental:"off",language:"en",report:()=>{},measure:volume(()=>14*GIB),collect:(async()=>({running:false})) as never}).then(()=>"granted",error=>error instanceof LaneGrowthRefusedV1?"refused":String(error));
  const results=await Promise.all([make(a.paths.id),make("p7y7y7")]);
  expect(results.slice().sort()).toEqual(["granted","refused"]);
 }finally{a.release();b.release();rmSync(root,{recursive:true,force:true});}
});
