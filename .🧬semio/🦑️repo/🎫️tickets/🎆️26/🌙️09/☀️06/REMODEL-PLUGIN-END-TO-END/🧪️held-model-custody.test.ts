import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";
import * as routing from "@semio-tech/process/routing";
import fixture from "./🧪️held-model-custody.json";

test("issued component model custody refuses fabricated, foreign and expired owners",async()=>{
 expect(fixture.checks).toEqual(["held","forged","sibling","expired","recheck-failure"]);
 const source=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts"),calls:string[]=[];
 const caps={};const envelope=routing.createScriptProcessEnvelope({version:1,owner:"test:held-model",maximumElapsedMilliseconds:20000},caps,Date.now());
 await routing.withScriptProcessEnvelope(envelope,async invocation=>{
  const root=routing.createIssuedResourceControlV1(invocation,"model-test",0),child=routing.createRequestedIssuedResourceControlV1(root,0),sibling=routing.createIssuedResourceControlV1(invocation,"other",0);
  let fail=false,expired:any,waiting:Promise<void>|undefined,pending:Promise<any>|undefined,releasePending:()=>void=()=>{};
  const model={control:root,recheck:async()=>{calls.push("recheck");if(waiting)await waiting;if(fail)throw Error("model changed")},intent:{mode:"release"}};
  const ports={requireIssuedResourceControlInvocationV1:routing.requireIssuedResourceControlInvocationV1,requireIssuedResourceControlDescendantV1:routing.requireIssuedResourceControlDescendantV1,checkResourceLeaseControl:()=>{},readComponentModelIntentV1:()=>model.intent,readNativeCallerAuthorityV1:()=>({original:{buildMode:"release"}}),requireComponentSourceV1:()=>undefined,sameCallerCheckoutV1:()=>true,withRepositoryCacheStoreV1:async(_w:any,_n:any,_i:any,_c:any,body:any)=>body({root:"/tmp",storage:{},control:root},root),withResolvedComponentModelV1:async(_p:any,_i:any,_s:any,body:any)=>body({},()=>{}),withRepositoryArtifactV1:async(_r:any,body:any)=>body({}),withRepositoryArtifactTaskV1:async(_r:any,_i:any,body:any)=>body({control:root}),readRetainedComponentModelV1:async()=>model};
  const api=await loadProductFunctionsV1(source,["withComponentModelV1","recheckHeldComponentModelV1"],ports);
  await api.withComponentModelV1("/tmp",invocation,{},root,async(held:any)=>{
   expired=held;await api.recheckHeldComponentModelV1(invocation,held,child);expect(calls).toEqual(["recheck"]);
   await expect(api.recheckHeldComponentModelV1(invocation,{...held},child)).rejects.toThrow();
   await expect(api.recheckHeldComponentModelV1(invocation,held,sibling)).rejects.toThrow();
   fail=true;await expect(api.recheckHeldComponentModelV1(invocation,held,child)).rejects.toThrow("model changed");fail=false;
   const gate=Promise.withResolvers<void>();waiting=gate.promise;pending=api.recheckHeldComponentModelV1(invocation,held,child).then(()=>null,(error:unknown)=>error);releasePending=()=>gate.resolve();
  });
  releasePending();expect(await pending).toBeInstanceOf(Error);
  await expect(api.recheckHeldComponentModelV1(invocation,expired,child)).rejects.toThrow();
 });
});
