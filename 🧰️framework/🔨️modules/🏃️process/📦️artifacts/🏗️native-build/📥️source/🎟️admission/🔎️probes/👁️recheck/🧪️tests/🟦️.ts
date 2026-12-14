import {mkdir,mkdtemp,realpath,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {test,expect} from "bun:test";
import {cargoSourceDiscoveryProbeV1} from "../../🟦️.ts";
import {recheckCargoSourceDiscoveryV1} from "../🟦️.ts";
import fixture from "../../🧪️tests/🔣️.json" with {type:"json"};

test("discovery is rechecked through physical paths against the original observed bytes",async()=>{
 const root=await mkdtemp(join(await realpath(tmpdir()),"cargo-probe-"));
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish(){},async yieldContinuation(){}};
 try{
  for(const [index,row] of fixture.cases.entries()){
   const file=join(root,String(index)),[original,current]=row.contents;
   const body=original===null?null:new TextEncoder().encode(original);
   if(current!==null)await writeFile(file,current);
   const recheck=recheckCargoSourceDiscoveryV1([cargoSourceDiscoveryProbeV1(file,body)],()=>root,control);
   if(row.refuses)await expect(recheck,row.id).rejects.toMatchObject({operation:"snapshot"});else await recheck;
  }
  const missingNested=join(root,"missing","module.rs");
  await recheckCargoSourceDiscoveryV1([cargoSourceDiscoveryProbeV1(missingNested,null)],()=>root,control);
  const appearedDirectory=join(root,"directory");
  await mkdir(appearedDirectory);
  await expect(recheckCargoSourceDiscoveryV1([cargoSourceDiscoveryProbeV1(appearedDirectory,null)],()=>root,control)).rejects.toThrow();
  const abort=new AbortController(),reason=Error("client cancelled");
  abort.abort(reason);
  await expect(recheckCargoSourceDiscoveryV1([],()=>root,{...control,signal:abort.signal})).rejects.toBe(reason);
 }finally{await rm(root,{recursive:true});}
});
