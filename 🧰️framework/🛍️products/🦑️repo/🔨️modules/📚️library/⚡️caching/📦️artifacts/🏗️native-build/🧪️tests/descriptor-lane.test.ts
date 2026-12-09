import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve,relative,isAbsolute,sep,join} from "node:path";
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,realpathSync,rmSync} from "node:fs";
import fixture from "./descriptor-lane.json" with {type:"json"};
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";

test("descriptor lane identity requires its exact held cut and permits divergent live bytes",async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated"); mkdirSync(base,{recursive:true});
 const temp=mkdtempSync(join(base,"lane-")),root=resolve(temp,"workspace"), control={}, invocation={}, issued={}, db=new Database(":memory:");
 mkdirSync(join(root,"emitter"),{recursive:true});
 const f=(await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["descriptorEmitterLaneManifestV1"],{resolve,relative,isAbsolute,sep,realpathSync,refuseCachingV1:(_a:string,b:string)=>Error(b)})).descriptorEmitterLaneManifestV1;
 try { for(const row of fixture.cases){
  const source=resolve(temp,row.cut),manifest=resolve(source,"emitter/Cargo.toml"),cut=row.claim==="missing"?undefined:issued;
  mkdirSync(join(source,"emitter"),{recursive:true}); writeFileSync(manifest,"held source"); writeFileSync(join(root,"emitter/Cargo.toml"),row.drift?"divergent live":"held source");
  if(row.drift) expect(readFileSync(manifest,"utf8")).not.toBe(readFileSync(join(root,"emitter/Cargo.toml"),"utf8"));
  const verify=(i:unknown,c:unknown,k:unknown)=>{if(i!==invocation||c!==issued||k!==control||row.claim==="forged")throw Error("unissued cut");return {sourceRoot:row.claim==="wrong-root"?resolve("other"):source};};
  const expected=Boolean((db.query("select ?1='valid' ok").get(row.claim) as {ok:number}).ok);expect(expected).toBe(row.accepted);
  const run=()=>f(root,source,manifest,cut,invocation,control,verify);
  if(expected)expect(run()).toBe(resolve(root,"emitter/Cargo.toml"));else expect(run).toThrow();
 } } finally {db.close();rmSync(temp,{recursive:true,force:true});}
});

test("held mapping is confined to the two lane keys",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");
 expect(source.match(/manifest:lanePath/g)?.length).toBe(2);
 expect(source).toContain("withCargoArtifactPlanV1(path,args");
 expect(source).toContain("snapshotOnlyLawV1(root,options)");
 expect(source).toContain("publishedCargoArtifactDirectoryV1(store.storage.backing.root,identityPath,policy.mode)");
});
