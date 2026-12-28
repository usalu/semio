import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {stageArtifacts,requirePublishedArtifactGenerationV1,requireSettledArtifactGenerationV1} from "../../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("settled observation follows successful final inspection under the original invocation",async()=>{
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/🗑️generated");mkdirSync(generated,{recursive:true});
 const db=new Database(":memory:"),oracle=db.query("select ?1 = \"none\" as expected");
 try{for(const row of cases){
  expect(Boolean((oracle.get(row.fault) as {expected:number}).expected),row.name).toBe(row.settled);
  const root=mkdtempSync(join(generated,"settled-"));
  try{const source=join(root,"source"),destination=join(root,"output"),leases=join(root,"leases");writeFileSync(source,"original");
   await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:settled-publication",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
    const control=createIssuedResourceControlV1(invocation,"test:settled-publication",0),files=new Map([["asset",source]]),base={control,leaseDirectory:leases,immutable:row.reuse};
    if(row.reuse)await stageArtifacts(destination,"owner",files,base);
    let provisional:unknown,settled:unknown;
    const run=stageArtifacts(destination,"owner",files,{...base,onPublished:async(_generation,proof)=>{provisional=proof;expect(requirePublishedArtifactGenerationV1(proof,invocation).path).toBe(destination);expect(()=>requireSettledArtifactGenerationV1(proof,invocation)).toThrow();if(row.fault==="throw")throw Error("callback failure");if(row.fault==="change")writeFileSync(join(destination,"asset"),"changed")},onSettled:async(generation,proof)=>{settled=proof;expect(generation.path).toBe(destination);expect(requireSettledArtifactGenerationV1(proof,invocation)).toEqual(generation);expect(()=>requireSettledArtifactGenerationV1(proof,{} as never)).toThrow()}});
    if(row.settled)await run;else await expect(run).rejects.toThrow();
    expect(settled!==undefined,row.name).toBe(row.settled);expect(provisional).toBeDefined();if(settled)expect(()=>requireSettledArtifactGenerationV1(settled,invocation)).toThrow();
   });
  }finally{rmSync(root,{recursive:true,force:true})}
 }}finally{db.close()}
});
