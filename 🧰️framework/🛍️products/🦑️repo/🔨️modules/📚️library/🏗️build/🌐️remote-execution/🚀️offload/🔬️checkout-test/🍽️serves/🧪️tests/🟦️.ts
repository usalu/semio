import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import{checkoutServesBothV1,checkoutServesRecoveryV1,checkoutServesRetryDueV1,checkoutServesV1,type CheckoutServesInputV1}from"../🟦️.ts";
import{remoteOperationTableV1}from"../../../🛰️remote-operation/📐️policy/🟦️.ts";

/** 🍽️ Contract: the serve verdict of every vector (serves, reason, detail and both sentences) equals the vectors and an independent Python implementation over the same schema; every reason has both sentences.
 * @see ../🧬️schema/🔣️.json */
const here=join(import.meta.dir,"..");
const remote=join(here,"..","..","🛰️remote-operation","🧬️schema","🔣️.json");
const oracle=()=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧬️schema","🔣️.json"),join(here,"🧪️vectors.json"),remote],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as {verdicts:unknown[];retry:boolean[]};};

test("every verdict equals the vectors and the Python model, sentences included",()=>{
 const expected=oracle();
 vectors.verdicts.forEach((row,index)=>{
  const got=checkoutServesV1(row.input as CheckoutServesInputV1);
  expect(got,row.name).toMatchObject(row.want);
  expect(got,row.name).toEqual(expected.verdicts[index] as typeof got);
 });
});

test("the vectors cover every reason and every reason has an English and a German sentence",()=>{
 const reasons=schema.definitions.Reason.enum;
 expect(new Set(vectors.verdicts.map(row=>row.want.reason))).toEqual(new Set(reasons));
 for(const language of["en","de"]as const)for(const reason of reasons)expect((schema.definitions.Texts.const[language] as Record<string,string>)[reason]?.length).toBeGreaterThan(0);
});

test("a refusal carries the verdict in both languages and a failed promotion is retried by the policy moment",()=>{
 const expected=oracle(),failed=checkoutServesV1({implementation:{state:"failed",atMs:1,detail:"blocked: a.ts:1:1 broken"},previous:null,readiness:null,job:null,nowMs:2});
 expect(checkoutServesBothV1(failed)).toBe(`${failed.en} / ${failed.de}`);
 expect(failed.en).toContain("(blocked: a.ts:1:1 broken)");expect(failed.de).toContain("(blocked: a.ts:1:1 broken)");
 vectors.retry.forEach((row,index)=>{expect(checkoutServesRetryDueV1(row.atMs,row.nowMs)).toBe(row.want);expect(expected.retry[index]).toBe(row.want);});
});

test("the operations of the vectors carry the capability the catalogue gives them, and the recovery operations are exactly those whose capability the remote-operation policy lists",()=>{
 const table=remoteOperationTableV1();
 for(const row of vectors.verdicts){const job=row.input.job as {operation:string;capability:string|null}|null;if(job?.capability!=null)expect(table.get(job.operation)?.spec.capability,row.name).toBe(job.capability);}
 const recovery=[...table.values()].filter(row=>checkoutServesRecoveryV1(row.spec.capability)).map(row=>row.id).sort();
 expect(recovery).toEqual(["doctor","tools setup","tools verify"]);
 expect(checkoutServesRecoveryV1("test")).toBe(false);expect(checkoutServesRecoveryV1(null)).toBe(false);
});
