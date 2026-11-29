/** 📣️ Contract: a graph read declares the peak footprint it really held to its capacity grant, so the learned estimates of its class (and with them the next grant) follow the measured peak: every rise of the peak by `declareStepMegabytes` is declared once (a language-agnostic table in `🔣️.json` beside this file, equal to an independent CPython model), the grant keeps the largest declaration, and the gate of a process inside a granted run declares through the environment of that run.
 * @see ../../🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {hostNeedPathV1,newHostCapacityIdV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {FOOTPRINT_POLICY_V1,createFootprintGateV1,useEnvironmentGateV1,footprintGateV1,useFootprintGateV1} from "../../🟨️.mjs";

type Table={version:1;stepMegabytes:number;cases:{name:string;readings:number[];declared:number[]}[]};
const table=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8")) as Table,MB=1048576;
const gateOf=(declare:(megabytes:number)=>void,readings:number[])=>{
 let at=0;
 return {gate:createFootprintGateV1({grantBytes:()=>undefined,declare,meter:{bytes:()=>readings[at++]*MB,refresh:async()=>0,fresh:async()=>0,measured:()=>true,peakBytes:()=>0}}),readings};
};

const MODEL=`
import json,sys
doc=json.load(sys.stdin);out=[]
for case in doc["cases"]:
    peak=0;declared=0;rows=[]
    for reading in case["readings"]:
        peak=max(peak,reading)
        if peak>=declared+doc["stepMegabytes"]:
            declared=peak;rows.append(peak)
    out.append(rows)
print(json.dumps(out))
`;

test("the declared step equals the schema file and the table equals an independent CPython model",()=>{
 expect(FOOTPRINT_POLICY_V1.declareStepMegabytes).toBe(table.stepMegabytes);
 const model=spawnSync("python3",["-I","-c",MODEL],{input:JSON.stringify(table),encoding:"utf8"});
 expect(model.status).toBe(0);
 expect(JSON.parse(model.stdout)).toEqual(table.cases.map(one=>one.declared));
});

test("every footprint reading of the gate declares exactly the rises the table names",()=>{
 for(const one of table.cases){
  const seen:number[]=[],{gate}=gateOf(megabytes=>seen.push(megabytes),one.readings);
  for(let index=0;index<one.readings.length;index++)gate.footprintBytes();
  expect([one.name,seen]).toEqual([one.name,one.declared]);
  expect(gate.stats().declaredBytes).toBe((one.declared.at(-1)??0)*MB);
 }
});

test("a gate without a declaration port and a declaration that throws both keep measuring",()=>{
 const{gate}=gateOf(()=>{throw Error("no grant");},[300,600,900]);
 expect([gate.footprintBytes(),gate.footprintBytes(),gate.footprintBytes()]).toEqual([300*MB,600*MB,900*MB]);
 expect(gate.stats().peakBytes).toBe(900*MB);
 const plain=createFootprintGateV1({grantBytes:()=>undefined,meter:{bytes:()=>5000*MB,refresh:async()=>0,fresh:async()=>0,measured:()=>true,peakBytes:()=>0}});
 expect(plain.footprintBytes()).toBe(5000*MB);
 expect(plain.stats().declaredBytes).toBe(0);
});

test("the gate a granted run installs writes the largest declaration to the need file of its grant",()=>{
 const directory=mkdtempSync(join(tmpdir(),"declare-")),id=newHostCapacityIdV1(),environment={SEMIO_HOST_CAPACITY_GRANT:id,SEMIO_HOST_CAPACITY_DIRECTORY:directory},before=footprintGateV1();
 try{
  let declare:((megabytes:number)=>void)|undefined;
  const gate=useEnvironmentGateV1(environment,{read:()=>4096,bind:(_source,ports)=>{declare=ports?.declare;return undefined;}});
  expect(gate).toBeUndefined();
  expect(typeof declare).toBe("function");
  declare!(512);declare!(300);declare!(2048);declare!(1024);
  expect(readFileSync(hostNeedPathV1(directory,id),"utf8")).toBe("2048");
 }finally{useFootprintGateV1(before);rmSync(directory,{recursive:true,force:true});}
});
