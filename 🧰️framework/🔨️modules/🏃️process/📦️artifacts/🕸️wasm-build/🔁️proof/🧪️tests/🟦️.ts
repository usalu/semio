import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {concurrentEditV1,concurrentEditOfV1} from "../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {withCargoCompilerInputsV1} from "../../../🏗️native-build/📥️inputs/🟦️.ts";
import {retryWasmSourceProofV1,createWasmCaptureDirectoriesV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("proof retry retires the tracked attempt before fresh admission and publishes only a proven attempt",async()=>{
 const sql=new Database(":memory:"),root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"wasm-proof-")),path=join(root,"source.rs");
 try{for(const row of fixture.cases){
  writeFileSync(path,fixture.initial);let calls=0,published=0;const admitted:string[]=[],events:string[]=[],stop=new AbortController(),terminal=row.effect.endsWith("-edit")?concurrentEditV1("bytes","/fixture/other.rs",undefined,"build"):Error(row.effect);
  let failure:unknown;
  try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:wasm-proof",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"test:wasm-proof",0,stop.signal);
   await retryWasmSourceProofV1(control,async()=>{
    calls++;let proof:ReturnType<typeof concurrentEditV1>|undefined;
    await withCargoCompilerInputsV1({manifest:"/fixture/Cargo.toml",cwd:"/fixture",arguments:["build"],environment:{},control},undefined,async actual=>{
     const result=await actual.withWriter(async()=>{
      admitted.push(readFileSync(path,"utf8"));events.push("admit:"+calls);
      if(row.effect.startsWith("compiler"))throw terminal;
      if(row.effect==="cancel"){stop.abort(terminal);throw terminal;}
      if((row.effect==="changed"&&calls===1)||row.effect==="always"||row.effect==="cleanup")writeFileSync(path,fixture.edited+((row.effect==="always")?calls:""));
      if(readFileSync(path,"utf8")!==admitted.at(-1))return concurrentEditV1("bytes",path,undefined,"build");
      return undefined;
     });
     events.push("writer-retired:"+calls);
     if(result){proof=result;return;}
     published++;events.push("publish:"+calls);if(row.effect.startsWith("consumer"))throw terminal;
    });
    events.push("attempt-retired:"+calls);
    if(row.effect==="cleanup")throw terminal;
    return proof;
   },{sleep:async()=>{},onRetry:()=>{},modifiedAgeMs:()=>undefined});
  });}catch(error){failure=error;}
  const oracle=sql.query("select case ? when 'changed' then 2 when 'always' then 4 else 1 end attempts, case when ? in ('changed','unchanged','consumer','consumer-edit') then 1 else 0 end published").get(row.effect,row.effect) as {attempts:number;published:number};
  expect([calls,published]).toEqual([oracle.attempts,oracle.published]);expect([calls,published]).toEqual([row.attempts,row.published]);
  if(row.effect==="always")expect(concurrentEditOfV1(failure)?.rank).toBe(3);
  else if(!["changed","unchanged"].includes(row.effect))expect(failure).toBe(terminal);
  else expect(failure).toBeUndefined();
  if(row.effect==="changed"){expect(admitted).toEqual([fixture.initial,fixture.edited]);expect(events).toEqual(["admit:1","writer-retired:1","attempt-retired:1","admit:2","writer-retired:2","publish:2","attempt-retired:2"]);}
 }}finally{sql.close();rmSync(root,{recursive:true,force:true});}
},60000);

test("producer gates retry on direct proof before package consumption and after cleanup",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),positions=["await retryWasmSourceProofV1(control,async()=>", "proof=await withCargoCompilerInputsV1(", "await actual.withWriter(", "await port.admit(", "await held.prove(", "error instanceof ConcurrentEditErrorV1&&error.rank===2", 'if("proof" in produced)return produced.proof;', "await consumeProducedWasmPackageV1(", "return proof;"] .map(text=>source.indexOf(text));
 expect(positions.every((at,index)=>at>=0&&(index===0||at>positions[index-1]!))).toBe(true);
});

test("capture allocation retires its first directory when its second allocation fails",()=>{
 const allocation=Error("allocation"),cleanup=Error("cleanup"),events:string[]=[];let calls=0;
 const make=(path:string)=>{events.push("make:"+path);if(++calls===2)throw allocation;return "cargo";};
 expect(()=>createWasmCaptureDirectoriesV1("root",{make,remove:path=>{events.push("remove:"+path);}})).toThrow(allocation);
 expect(events).toEqual(["make:"+join("root","wasm-cargo-"),"make:"+join("root","wasm-package-"),"remove:cargo"]);
 calls=0;expect(()=>createWasmCaptureDirectoriesV1("root",{make,remove:()=>{throw cleanup;}})).toThrow(cleanup);
});
