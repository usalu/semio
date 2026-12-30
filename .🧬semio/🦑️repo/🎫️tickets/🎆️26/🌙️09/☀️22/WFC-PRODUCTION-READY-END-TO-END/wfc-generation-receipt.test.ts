import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {withTaskGenerationReceiptSetV1,recordTaskPublishedGenerationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/📬️receipts/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {stageArtifacts} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";

test("parent receipt records only live publication and rejects missing and forged proof",async()=>{
 const generated=resolve(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});const root=mkdtempSync(join(generated,"gr-"));
 try{const source=join(root,"s"),destination=join(root,"o"),leases=join(root,"l");writeFileSync(source,"fixture");
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:generation",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:generation",0),decl={producer:"test",graph:"a".repeat(64),outputs:[{path:destination,owner:"owner"}]};
  await expect(withTaskGenerationReceiptSetV1(invocation,control,root,decl,async()=>({exitCode:0}))).rejects.toThrow();
  await expect(withTaskGenerationReceiptSetV1(invocation,control,root,decl,async refs=>{await recordTaskPublishedGenerationV1(invocation,control,root,refs[0]!,{});return {exitCode:0};})).rejects.toThrow();
  const result=await withTaskGenerationReceiptSetV1(invocation,control,root,decl,async refs=>{await stageArtifacts(destination,"owner",new Map([["asset",source]]),{control,leaseDirectory:leases,onPublished:async(_generation,proof)=>recordTaskPublishedGenerationV1(invocation,control,root,refs[0]!,proof)});return {exitCode:0};});
  expect(result.receipt?.artifacts[0]).toMatchObject({path:destination,owner:"owner"});
 });}finally{rmSync(root,{recursive:true,force:true});}
});
