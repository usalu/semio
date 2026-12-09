import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createCheckoutTestsV1}from"../../../../🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";
import type{CheckoutTestReplicaV1}from"../../../../🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts";
import{readLauncherRefusalV1}from"../../🟦️.ts";
import{writeLauncherRefusalV1}from"../../🟦️.ts";

/** 🩹️ Contract: a worker that cannot bring its sealed implementation to its replica leaves the refusal where the readiness loop reads it, before it answers; a worker that can leaves nothing.
 * @see ../../🟦️.ts */
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const replica={cut:async()=>[],ready:async()=>({ready:true,detail:"ready"}),digest:()=>"x"} as unknown as CheckoutTestReplicaV1;

test("the refusal of the implementation is written for the readiness loop and still answered bilingually",async()=>{
 const root=mkdtempSync(join(tmpdir(),"launcher-worker-"));scratch.push(root);
 const detail="exact managed workspace Source binding required";
 const tests=createCheckoutTestsV1({root,replica,repo:"/bin/repo",environment:{PATH:"/bin"},implementation:async()=>({ready:false,detail}),refused:message=>writeLauncherRefusalV1(root,message,7)});
 const answer=await tests.begin(new TextEncoder().encode("{}"),new AbortController().signal);
 expect(answer).toMatchObject({kind:"refuse"});
 expect((answer as {message:string}).message).toContain("could not be promoted");
 expect(readLauncherRefusalV1(root,7)).toEqual({atMs:7,message:detail});
});

test("a worker whose implementation is promoted leaves no refusal",async()=>{
 const root=mkdtempSync(join(tmpdir(),"launcher-worker-"));scratch.push(root);
 const tests=createCheckoutTestsV1({root,replica,repo:"/bin/repo",environment:{PATH:"/bin"},implementation:async()=>({ready:true,detail:""}),refused:message=>writeLauncherRefusalV1(root,message,7)});
 await tests.begin(new TextEncoder().encode("{}"),new AbortController().signal).catch(()=>undefined);
 expect(readLauncherRefusalV1(root,7)).toBeNull();
});
