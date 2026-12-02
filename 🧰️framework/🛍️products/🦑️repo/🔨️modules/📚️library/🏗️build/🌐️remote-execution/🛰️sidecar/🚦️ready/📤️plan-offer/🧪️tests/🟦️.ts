import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{PLAN_OFFER_POLICY_V1 as P,offerPlanV1,planOfferDecisionV1,planOfferLineV1,planOfferLimitMegabytesV1}from"../🟦️.ts";
import exchange from"../../../../../🕸️graph/📥️load/🤝️selected-exchange/🧬️schema/🔣️.json"with{type:"json"};
import texts from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🔣️.json"with{type:"json"};

/** 📤️ Contract: a plan stage whose own read peaked at or above the memory bound of a publication gets one lean dry run that offers the sealed plan; every other stage, and a stage without a port, gets none; the offer never changes the verdict of the stage and is told in both languages.
 * @see ../🟦️.ts */
const oracle=(payload:unknown)=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"decide",JSON.stringify(payload)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const plan={stage:"workspace",kind:"repo",arguments:["run-many","--projects=a","--targets=build"],peakMegabytes:8328,ceilingMegabytes:6553};
const run=async(over:Partial<Parameters<typeof offerPlanV1>[0]>,exit:number|Error=0,controller=new AbortController())=>{
 const said:string[]=[],calls:string[][]=[];
 const outcome=await offerPlanV1({...plan,signal:controller.signal,say:line=>said.push(line),offer:async request=>{calls.push([...request.arguments]);if(exit instanceof Error)throw exit;return exit;},...over});
 return{outcome,said,calls};
};

test("the bound of the offer is the memory bound of the publication of the selected exchange",()=>{
 expect(P.publishCeilingBasisPoints).toBe(exchange.definitions.Policy.const.publishCeilingBasisPoints);
 expect(planOfferLimitMegabytesV1(6553)).toBe(5570);
 expect(planOfferLimitMegabytesV1(8192)).toBe(6963);
});

test("the decision equals the oracle on the named and 100 seeded cases",()=>{
 const expected=oracle(fixture.cases);
 fixture.cases.forEach((row,index)=>expect(planOfferDecisionV1(row as never),row.name).toEqual(expected[index]));
 expect(planOfferDecisionV1(plan)).toEqual({action:"offer",limitMegabytes:5570});
});

test("a read above the bound is offered once with the stage arguments and told in both languages",async()=>{
 const{outcome,said,calls}=await run({});
 expect(outcome).toBe("offered");
 expect(calls).toEqual([plan.arguments]);
 expect(said.length).toBe(2);
 expect(said[0]).toContain("8328 MB");expect(said[0]).toContain("5570 MB");expect(said[0]).toContain(" / Stufe workspace: ");
 expect(said[1]).toBe(planOfferLineV1("offered",{stage:"workspace",arguments:plan.arguments.join(" ")}));
});

test("a small read, a stage that is no plan and a stage without a port offer nothing and say nothing",async()=>{
 for(const[over,reason]of[[{peakMegabytes:900},"within-bound"],[{peakMegabytes:null},"no-peak"],[{arguments:["install"]},"not-plan"],[{offer:undefined},"no-port"]]as const){
  const{outcome,said,calls}=await run(over as never);
  expect(outcome).toBe(reason);expect(calls).toEqual([]);expect(said).toEqual([]);
 }
});

test("a failed lean run is told with its exit in both languages and the stage stays done",async()=>{
 const{outcome,said}=await run({},7);
 expect(outcome).toBe("failed");
 expect(said[1]).toContain("exit 7");expect(said[1]).toContain("schlug fehl");expect(said[1]).toContain("stays done");expect(said[1]).toContain("bleibt erledigt");
 const thrown=await run({},new Error("spawn repo ENOENT"));
 expect(thrown.outcome).toBe("failed");expect(thrown.said[1]).toContain("spawn repo ENOENT");
});

test("a cancelled offer is told as cancelled, never as failed",async()=>{
 const controller=new AbortController();
 const{outcome,said}=await run({offer:async()=>{controller.abort();return 1;}},0,controller);
 expect(outcome).toBe("cancelled");expect(said[1]).toContain("cancelled");expect(said[1]).toContain("abgebrochen");
});

test("every text exists in both languages with the same fields",()=>{
 const{en,de}=texts.definitions.Texts.const;
 expect(Object.keys(en)).toEqual(Object.keys(de));
 for(const key of Object.keys(en)as(keyof typeof en)[])expect(fields(en[key]),key).toEqual(fields(de[key]));
});
const fields=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort();
