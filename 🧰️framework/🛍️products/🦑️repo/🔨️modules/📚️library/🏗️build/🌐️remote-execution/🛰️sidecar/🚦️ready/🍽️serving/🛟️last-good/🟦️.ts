/** 🛟️ Contract: a worker behind its tree keeps serving from a held group exactly the requests whose tools it carries, a burst of edits costs one promotion that each worker starts at its own moment, a failed promotion leaves the held group serving and says since when; decisions equal an independent model. */
import {expect,setDefaultTimeout,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createCheckoutTestPinnedStateV1} from "../../../../🚀️offload/🔬️checkout-test/🪢️pinned/🟦️.ts";
import {createImplementationFlightV1,implementationPromotionDueV1,implementationPromotionOffsetV1} from "../../../../🚀️offload/🔬️checkout-test/🛫️flight/🟦️.ts";
import {toolSourcesDigestV1} from "../../../../🚀️offload/🔬️checkout-test/🧷️tool-sources/🟦️.ts";
import {createCheckoutTestsV1} from "../../../../🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";
import {checkoutBehindActionV1,checkoutServesV1,CHECKOUT_SERVES_POLICY_V1} from "../../../../🚀️offload/🔬️checkout-test/🍽️serves/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

setDefaultTimeout(20_000);
const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),signal=new AbortController().signal;
const rule=(offsetMilliseconds:number)=>({quietMilliseconds:vectors.debounce.quietMilliseconds,maximumMilliseconds:vectors.debounce.maximumMilliseconds,offsetMilliseconds});

const selection=async():Promise<(string|null)[]>=>{
 const stored=vectors.groups.map(group=>({digest:group.digest,door:group.digest,kernels:group.kernels,pointers:["door",...group.kernels].map(entry=>({entry,digest:group.digest}))}));
 const port=createCheckoutTestPinnedStateV1("/root",{stored:()=>stored,needed:()=>vectors.needed,sources:pointers=>(vectors.groups.find(group=>group.digest===pointers[0]!.digest)!.sources as Record<string,string>)[pointers.map(row=>row.entry).sort().join(" ")],pin:digest=>({token:digest,door:digest}),alive:()=>true,release:()=>{}});
 const chosen:(string|null)[]=[];
 for(const row of vectors.selection)chosen.push((await port.previous("cut",signal,row.wanted,row.need===null?undefined:row.need as "any"))?.state??null);
 return chosen;
};

const burst=async():Promise<number[]>=>{
 let now=0,seen=0;const promoted:number[]=[],plan=vectors.burst,edits=()=>plan.editsAtSeconds.filter(at=>at*1000<=now).length;
 let sealed=0;
 const flight=createImplementationFlightV1({now:()=>now,debounce:rule(0),inputs:()=>String(edits()),prove:async()=>sealed===edits()?{exact:true}:{exact:false,reason:"source",detail:"edited"},async promote(){promoted.push(now/1000);sealed=edits();return{ready:true,detail:""};}});
 for(let at=0;at<=plan.untilSeconds;at+=plan.stepSeconds){now=at*1000;seen=edits();await flight.promote(`{"step":${at},"edits":${seen}}`,signal,false,true);}
 return promoted;
};

const decisions=async()=>({
 identity:vectors.identity.map(row=>toolSourcesDigestV1(row.files)===toolSourcesDigestV1(row.equals)),
 selection:await selection(),
 due:vectors.due.map(row=>implementationPromotionDueV1(row,row.nowMs,rule(row.offsetMs))),
 offsets:vectors.origins.map(origin=>implementationPromotionOffsetV1(origin,vectors.debounce.spreadMilliseconds)),
 burst:await burst(),
 behind:vectors.behind.map(checkoutBehindActionV1),
});

