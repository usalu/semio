/** 🚑️ Contract: a checkout test worker whose `test-file` runs write no verdict three times in a row refuses test files for 15 minutes. */
import {expect,test} from "bun:test";
import {createCheckoutTestsV1} from "../../👷️worker/🟦️.ts";

const cut={"g1-m01":{segment:2,bytes:50}},sha="a".repeat(64);
const request=new TextEncoder().encode(JSON.stringify({version:1,nonce:"1".repeat(32),file:"a/b.ts",fileSha256:sha,cut,language:"de",budgetSeconds:60}));

test("three runs without a verdict take the worker out, and it returns after 15 minutes",async()=>{
 let clock=1000;
 const worker=createCheckoutTestsV1({root:"/checkout",replica:{origin:"g1-m06",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),digest:()=>sha} as never,repo:"/bin/repo",environment:{},now:()=>clock,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{}});
 const run=async()=>{
  const begun=await worker.begin(request,new AbortController().signal);
  if(begun.kind==="run")await begun.finish({exitCode:1,stdout:new Uint8Array(),stderr:new Uint8Array()});
  return begun;
 };
 for(let at=0;at<3;at++){expect((await run()).kind).toBe("run");clock+=1000;}
 expect(await run()).toMatchObject({kind:"refuse",reason:"not-ready",momentary:true});
 clock+=900_000;
 expect((await run()).kind).toBe("run");
});
