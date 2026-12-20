import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {planRemoteCachePinsV1,remoteCacheBoundV1,remoteCacheOwnHolderV1,remoteCachePressureBytesV1,type RemoteCacheBoundFactsV1,type RemoteCachePinPlanV1,type RemoteCachePinSourceV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),policy=schema.definitions.Policy.const,GIB=2**30;
const seeded=(seed:number)=>()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
const hash=(index:number)=>index.toString(16).padStart(64,"0");

type PinCaseV1=Readonly<{sources:Partial<Record<RemoteCachePinSourceV1,string[]>>;sizes:Record<string,number>;ceiling:number|null;previous:string[]}>;

const pinCases=(seed:number):PinCaseV1[]=>{
 const random=seeded(seed);
 return Array.from({length:60},()=>{
  const sizes:Record<string,number>={};for(let blob=0;blob<40;blob++)sizes[hash(blob)]=random()<0.2?0:1+Math.floor(random()*1000);
  const sources:Partial<Record<RemoteCachePinSourceV1,string[]>>={};
  for(const source of policy.order as RemoteCachePinSourceV1[])if(random()<0.8)sources[source]=Array.from({length:Math.floor(random()*15)},()=>hash(Math.floor(random()*40)));
  return {sources,sizes,ceiling:random()<0.2?null:Math.floor(random()*8000),previous:Array.from({length:Math.floor(random()*20)},()=>hash(Math.floor(random()*40)))};
 });
};

const boundCases=(seed:number):RemoteCacheBoundFactsV1[]=>{
 const random=seeded(seed),pick=(limit:number)=>Math.floor(random()*limit);
 return Array.from({length:80},()=>{
  const capBytes=pick(200)*GIB+pick(GIB),pinnedBytes=pick(120)*GIB;
  return {capBytes,sharePercent:50+pick(51),needBytes:random()<0.3?pick(100)*GIB:0,...random()<0.5?{pressureBytes:pick(60)*GIB+pick(GIB)}:{},...random()<0.8?{room:{headroomPercent:pick(20),floorPercent:pick(40)},census:{pinnedBytes,ownPinnedBytes:random()<0.5?pinnedBytes:pick(130)*GIB,heldBytes:pick(10)*GIB,leasedBytes:pick(3)*GIB,linkedBytes:pick(3)*GIB,...random()<0.7?{transientBytes:pick(30)*GIB}:{}}}:{}};
 });
};

test("the incident: the pins of the server itself do not lower the bound they are counted against",()=>{
 const base={capBytes:74.5*GIB,sharePercent:80,needBytes:0,room:{headroomPercent:5,floorPercent:25}};
 const census={pinnedBytes:76*GIB,ownPinnedBytes:76*GIB,heldBytes:3.8*GIB,leasedBytes:0,linkedBytes:0};
 expect(remoteCacheBoundV1({...base,census})).toBe(Math.floor(base.capBytes*80/100));
 expect(remoteCacheBoundV1({...base,census:{...census,ownPinnedBytes:0}})).toBe(Math.floor(base.capBytes*25/100));
 expect(remoteCacheBoundV1({...base,census:{...census,ownPinnedBytes:99*GIB}})).toBeLessThanOrEqual(Math.floor(base.capBytes*80/100));
 expect(remoteCacheBoundV1({capBytes:base.capBytes,sharePercent:80,needBytes:0})).toBe(Math.floor(base.capBytes*80/100));
});

test("the incident of 12/01: young and unreferenced uploads that no pin holds yet lower the bound beyond the percentage, so the pins shrink instead of the store filling to a 507",()=>{
 const gib=(value:number)=>Math.floor(value*GIB),capBytes=gib(57),base={capBytes,sharePercent:50,needBytes:capBytes,room:{headroomPercent:8,floorPercent:5}};
 const census={pinnedBytes:gib(43.3),ownPinnedBytes:gib(43.3),heldBytes:gib(0.32),leasedBytes:gib(0.27),linkedBytes:0},others=gib(0.32)+gib(0.27),transient=gib(3.65)+gib(1.06)+gib(0.35);
 const percentOnly=remoteCacheBoundV1({...base,census});
 const withTransient=remoteCacheBoundV1({...base,census:{...census,transientBytes:transient}});
 expect(percentOnly).toBe(capBytes-others-Math.floor(capBytes*8/100));
 expect(withTransient).toBe(capBytes-others-transient);
 expect(withTransient).toBeLessThan(percentOnly);
 expect(remoteCacheBoundV1({...base,census:{...census,transientBytes:gib(0.5)}})).toBe(percentOnly);
 expect(remoteCacheBoundV1({...base,census:{...census,transientBytes:gib(99)}})).toBe(Math.floor(capBytes*5/100));
 expect(percentOnly+others+transient,"the store the old bound allowed").toBeGreaterThan(capBytes);
 expect(withTransient+others+transient,"the store the new bound allows").toBeLessThanOrEqual(capBytes);
});

