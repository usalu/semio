import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {stageArtifacts,requirePublishedArtifactGenerationV1} from "../../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("shrinking an owned artifact removes only retired empty directories before proof",async()=>{
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});
 const db=new Database(":memory:"),oracle=db.query("select not ?1 as accepted");
 try{for(const row of cases){
  expect(Boolean((oracle.get(Number(row.foreign)) as {accepted:number}).accepted)).toBe(row.accepted);
  const root=mkdtempSync(join(generated,"shrink-"));
  try{const source=join(root,"source"),destination=join(root,"output"),leases=join(root,"leases");writeFileSync(source,"contents");
   await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:shrink-publication",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
    const control=createIssuedResourceControlV1(invocation,"test:shrink-publication",0),base={control,leaseDirectory:leases};
    await stageArtifacts(destination,"owner",new Map([["old/deep/asset",source],["shared/old",source]]),base);
    mkdirSync(join(destination,"stale/empty/deep"),{recursive:true});
    if(row.foreign){mkdirSync(join(destination,"foreign"),{recursive:true});writeFileSync(join(destination,"foreign/keep"),"other");}
    let observed=false;
    const work=stageArtifacts(destination,"owner",new Map([["shared/new",source],["fresh/asset",source]]),{...base,onPublished:async(generation,proof)=>{observed=true;expect(requirePublishedArtifactGenerationV1(proof,invocation)).toEqual(generation);expect(generation.files.map(item=>item.path)).toEqual([".semio-artifact.json","fresh/asset","shared/new"]);}});
    if(row.accepted)await work;else await expect(work).rejects.toThrow("Published generation inventory changed");
    expect(observed).toBe(row.accepted);expect(existsSync(join(destination,"old"))).toBe(false);expect(existsSync(join(destination,"stale"))).toBe(false);
    if(row.foreign)expect(existsSync(join(destination,"foreign/keep"))).toBe(true);
   });
  }finally{rmSync(root,{recursive:true,force:true});}
 }}finally{db.close();}
});
