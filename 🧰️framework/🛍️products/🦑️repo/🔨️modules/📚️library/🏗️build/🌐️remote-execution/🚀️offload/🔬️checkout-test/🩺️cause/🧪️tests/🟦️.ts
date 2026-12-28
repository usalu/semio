/** 🧪️ A failed promotion says why, without secrets, and is tried again only when it may end differently: a refused seal, a failed bundle, no disk space and a killed process, the half-applied change, a run that left only dropped lines, redaction, every failure text of the sealed front door, the back-off, and the sealed inputs that end a wait. The Python reading of the same policy gives the same answers. */
import {describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {createImplementationFlightV1} from "../../🛫️flight/🟦️.ts";
import {checkoutServesV1} from "../../🍽️serves/🟦️.ts";
import sealed from "../../../../../🏛️sealed/🔣️.json" with {type:"json"};
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {PROMOTION_CAUSE_POLICY_V1 as policy,promotionCauseTextV1,promotionCauseV1,promotionFaultV1,promotionRetryAtV1,type PromotionCauseV1,type PromotionFaultV1} from "../🟦️.ts";
import vectors from "../🧪️vectors.json" with {type:"json"};

const faults=vectors.cases.map(row=>promotionFaultV1({output:row.output,code:row.code,expired:row.expired,root:vectors.root,home:vectors.home}));
const sentences=vectors.texts.map(row=>({en:promotionCauseTextV1("en",row.cause as PromotionCauseV1),de:promotionCauseTextV1("de",row.cause as PromotionCauseV1)}));

describe("promotion cause",()=>{
 test("reads each vector",()=>{
  for(const [at,row] of vectors.cases.entries())expect(faults[at],row.name).toEqual(row.fault as PromotionFaultV1);
  expect(sentences).toEqual(vectors.texts.map(({en,de})=>({en,de})));
 });

 test("the Python reading agrees",()=>{
  const ran=spawnSync(testPythonV1()!,["-I",join(import.meta.dir,"../🐍️.py")],{encoding:"utf8"});
  expect(ran.status,ran.stderr).toBe(0);
  expect(JSON.parse(ran.stdout)).toEqual({faults:JSON.parse(JSON.stringify(faults)),texts:sentences,history:vectors.history.map(row=>row.attempts)});
 });

 test("the same failure with other numbers is the same cause, another exit code or reason is not",()=>{
  for(const row of vectors.history){
   let cause:PromotionCauseV1|undefined;
   expect(row.runs.map(run=>(cause=promotionCauseV1(promotionFaultV1({...run,expired:false,root:vectors.root,home:vectors.home}),cause,0)).attempts),row.name).toEqual(row.attempts);
  }
 });

 test("every failure text of the sealed front door gives a message",()=>{
  const texts:[string,string][]=[];
  const walk=(node:unknown,name:string):void=>{if(typeof node!=="object"||node===null)return;const text=(node as{en?:unknown}).en;if(typeof text==="string")texts.push([name,text]);else for(const[key,value]of Object.entries(node))walk(value,key);};
  walk(sealed,"");
  expect(texts.length).toBeGreaterThan(50);
  for(const[name,text]of texts){
   const output=text.replace(/\{\w+\}/gu,"x"),fault=promotionFaultV1({output,code:1,expired:false,root:vectors.root,home:vectors.home}),sentence=promotionCauseTextV1("en",promotionCauseV1(fault,undefined,0));
   expect(sentence,name).not.toContain(": ;");
   expect(sentence,name).toContain(output.slice(0,16));
  }
 });

 const flight=(fault:PromotionFaultV1)=>{
  let now=1_000_000,inputs="a",runs=0;const watched:string[][]=[];
  const port=createImplementationFlightV1({now:()=>now,prove:async()=>({exact:false,reason:"source",detail:"door"}),inputs:also=>{watched.push([...also]);return inputs;},promote:async()=>{runs++;return{ready:false,detail:fault.error,fault};}});
  let cut=0;
  return{port,watched,runs:()=>runs,ask:async(later=0)=>{now+=later;await port.promote(String(++cut),new AbortController().signal);const seen=port.observe(String(cut));return seen?.state==="failed"?seen.cause!:undefined;},change:()=>{inputs+="b";}};
 };

 test("the same failure waits longer and ignores changes outside the sealed inputs",async()=>{
  const one=flight(faults[2]!);
  expect((await one.ask())!.attempts).toBe(1);
  for(let i=0;i<5;i++)await one.ask(1000);
  expect(one.runs()).toBe(1);
  expect((await one.ask(policy.retry.initialMilliseconds))!.attempts).toBe(2);
  await one.ask(policy.retry.initialMilliseconds);
  expect(one.runs()).toBe(2);
  one.change();
  expect((await one.ask())!.attempts).toBe(3);
  expect(one.runs()).toBe(3);
 });

 test("a missing export first waits for the rest of the change, watches the file and counts no attempt",async()=>{
  const one=flight(faults[1]!),first=(await one.ask())!;
  expect(first).toMatchObject({kind:"waiting",attempts:1,file:faults[1]!.file});
  await one.ask(60_000);
  expect(one.runs()).toBe(1);
  expect(one.watched.at(-1)).toEqual([faults[1]!.file!]);
  one.change();
  expect((await one.ask())!.kind).toBe("waiting");
  expect(one.runs()).toBe(2);
  expect(await one.ask(policy.settleMilliseconds)).toMatchObject({kind:"bundle",attempts:1,sinceMs:first.sinceMs});
 });

 test("the wait doubles up to its maximum",()=>{
  let cause:PromotionCauseV1|undefined;const waits:number[]=[];
  for(let i=0;i<8;i++){cause=promotionCauseV1(faults[2]!,cause,0);waits.push(promotionRetryAtV1(cause,0));}
  expect(waits).toEqual([60000,120000,240000,480000,900000,900000,900000,900000]);
 });

 test("the published verdict carries the cause in both languages",()=>{
  const cause=promotionCauseV1(faults[0]!,undefined,0),verdict=checkoutServesV1({implementation:{state:"failed",atMs:0,detail:"x",cause},previous:null,readiness:null,job:null,nowMs:0});
  expect(verdict.reason).toBe("promotion-failed");
  expect(verdict.en).toContain("the seal was refused, kernel 🩺️preflight, at a/⌨️command/🩺️preflight/🟦️.ts:12");
  expect(verdict.de).toContain("die Versiegelung wurde verweigert");
 });
});
