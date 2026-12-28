/** 🧭️ A cold native bin link of a declared peak class is priced at that measured peak, not at the generic final-link budget. */
import{expect,test}from"bun:test";
import{ADMISSION_POLICY_V1,predictPeakBytesV1,recordedUnitPeakBytesV1,unitBudgetMegabytesV1}from"../../🟦️.ts";

const mebi=1048576;
const packer={package:"semio-framework-canvas-font-assets",crate:"pack_typst_font_assets",crateTypes:["bin"]};
const key="semio-framework-canvas-font-assets@pack_typst_font_assets|host|prototype+lto-off+cgu-256|bin";

test("the font asset packer has a declared class of 114 MB",()=>{
 expect(recordedUnitPeakBytesV1(packer)).toBe(114*mebi);
});

test("its cold forecast fits a 768 MB grant while an undeclared bin is still priced at the final budget",()=>{
 const declared=predictPeakBytesV1([recordedUnitPeakBytesV1(packer)!],{kloc:0,component:null});
 expect(declared).toBeLessThan(768*mebi);
 expect(unitBudgetMegabytesV1(ADMISSION_POLICY_V1.unitCeiling,key)).toBeGreaterThanOrEqual(4096);
 expect(recordedUnitPeakBytesV1({...packer,crate:"undeclared"})).toBeUndefined();
});

import wasmFixture from "./wasm.json";
test("measured wasm link matches exact package crate target and profile",()=>{for(const row of wasmFixture.cases)expect(recordedUnitPeakBytesV1(row,row.profile),row.id).toBe(row.megabytes===null?undefined:row.megabytes*mebi);});

import { Database } from "bun:sqlite";
import { createConnection } from "node:net";
import { startAdmissionBrokerV1, unitKeyV1, type AdmitRequestV1 } from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json";
test("measured class lookup agrees with independent SQLite exact matching",()=>{
 const db=new Database(":memory:");
 try {
  for(const row of wasmFixture.cases){
   const expected=db.query("select case when ?1='semio-os-node-graph-component' and ?2='semio_os_node_graph_component' then 1024 when ?1='semio-os-flow-component' and ?2='semio_os_flow_component' then 1792 end value where ?3='wasm32-unknown-unknown' and ?4='release+lto-off+cgu-16' and ?5='cdylib'").get(row.package,row.crate,row.target,row.profile,row.crateTypes[0]) as {value:number|null}|null;
   expect(recordedUnitPeakBytesV1(row,row.profile),row.id).toBe(expected?.value==null?undefined:expected.value*mebi);
  }
 }finally{db.close();}
});
test("real broker consumes the matching wasm class with its ordinary margin",async()=>{
 const base=requests.requests.valid[0]! as unknown as AdmitRequestV1;
 const row=wasmFixture.cases[0]!, pass={id:"measured-wasm",profile:"release",target:row.target};
 const request:AdmitRequestV1={...base,package:row.package,crate:row.crate,crateTypes:row.crateTypes,target:row.target,pass:pass.id,primary:true,emitsLink:true,lto:"off",codegenUnits:16,pid:1};
 expect(unitKeyV1(request,pass.profile)).toContain(row.profile);
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*mebi,history:new Map(),parentMemoryAllowanceBytes:4096*mebi,available:()=>16*1024*mebi,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 const socket=createConnection(broker.endpoint);
 try{
  const verdict=await new Promise<Record<string,unknown>>((resolve,reject)=>{let text="";socket.setTimeout(15000,()=>reject(Error("timeout")));socket.on("error",reject);socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));socket.on("data",chunk=>{text+=chunk;for(const line of text.split("\n").slice(0,-1)){const value=JSON.parse(line);if(value.op==="verdict"&&value.admitted)resolve(value)}})});
  expect(verdict).toMatchObject({op:"verdict",admitted:true});
  expect(broker.stats().predictedRunningBytes).toBe(predictPeakBytesV1([1024*mebi],{kloc:0,component:null}));
 }finally{socket.destroy();await broker.close();}
},30000);
