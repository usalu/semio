import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {createCheckoutTestsV1} from "../👷️worker/🟦️.ts";
import type {CheckoutTestReplicaV1} from "../🧭️replica/🟦️.ts";
import type {CheckoutTestCutV1} from "../📐️policy/🟦️.ts";

/** 🕰️ Contract: the worker that waits for a replica that is behind writes what it waits for while it waits (`waitNote`), and refuses with the same detail afterwards; a replica that already holds the revision writes nothing. */
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const cut=(segment:number,bytes:number):CheckoutTestCutV1=>({"g1-m01":{segment,bytes}});
const replica=(own:Partial<CheckoutTestReplicaV1>):CheckoutTestReplicaV1=>({origin:"g1-m06",cut:async()=>cut(2,50),ready:async()=>({ready:true,detail:"ready"}),digest:()=>sha("file"),...own});
const request=()=>new TextEncoder().encode(JSON.stringify({version:1,nonce:"1".repeat(32),file:"a/b.ts",fileSha256:sha("file"),cut:cut(2,40),language:"de",budgetSeconds:60}));

test("a worker behind the cut writes the missing cursors while it waits and refuses with them",async()=>{
 let clock=0;const lines:string[]=[];
 const tests=createCheckoutTestsV1({root:"/checkout",replica:replica({cut:async()=>cut(1,10)}),repo:"/bin/repo",environment:{PATH:"/bin"},waitMilliseconds:3000,pollMilliseconds:1000,now:()=>clock,sleep:async milliseconds=>{clock+=milliseconds;},waitNote:line=>lines.push(line)});
 const answer=await tests.begin(request(),new AbortController().signal);
 expect(answer).toMatchObject({kind:"refuse",reason:"replica-behind"});
 expect(lines[0]).toBe("[replica] waiting 0s for the replica to reach the cut of the requester: g1-m01 2:40 > 1:10 (3s left)");
 expect(lines.length).toBe(1);
 expect(JSON.stringify(answer)).toContain("g1-m01 2:40 > 1:10");
});

test("a replica that holds the revision writes no wait line",async()=>{
 const lines:string[]=[];
 const tests=createCheckoutTestsV1({root:"/checkout",replica:replica({}),repo:"/bin/repo",environment:{PATH:"/bin"},waitMilliseconds:1000,pollMilliseconds:1001,waitNote:line=>lines.push(line)});
 expect((await tests.begin(request(),new AbortController().signal)).kind).toBe("run");
 expect(lines).toEqual([]);
});

test("an offloaded test run says that it is on a worker, so the test ban list holds there",async()=>{
 const tests=createCheckoutTestsV1({root:"/checkout",replica:replica({}),repo:"/bin/repo",environment:{PATH:"/bin"},waitMilliseconds:1000,pollMilliseconds:1001,waitNote:()=>{}});
 const answer=await tests.begin(request(),new AbortController().signal);
 expect(answer.kind==="run"?answer.env.SEMIO_TEST_PLACE:undefined).toBe("worker");
});
