/** 🫷️ Contract: a pass of slices that ends above its aim records what holds the rest, says it once in both languages and makes the next pass wait longer each time, until the store grew, the free space is below the hard reserve or a pass reaches its aim; no pass plans more than can go. A Python model computes the same waits and needs, and one simulated hour of the hub compares it with the slices without these rules.
 * @see ./🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {remoteCacheBoundV1,remoteCachePressureBytesV1} from "../../../../🌐️remote-cache/⚖️pin-budget/🟦️.ts";
import remote from "../../../../🔣️policy.json" with {type:"json"};
import {casEffectiveCapBytesV1,casRefusalCapBytesV1,casReserveBytesV1,type CasPartitionV1} from "../../../🌡️partition/🟦️.ts";
import {writeCasCensusV1,type CasCensusV1} from "../../../🧹️collector/🟦️.ts";
import {CAS_POLICY_V1,type CasPolicyV1} from "../../../🧬️schema/🟦️.ts";
import {casSliceDueV1,casSliceFloorBytesV1,casSliceNeedBytesV1,casSliceWaitMsV1,collectCasSlicesV1,readCasSliceStateV1,type CasSliceBlockedV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const GiB=2**30,NOW=1_900_000_000_000,scratch:string[]=[];
afterAll(()=>{for(const root of scratch)rmSync(root,{recursive:true,force:true});});

test("waits, starts, floors and needs equal the independent Python model",()=>{
 const model=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 const ours={
  waits:vectors.waits.map(([passes])=>casSliceWaitMsV1(passes!,vectors.policy)),
  due:vectors.due.map(row=>casSliceDueV1({blocked:(row[0]??undefined) as CasSliceBlockedV1|undefined,nowMs:row[1] as number,usedBytes:row[2] as number,...row[3]===null?{}:{freeBytes:row[3] as number,reserveBytes:row[4] as number},policy:vectors.policy})),
  floors:vectors.floors.map(([holders,bound])=>casSliceFloorBytesV1(holders as never,(bound??undefined) as number|undefined)),
  needs:vectors.needs.map(row=>casSliceNeedBytesV1({usedBytes:row[0] as number,capBytes:row[1] as number,partitionNeedBytes:row[2] as number,running:row[3] as boolean,floorBytes:row[4] as number,lowWatermark:vectors.policy.lowWatermark,highWatermark:vectors.policy.highWatermark}))
 };
 expect(ours).toEqual(JSON.parse(model.stdout));
 expect(ours.waits).toEqual(vectors.waits.map(row=>row[1]!));
 expect(ours.due).toEqual(vectors.due.map(row=>row[5] as boolean));
});

test("a pass that ends above its aim says once what holds the rest and waits, longer each time",async()=>{
 const root=mkdtempSync(join(tmpdir(),"slice-held-"));scratch.push(root);
 for(let index=0;index<40;index++){const hash=(index*2654435761>>>0).toString(16).padStart(8,"0")+index.toString(16).padStart(56,"0"),path=join(root,"v1","o",hash.slice(0,2));mkdirSync(path,{recursive:true});writeFileSync(join(path,hash.slice(2)),"x".repeat(1000));utimesSync(join(path,hash.slice(2)),1,1);}
 const empty={objects:0,bytes:0},policy:CasPolicyV1={...CAS_POLICY_V1,capBytes:1_000_000,minimumCapBytes:1,minAgeMs:10**15,sliceShards:8,sliceBackoffGrowthBytes:100_000},used=(bytes:number,atMs:number)=>writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes,contentBytes:bytes,atMs}));
 const census:CasCensusV1={version:1,atMs:NOW,objects:40,bytes:950_000,contentBytes:950_000,classes:{pinned:{objects:1,bytes:500_000},held:{objects:1,bytes:100_000},leased:{objects:1,bytes:50_000},linked:empty,expired:empty,young:{objects:1,bytes:80_000},unreferenced:empty},holders:[{kind:"pin",holder:"remote-cache-live-1",label:"live",entries:0,objects:1,bytes:450_000},{kind:"pin",holder:"build-1",label:"build",entries:0,objects:1,bytes:50_000}]};
 await writeCasCensusV1(root,census);used(950_000,NOW);
 const said:string[]=[],run=(atMs:number,freeBytes=2**39)=>collectCasSlicesV1({root,policy,now:()=>atMs,say:line=>said.push(line),partition:{partition:"/v",totalBytes:2**40,freeBytes,role:"cache-host"}}),passes=async()=>(await readCasSliceStateV1(root)).blocked?.passes??0;
 await run(NOW);
 expect(await passes()).toBe(1);
 expect((await readCasSliceStateV1(root)).blocked).toMatchObject({usedBytes:950_000,aimBytes:750_000,holders:{server:450_000,pins:50_000,held:100_000,leased:50_000,linked:0,young:80_000}});
 expect(said.length).toBe(1);expect(said[0]).toContain("by the pins of the cache server");expect(said[0]).toContain("von den Pins des Cache-Servers");
 await run(NOW+59_999);expect(await passes(),"before the cooldown").toBe(1);
 await run(NOW+60_000);expect(await passes()).toBe(2);
 await run(NOW+60_000+119_999);expect(await passes(),"the wait doubled").toBe(2);
 used(1_060_000,NOW+200_000);await run(NOW+200_000);expect(await passes(),"the store grew").toBe(3);
 await run(NOW+200_001,1);expect(await passes(),"below the hard reserve").toBe(4);
 expect(said.length).toBe(1);
 used(700_000,NOW+300_000);await run(NOW+300_000);
 expect((await readCasSliceStateV1(root)).blocked,"the aim is reached").toBeUndefined();
});

type Variant="live"|"r1"|"r2";
function hour(variant:Variant,inflow:number){
 const without:CasPolicyV1={...CAS_POLICY_V1,sizing:{...CAS_POLICY_V1.sizing,roles:CAS_POLICY_V1.sizing.roles.map(({keepFreeBytes:_,...role})=>role)}},policy=variant==="live"?without:CAS_POLICY_V1;
 const server=remote.remoteCache.server,need=38.8*GiB,fixed={held:2.2*GiB,leased:2.1*GiB,young:3.4*GiB},other=fixed.held+fixed.leased+fixed.young,tick=CAS_POLICY_V1.watermarkTickMs/1000,passSeconds=214;
 let used=46.7*GiB,free=38.6*GiB,pins=need,bound=need,blocked:CasSliceBlockedV1|undefined,pass:{need:number;freed:number;ends:number;aim:number;waiting:number;seen:number}|undefined,waitUntil=0,passes=0,busy=0,highest=used,lowest=free,refused=0;
 for(let second=0;second<3600;second++){
  const partition:CasPartitionV1={partition:"/v",totalBytes:926.35*GiB,freeBytes:free,role:"cache-host"},reserveBytes=casReserveBytesV1(policy,partition),cap=casEffectiveCapBytesV1(policy,partition,used);
  const admitted=used+inflow<=casRefusalCapBytesV1(policy,partition,used)?inflow:0;refused+=inflow-admitted;used+=admitted;free-=admitted;pins+=admitted;
  if(second%server.maintenanceSeconds===0){
   const pressureBytes=remoteCachePressureBytesV1({capBytes:cap,usedBytes:used,freeBytes:free,reserveBytes});
   bound=remoteCacheBoundV1({capBytes:cap,sharePercent:server.blobSharePercent,needBytes:need,room:server.blobRoom,census:{pinnedBytes:pins,ownPinnedBytes:pins,heldBytes:fixed.held,leasedBytes:fixed.leased,linkedBytes:0,transientBytes:fixed.young},...pressureBytes>0?{pressureBytes}:{}});
  }
  pins=Math.min(pins,bound);
  if(pass===undefined&&second%tick===0&&second>=waitUntil){
   const floorBytes=variant==="r2"?casSliceFloorBytesV1({server:pins,pins:0,held:fixed.held,leased:fixed.leased,linked:0,young:fixed.young},bound):0;
   const needed=casSliceNeedBytesV1({usedBytes:used,capBytes:cap,lowWatermark:policy.lowWatermark,highWatermark:policy.highWatermark,partitionNeedBytes:0,floorBytes});
   const due=variant!=="r2"||casSliceDueV1({blocked,nowMs:second*1000,usedBytes:used,freeBytes:free,reserveBytes,policy});
   if(used<=cap*policy.lowWatermark)blocked=undefined;
   if(due&&needed>0){pass={need:needed,freed:0,ends:second+passSeconds,aim:cap*policy.lowWatermark,waiting:Math.max(0,used-pins-other),seen:Math.max(0,used-pins-other)};passes++;}
   else if(due&&variant==="r2"&&used>cap*policy.highWatermark)blocked={passes:(blocked?.passes??0)+1,atMs:second*1000,usedBytes:used,aimBytes:cap*policy.lowWatermark,censusAtMs:null,holders:null};
  }
  if(pass!==undefined){
   busy++;
   const freeable=Math.max(0,used-pins-other),remaining=Math.max(1,pass.ends-second),arrived=Math.max(0,freeable-pass.seen);
   pass.waiting+=arrived*Math.min(1,remaining/passSeconds);
   const visited=pass.waiting/remaining,freed=Math.max(0,Math.min(pass.need/passSeconds,visited,freeable));
   pass.waiting-=visited;pass.freed+=freed;pass.seen=freeable-freed;used-=freed;free+=freed;
   if(second>=pass.ends){
    if(variant==="r2")blocked=used>pass.aim?{passes:(blocked?.passes??0)+1,atMs:second*1000,usedBytes:used,aimBytes:pass.aim,censusAtMs:null,holders:null}:undefined;
    else if(pass.freed===0)waitUntil=second+CAS_POLICY_V1.sliceCooldownMs/1000;
    pass=undefined;
   }
  }
  highest=Math.max(highest,used);lowest=Math.min(lowest,free);
 }
 return{passes,busyMinutes:busy/60,highest:highest/GiB,lowestFree:lowest/GiB,end:used/GiB,pins:pins/GiB,refused:refused/GiB};
}

test("one hour of the hub at 19 and 5 MB/s net: the disk never has less free than the room the cache host promises to keep, nothing is refused, and the passes of each variant are printed",()=>{
 const table=[19e6,5e6].flatMap(inflow=>(["live","r1","r2"] as const).map(variant=>({variant,mbps:inflow/1e6,...hour(variant,inflow)})));
 const format=(value:number):string=>value.toFixed(1);
 for(const row of table)console.log(["SIM",row.variant,row.mbps,"passes",row.passes,"busyMin",format(row.busyMinutes),"highest",format(row.highest),"lowestFree",format(row.lowestFree),"end",format(row.end),"serverPins",format(row.pins),"refused",format(row.refused)].join(" "));
 const promised=CAS_POLICY_V1.sizing.roles.find(role=>role.id==="cache-host")!.keepFreeBytes!/GiB;
 for(const row of table.filter(row=>row.variant==="r2")){
  expect(row.lowestFree,`${row.mbps} MB/s`).toBeGreaterThanOrEqual(promised);
  expect(row.refused,`${row.mbps} MB/s`).toBe(0);
 }
});