test("the incident of 12/03: a store above its shrunken cap sheds the pins of the server by the deficit, below the floor, so no verification meets a 507 for hours",()=>{
 const gib=(value:number)=>Math.floor(value*GIB),base={capBytes:gib(16.5),sharePercent:90,needBytes:0,room:{headroomPercent:5,floorPercent:40},census:{pinnedBytes:gib(9.5),ownPinnedBytes:gib(9),heldBytes:gib(0.5),leasedBytes:gib(0.5),linkedBytes:0}};
 const calm=remoteCacheBoundV1(base),deficit=gib(21.57)-base.capBytes;
 expect(calm,"nothing is wrong: the bound is what the room allows").toBe(base.capBytes-gib(1.5)-Math.floor(base.capBytes*5/100));
 const pressed=remoteCacheBoundV1({...base,pressureBytes:deficit});
 expect(pressed).toBe(gib(9)-deficit);
 expect(pressed,"below the floor").toBeLessThan(Math.floor(base.capBytes*40/100));
 expect(remoteCacheBoundV1({...base,pressureBytes:gib(99)})).toBe(0);
 expect(remoteCacheBoundV1({...base,pressureBytes:0})).toBe(calm);
 expect(remoteCacheBoundV1({capBytes:base.capBytes,sharePercent:50,needBytes:0,pressureBytes:gib(3)})).toBe(Math.floor(base.capBytes/2)-gib(3));
});

test("the pressure is the larger of the bytes above the cap and the bytes the partition lacks to its reserve, and zero when nothing is known or healthy",()=>{
 expect(remoteCachePressureBytesV1({usedBytes:21.57*GIB,capBytes:16.5*GIB,freeBytes:4.95*GIB,reserveBytes:9.91*GIB})).toBe(Math.max(21.57*GIB-16.5*GIB,9.91*GIB-4.95*GIB));
 expect(remoteCachePressureBytesV1({usedBytes:10*GIB,capBytes:16.5*GIB,freeBytes:40*GIB,reserveBytes:9.91*GIB})).toBe(0);
 expect(remoteCachePressureBytesV1({capBytes:16.5*GIB})).toBe(0);
 expect(remoteCachePressureBytesV1({usedBytes:3*GIB,capBytes:2*GIB})).toBe(GIB);
});

test("a bound under pressure never exceeds the calm bound and never grows with more pressure",()=>{
 for(const [index,facts] of boundCases(11).entries()){
  const calm=remoteCacheBoundV1({...facts,pressureBytes:0}),low=remoteCacheBoundV1({...facts,pressureBytes:GIB}),high=remoteCacheBoundV1({...facts,pressureBytes:9*GIB});
  expect(high,String(index)).toBeLessThanOrEqual(low);expect(low).toBeLessThanOrEqual(calm);expect(high).toBeGreaterThanOrEqual(0);
 }
});

test("the pin pass admits the sources in policy order within the ceiling and hands back what it no longer pins",()=>{
 const sizes:Record<string,number>={[hash(1)]:40,[hash(2)]:40,[hash(3)]:40,[hash(4)]:10,[hash(5)]:0,[hash(6)]:0};
 const plan=planRemoteCachePinsV1({adopted:[hash(1),hash(4)],live:[hash(2),hash(3)],fresh:[hash(5)],superseded:[hash(6)]},hash=>sizes[hash]!,100,new Set([hash(1),hash(3),hash(4)]));
 expect(plan.pinned).toEqual([hash(5),hash(2),hash(3),hash(4)]);
 expect(plan.bytes).toBe(90);
 expect(plan.dropped).toEqual({fresh:0,graph:0,live:0,superseded:0,adopted:1});
 expect(plan.absent).toBe(1);
 expect(plan.released).toEqual([hash(1)]);
 expect(plan.bytes).toBeLessThanOrEqual(100);
});

