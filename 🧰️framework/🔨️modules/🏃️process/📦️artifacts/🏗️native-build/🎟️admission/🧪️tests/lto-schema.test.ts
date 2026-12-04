import {test,expect} from "bun:test";
import Ajv from "ajv";
import {unitKeyV1,unitKeyLtoV1,predictPeakBytesV1,startAdmissionBrokerV1} from "../🟦️.ts";
import {createConnection} from "node:net";
import requests from "./🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json";
test("actual rustc LTO separates unit keys and cold estimates",()=>{
 for(const name of ["AdmitRequestV1","CachedRequestV1"]){const field=(schema.definitions as any)[name].properties.lto;expect(field).toBeDefined();const validate=new Ajv().compile(field);for(const value of ["off","thin","other"])expect(validate(value)).toBe(true);for(const value of ["fat","no",true,null,0])expect(validate(value)).toBe(false);}
 const request={crate:"semio_os_flow_component",package:"semio-os-flow-component",target:"wasm32-unknown-unknown",crateTypes:["cdylib"],codegenUnits:16},off=unitKeyV1({...request,lto:"off"},"release"),thin=unitKeyV1({...request,lto:"thin"},"release+lto-off"),other=unitKeyV1({...request,lto:"other"},"release+lto-off");
 expect(unitKeyLtoV1(off)).toBe("off");expect(unitKeyLtoV1(thin)).toBeUndefined();expect(unitKeyLtoV1(other)).toBe("other");expect(new Set([off,thin,other]).size).toBe(3);
 expect(predictPeakBytesV1([],{kloc:0,component:[],lean:true})).toBe(3072*1048576);expect(predictPeakBytesV1([],{kloc:0,component:[],lean:false})).toBe(6144*1048576);
});


test("job release broker uses actual LTO for probes and cache records",async()=>{
 const MiB=1048576;let available=16384*MiB;const broker=await startAdmissionBrokerV1({physicalBytes:16384*MiB,parentMemoryAllowanceBytes:4096*MiB,history:new Map(),available:()=>available,warden:()=>"calm",cancels:()=>[]});broker.registerPass({id:"job:flow",profile:"release",target:"wasm32-unknown-unknown"});
 const unit={...requests.requests.valid[0],pass:"job:flow",crate:"semio_os_flow_component",package:"semio-os-flow-component",target:"wasm32-unknown-unknown",crateTypes:["cdylib"],primary:true,emitsLink:true,source:"/nonexistent/flow.rs",manifestDir:"/nonexistent",codegenUnits:16};
 const exchange=(value:object)=>new Promise<any>((accept,reject)=>{const socket=createConnection(broker.endpoint);socket.once("error",reject);socket.once("data",chunk=>{socket.destroy();accept(JSON.parse(String(chunk).split("\n")[0]!));});socket.write(JSON.stringify(value)+"\n");});
 try{
  const off=await exchange({...unit,op:"probe",lto:"off"}),thin=await exchange({...unit,op:"probe",lto:"thin"});expect(off.wait).toBe(false);expect(thin.wait).toBe(true);
  const other=await exchange({...unit,op:"probe",lto:"other"});expect(other.wait).toBe(true);available=4096*MiB;expect((await exchange({...unit,op:"probe",lto:"off"})).wait).toBe(true);available=16384*MiB;
  const cached=await exchange({...unit,op:"cached",lto:"off",cacheKey:"a".repeat(64),provenance:null});expect(cached.admitted).toBe(true);expect(broker.units().at(-1)?.key).toContain("|release+lto-off+cgu-16|");
 }finally{await broker.close();}
});
