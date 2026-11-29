/** 🫀️ Contract: the gate of the graph parent admits by the LIVE bytes (managed plus external plus native buffers, read after the collection it triggers), never by the physical footprint, which only ratchets up under macOS and so kept every owner queued behind memory that was already free; the footprint is reported beside it. The decision table equals an independent CPython model; time and memory are injected, nothing here reads the clock or the host.
 * @see ../../🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {createFootprintGateV1,liveBytesV1,bindProcessGateV1,useFootprintGateV1} from "../../🟨️.mjs";

type Table={version:1;grantMegabytes:number;softPercent:number;hardPercent:number;cases:{name:string;footprint:number;live:number;live_basis:string;footprint_basis:string}[];liveVectors:{heapUsed:number;external:number;arrayBuffers:number|null;heapSize:number|null;live:number}[]};
const table=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8")) as Table,MB=1048576,GRANT=table.grantMegabytes*MB;
const clock=()=>{let at=0;return{now:()=>at,sleep:async(milliseconds:number)=>{at+=milliseconds;}};};
const meterOf=(footprint:()=>number)=>({bytes:footprint,refresh:async()=>footprint(),fresh:async()=>footprint(),measured:()=>true,peakBytes:()=>0});

const MODEL=`
import json,sys
doc=json.load(sys.stdin);g=doc["grantMegabytes"];out=[]
def decide(x):
    share=x*100/g
    return "wait" if share>=doc["hardPercent"] else "settle" if share>=doc["softPercent"] else "run"
for case in doc["cases"]:
    out.append([decide(case["live"]),decide(case["footprint"])])
vec=[]
for v in doc["liveVectors"]:
    managed=v["heapSize"] if v["heapSize"] is not None else v["heapUsed"]+v["external"]
    vec.append(managed+max(0,(v["arrayBuffers"] or 0)-v["external"]))
print(json.dumps({"cases":out,"vectors":vec}))
`;

test("the decision table and the live-bytes vectors equal an independent CPython model",()=>{
 const model=spawnSync("python3",["-I","-c",MODEL],{input:JSON.stringify(table),encoding:"utf8"});
 expect(model.status).toBe(0);
 const expected=JSON.parse(model.stdout) as {cases:string[][];vectors:number[]};
 expect(expected.cases).toEqual(table.cases.map(one=>[one.live_basis,one.footprint_basis]));
 expect(expected.vectors).toEqual(table.liveVectors.map(one=>one.live));
 table.liveVectors.forEach(one=>expect(liveBytesV1(()=>({heapUsed:one.heapUsed,external:one.external,...(one.arrayBuffers===null?{}:{arrayBuffers:one.arrayBuffers})}),()=>one.heapSize??undefined)).toBe(one.live));
});

test("with a footprint far above the grant the live gate admits at once, the footprint gate (control) waits, and both figures are counted",async()=>{
 const one=table.cases[0]!,time=clock();
 const live=createFootprintGateV1({basis:"live",live:()=>one.live*MB,meter:meterOf(()=>one.footprint*MB),grantBytes:()=>GRANT,release:()=>{throw Error("nothing to collect below soft");},sleep:time.sleep,now:time.now});
 expect(await live.admit()).toBe("run");
 expect(live.admissionBytes()).toBe(one.live*MB);expect(live.headroomBytes()).toBeGreaterThan(0);
 expect(live.stats().peakLiveBytes).toBe(one.live*MB);expect(live.stats().peakBytes).toBe(one.footprint*MB);
 const footprint=createFootprintGateV1({live:()=>one.live*MB,meter:meterOf(()=>one.footprint*MB),grantBytes:()=>GRANT,release:()=>undefined,sleep:time.sleep,now:time.now});
 expect(await footprint.admit()).toBe("wait");expect(footprint.headroomBytes()).toBeLessThan(0);
});

test("every row of the table decides the same on both bases, and a settle reads the live bytes again after the collection",async()=>{
 for(const one of table.cases){
  const time=clock();
  const gate=createFootprintGateV1({basis:"live",live:()=>one.live*MB,meter:meterOf(()=>one.footprint*MB),grantBytes:()=>GRANT,release:()=>undefined,sleep:time.sleep,now:time.now,heapCensus:async()=>undefined});
  const verdict=await gate.admit();
  expect([one.name,verdict]).toEqual([one.name,one.live_basis]);
 }
 const time=clock();let live=900*MB,released=0;
 const gate=createFootprintGateV1({basis:"live",live:()=>live,meter:meterOf(()=>12100*MB),grantBytes:()=>GRANT,release:()=>{released++;live=200*MB;},sleep:time.sleep,now:time.now,heapCensus:async()=>undefined});
 expect(await gate.admit()).toBe("run");expect(released).toBe(1);expect(gate.stats().peakBytes).toBe(12100*MB);expect(gate.stats().peakLiveBytes).toBe(900*MB);
});

test("a live gate that cannot get below the hard limit waits in bounded steps, says both figures in both languages and stops waiting when the live bytes fall",async()=>{
 const time=clock(),lines:string[]=[];let live=990*MB;
 const gate=createFootprintGateV1({basis:"live",live:()=>live,meter:meterOf(()=>12100*MB),grantBytes:()=>GRANT,release:()=>undefined,sleep:time.sleep,now:time.now,report:line=>lines.push(line),heapCensus:async()=>undefined,environment:{SEMIO_LANGUAGE:"en,de"}});
 expect(await gate.admit()).toBe("wait");expect(gate.stats().waitedMilliseconds).toBeLessThanOrEqual(20000);
 expect(lines.some(line=>line.includes("990 MB live")&&line.includes("footprint 12100 MB"))).toBe(true);
 expect(lines.some(line=>line.includes("990 MB lebend")&&line.includes("Fußabdruck 12100 MB"))).toBe(true);
 const calm=createFootprintGateV1({basis:"live",live:()=>live,meter:meterOf(()=>12100*MB),grantBytes:()=>GRANT,release:()=>undefined,sleep:async milliseconds=>{time.sleep(milliseconds);live=300*MB;},now:time.now,heapCensus:async()=>undefined});
 live=990*MB;expect(await calm.admit()).toBe("run");
});

test("the gate bound to a grant for a parent admits by live bytes, the default basis of the process gate",()=>{
 const gate=bindProcessGateV1(()=>({handle:{reservedMegabytes:1000}}),{trace:()=>undefined,write:()=>undefined});
 try{expect(gate!.basis).toBe("live");}finally{gate!.stop();useFootprintGateV1(undefined);}
});