test("without a ceiling every blob the host store holds is pinned and a ceiling of zero pins nothing but fresh absent blobs",()=>{
 const sizes={[hash(1)]:5,[hash(2)]:0};
 expect(planRemoteCachePinsV1({live:[hash(1),hash(2)]},hash=>sizes[hash]!,undefined).pinned).toEqual([hash(1)]);
 expect(planRemoteCachePinsV1({live:[hash(1)],fresh:[hash(2)]},hash=>sizes[hash]!,0).pinned).toEqual([hash(2)]);
});

test("a pass never pins more than its ceiling, whatever the sources hold",()=>{
 for(const [index,input] of pinCases(7).entries()){
  const plan=planRemoteCachePinsV1(input.sources,blob=>input.sizes[blob]!,input.ceiling??undefined,new Set(input.previous));
  if(input.ceiling!==null)expect(plan.bytes,String(index)).toBeLessThanOrEqual(input.ceiling);
  expect(new Set(plan.pinned).size).toBe(plan.pinned.length);
 }
});

test("a cache server holder is recognised by its prefix",()=>{
 expect(remoteCacheOwnHolderV1("remote-cache-live-123")).toBe(true);
 expect(remoteCacheOwnHolderV1("unit-cache-abc")).toBe(false);
});

test.skipIf(!python)("the pin pass and the bound equal an independent Python model on 240 seeded passes and 320 seeded bounds",()=>{
 const passes=[1,2,3,4].flatMap(pinCases),bounds=[1,2,3,4].flatMap(boundCases),
  run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({policy,pins:passes,bounds})),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 const answer=JSON.parse(new TextDecoder().decode(run.stdout)) as {pins:RemoteCachePinPlanV1[];bounds:number[]};
 passes.forEach((input,index)=>{
  const plan=planRemoteCachePinsV1(input.sources,blob=>input.sizes[blob]!,input.ceiling??undefined,new Set(input.previous));
  expect({pinned:plan.pinned,bytes:plan.bytes,dropped:plan.dropped,absent:plan.absent,released:plan.released}).toEqual(answer.pins[index]!);
 });
 expect(bounds.map(remoteCacheBoundV1)).toEqual(answer.bounds);
});

const pressureFixture=await Bun.file(new URL("./🔣️.json",import.meta.url)).json() as {pressure:ReadonlyArray<{name:string;usedBytes:number|null;capBytes:number;freeBytes:number;reserveBytes:number;incomingBytes:number;transient:boolean;expected:number}>};

test("a pressure pass accounts for the refused write against fresh room",()=>{
 for(const {name,usedBytes,expected,incomingBytes,transient,...facts} of pressureFixture.pressure){
  const upload={capBytes:transient?0:incomingBytes,reserveBytes:incomingBytes};
  expect(remoteCachePressureBytesV1({...facts,...usedBytes===null?{}:{usedBytes},upload}),name).toBe(expected);
 }
});

test.skipIf(!python)("the headroom of the policy leaves the collector its low watermark: with the census of the stuck store of 12/20 the pins and what the store holds for others end at or below it, and the bound equals the Python model",async()=>{
 const policyFile=await Bun.file(new URL("../../../🔣️policy.json",import.meta.url)).json() as {remoteCache:{server:{blobRoom:{headroomPercent:number;floorPercent:number};blobSharePercent:number}}},{CAS_POLICY_V1}=await import("../../../🗄️cas/🧬️schema/🟦️.ts");
 const room=policyFile.remoteCache.server.blobRoom,capBytes=64424509440,needBytes=295134350448;
 const census={pinnedBytes:42407872135,ownPinnedBytes:42407872135,heldBytes:7122033044,leasedBytes:988500759,linkedBytes:7774119,transientBytes:1212475708+4087391838+98569637};
 const facts={capBytes,sharePercent:policyFile.remoteCache.server.blobSharePercent,needBytes,room,census};
 const bound=remoteCacheBoundV1(facts),fixed=census.heldBytes+census.leasedBytes+census.linkedBytes;
 expect(room.headroomPercent).toBeGreaterThanOrEqual(Math.round((1-CAS_POLICY_V1.lowWatermark)*100));
 expect(bound+fixed).toBeLessThanOrEqual(Math.floor(capBytes*CAS_POLICY_V1.lowWatermark));
 const run=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({policy,pins:[],bounds:[facts]})),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,new TextDecoder().decode(run.stderr)).toBe(0);
 expect((JSON.parse(new TextDecoder().decode(run.stdout)) as {bounds:number[]}).bounds).toEqual([bound]);
});