test("the decisions of a worker that is behind are those of the vectors",async()=>{
 const made=await decisions();
 expect(made.identity).toEqual(vectors.identity.map(row=>row.same));
 expect(made.selection).toEqual(vectors.selection.map(row=>row.group));
 expect(made.due).toEqual(vectors.due.map(row=>row.due));
 expect(made.burst).toEqual([vectors.burst.promotedAtSeconds]);
 expect(made.burst).toHaveLength(vectors.burst.promotions);
 expect(made.behind).toEqual(vectors.behind.map(row=>row.action) as typeof made.behind);
});

test("the workers of the fleet promote in different minutes",()=>{
 const offsets=vectors.origins.map(origin=>implementationPromotionOffsetV1(origin,vectors.debounce.spreadMilliseconds));
 expect(new Set(offsets).size).toBe(offsets.length);
 expect(new Set(offsets.map(offset=>Math.floor(offset/60_000))).size).toBeGreaterThan(1);
 expect([vectors.debounce.quietMilliseconds,vectors.debounce.maximumMilliseconds,vectors.debounce.spreadMilliseconds]).toEqual([CHECKOUT_SERVES_POLICY_V1.promotionQuietMilliseconds,CHECKOUT_SERVES_POLICY_V1.promotionMaximumMilliseconds,CHECKOUT_SERVES_POLICY_V1.promotionSpreadMilliseconds]);
});

test.skipIf(!python)("the independent model decides alike",async()=>{
 const child=Bun.spawn([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe"});
 expect(JSON.parse(await new Response(child.stdout).text())).toEqual(await decisions());
});

test("a failed promotion leaves the held group serving and says since when and which file is missing",async()=>{
 let now=1_000_000;
 const flight=createImplementationFlightV1({now:()=>now,prove:async()=>({exact:false,reason:"source",detail:"edited"}),promote:async()=>({ready:false,detail:"Cannot find module",fault:{kind:"bundle",kernel:null,at:null,file:"📦️new-file.ts",error:"Cannot find module"}})});
 await flight.promote("cut",signal);
 now+=90_000;
 const behind=flight.behind!()!,verdict=checkoutServesV1({implementation:flight.observe("cut")!,previous:{state:"a".repeat(64),serves:true,...behind},readiness:null,job:null,nowMs:now});
 expect([verdict.serves,verdict.reason]).toEqual([true,"previous"]);
 expect(verdict.en).toContain("behind for 90 s");expect(verdict.en).toContain("📦️new-file.ts");expect(verdict.de).toContain("seit 90 s zurück");expect(verdict.de).toContain("📦️new-file.ts");
});

const began=(others:boolean)=>{
 let finish!:(answer:{ready:boolean;detail:string})=>void,promoting=false;
 const done=new Promise<{ready:boolean;detail:string}>(accept=>{finish=accept;});
 const checkout=createCheckoutTestsV1({root:"/root",repo:"repo",environment:{},replica:{origin:"g1-m11",cut:async()=>undefined,ready:async()=>({ready:true,detail:""}),digest:()=>undefined} as never,previous:async()=>undefined,
  implementation:{others:async()=>others,promote:()=>{promoting=true;return done;},prove:async()=>({exact:false,reason:"source",detail:"edited"}),observe:()=>promoting?{state:"promoting",sinceMs:0}:undefined,checked:async()=>undefined,subscribe:()=>()=>{}}});
 return {answer:checkout.begin(new TextEncoder().encode("{}"),signal),finish};
};

test("a worker behind a job refuses it at once with its own reason when another worker serves",async()=>{
 expect(await began(true).answer).toMatchObject({kind:"refuse",reason:"implementation-behind"});
});

test("a worker behind a job waits for its promotion when no other worker serves",async()=>{
 const run=began(false);let answered=false;
 void run.answer.then(()=>{answered=true;});
 await Bun.sleep(50);
 expect(answered).toBe(false);
 run.finish({ready:false,detail:"blocked"});
 expect(await run.answer).toMatchObject({kind:"refuse",reason:"not-ready"});
});
