import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./capability.json";
import {nativeLeaseCapabilityResultV1,nativeLeaseEnvironmentV1,requireNativeLeaseCapabilityV1} from "../🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "@semio-tech/process/routing";

test("native lease capability requires the exact harmless refusal",()=>{
 const oracle=new Ajv().compile({type:"object",additionalProperties:false,required:["type","reason"],properties:{type:{const:"refused"},reason:{const:"cargo.native-lease-invalid-request"}}});
 const expected=(row:typeof fixture.valid)=>{try{return row.status===2&&row.signal===null&&row.stderr===""&&oracle(JSON.parse(row.stdout))===true&&row.stdout.trim()===JSON.stringify(JSON.parse(row.stdout));}catch{return false;}};
 for(const row of [fixture.valid,fixture.alternate]){expect(expected(row)).toBe(true);expect(nativeLeaseCapabilityResultV1(row)).toBe(expected(row));}
 for(const row of fixture.invalid){expect(expected(row)).toBe(false);expect(nativeLeaseCapabilityResultV1(row)).toBe(expected(row));}
});

test("nested lease preserves the selected implementation",()=>{
 for(const [mode,expected] of [["promote","sealed"],["PROMOTE","sealed"],["sealed","sealed"],["live","live"],[undefined,undefined]] as const){
  const environment={SEMIO_REPO_SEAL:mode,SEMIO_SEALED_PARTITION_PIN:"held"};
  expect(nativeLeaseEnvironmentV1(environment)).toEqual({SEMIO_REPO_SEAL:expected,SEMIO_SEALED_PARTITION_PIN:"held"});
  expect(environment.SEMIO_REPO_SEAL).toBe(mode);
 }
});

test("capability probe supplies the native lease contract",async()=>{
 let line:(value:string)=>void=()=>{},close:(code:number)=>void=()=>{};
 await requireNativeLeaseCapabilityV1("/workspace","/store","de",{},request=>{
  expect(request).toEqual({directory:"/workspace",args:["cache","cargo-unit-hashes-lease","--store=/store","--language=de"]});
  return {onLine:handler=>{line=handler;},onReport:()=>{},onClose:handler=>{close=handler;},kill:()=>{},send:value=>{
   expect(value).toBe('{"type":"capability"}');
   line('{"type":"refused","reason":"cargo.native-lease-invalid-request"}');close(2);
  }};
 });
});

test("unavailable lease launcher and cancellation refuse before preparation",async()=>{
 const abort=new AbortController(),reason=Error("cancelled capability probe");abort.abort(reason);
 await expect(requireNativeLeaseCapabilityV1("/unused","/store","en",{signal:abort.signal} as never)).rejects.toBe(reason);
 const previous=process.env.SEMIO_REPO_BINARY,language=process.env.SEMIO_LANGUAGE;
 process.env.SEMIO_REPO_BINARY="/semio-absent-native-lease-launcher";process.env.SEMIO_LANGUAGE="en";
 try{
  const envelope=createScriptProcessEnvelope({version:1,owner:"test:lease-capability",maximumElapsedMilliseconds:10000},{},Date.now());
  await expect(withScriptProcessEnvelope(envelope,invocation=>requireNativeLeaseCapabilityV1("/unused","/store","en",createIssuedResourceControlV1(invocation,"test:lease-capability",10000)))).rejects.toThrow();
 }finally{if(previous===undefined)delete process.env.SEMIO_REPO_BINARY;else process.env.SEMIO_REPO_BINARY=previous;if(language===undefined)delete process.env.SEMIO_LANGUAGE;else process.env.SEMIO_LANGUAGE=language;}
});
