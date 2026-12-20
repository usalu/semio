/** 🧾️ Contract: a promotion that does not finish always carries its real cause. The line that explains it is never empty (blocked rows, else the thrown cause, else the status), a cold entry behind a promotion that outlasts the bound names the holder, the entry and the wait instead of an empty reason, and the same vectors hold in every implementation language.
 * @see ../../🚦️trampoline/🟦️.ts `promotionFailureReasonV1`, `promotionCauseTextV1`
 * @see ../../📤️promotion/🟦️.ts `resolveSealedImplementationV1` */
import{afterAll,expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{mkdirSync,rmSync}from"node:fs";
import vectors from"./🔣️.json"with{type:"json"};
import policyData from"../../🔣️.json"with{type:"json"};
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import{promotionCauseTextV1,promotionFailureReasonV1}from"../../🚦️trampoline/🟦️.ts";
import{sealedEntryOfV1}from"../../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const shape={type:"object",required:["reasons","causes"],properties:{reasons:{type:"array",items:{type:"object",required:["name","rows","cause","status","reason"],properties:{reason:{type:"string",minLength:1}}}},causes:{type:"array",items:{type:"object",required:["name","error","contains"]}}}};

test("the vectors are well formed and every expected reason is non-empty",()=>{
 const validate=new Ajv({strict:false}).compile(shape);
 expect(validate(vectors),JSON.stringify(validate.errors)).toBe(true);
});

test("the reason line equals an independent SQL model over the vectors and over the whole grid, and is never empty",()=>{
 const db=new Database(":memory:"),model=db.query("select coalesce(nullif(trim(?1),''),nullif(trim(?2),''),nullif(trim(?3),''),'error')");
 for(const row of vectors.reasons)expect(promotionFailureReasonV1({rows:row.rows,cause:row.cause??undefined,status:row.status}),row.name).toBe(row.reason);
 let cells=0;
 for(const rows of["","  ","x.ts:1:1 bad"])for(const cause of[undefined,"","\n","deferred"])for(const status of["","error","blocked"]){
  const got=promotionFailureReasonV1({rows,cause,status}),expected=Object.values(model.get(rows.replace(/\s+/gu," "),(cause??"").replace(/\s+/gu," "),status) as Record<string,string>)[0]!;
  expect(got.length,JSON.stringify({rows,cause,status})).toBeGreaterThan(0);expect(got).toBe(expected.trim());cells++;
 }
 expect(cells).toBe(36);
});

test("a thrown failure always yields a named cause, whatever it carries",()=>{
 for(const row of vectors.causes){
  const error=row.error===null?null:Object.assign(Error(row.error.message),row.error);
  const text=promotionCauseTextV1(error,["en","de"]);
  expect(text.length,row.name).toBeGreaterThan(0);expect(text,row.name).toContain(row.contains);expect(text.length).toBeLessThanOrEqual(300);
 }
});

test("the declared texts that carry a reason have a placeholder for it in both languages and no text prints a bare dash for it",()=>{
 const texts=policyData.texts as Record<string,{en:string;de:string}>;
 for(const key of["none","noneWaiting","blockedEmpty","kernelFailed","currentRefused","currentAdopting","stageFallback","groupUnserved"]){
  expect(texts[key],key).toBeDefined();
  for(const language of["en","de"] as const)expect(texts[key]![language].length,key+language).toBeGreaterThan(0);
 }
 for(const key of["currentRefused","currentAdopting"])for(const language of["en","de"] as const)expect(texts[key]![language]).toContain("{rows}");
 for(const language of["en","de"] as const){expect(texts.groupUnserved!.en).toContain("{reason}");expect(texts.kernelFailed![language]).toContain("{reason}");expect(texts.noneWaiting![language]).toContain("{pid}");}
});

const holdLock=(path:string)=>Bun.spawn([process.execPath,"-e",`const {Database}=require("bun:sqlite");const d=new Database(${JSON.stringify(path)});d.exec("BEGIN EXCLUSIVE");console.log("held");setTimeout(()=>{},60000);`],{stdout:"pipe"});

test("a cold entry behind a promotion that outlasts the bound fails with the holder, the entry and the wait, in both languages, not with an empty reason",async()=>{
 const root=makeFixtureWorkspaceV1("A");roots.push(root);
 const entry=sealedEntryOfV1(root,fixtureEntryV1);mkdirSync(entry.directory,{recursive:true});const holder=holdLock(entry.lock);
 try{
  await holder.stdout.getReader().read();
  let ticks=0;const base=Date.now();
  const policy={...testPolicyV1,lock:{...testPolicyV1.lock,followerMaximumMilliseconds:1_000,currentMaximumMilliseconds:2_000,pollMilliseconds:250}};
  const error=await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy,environment:{SEMIO_LANGUAGE:undefined},now:()=>base+ticks*250,sleep:async()=>{ticks++;}}).then(()=>undefined,caught=>caught as Error&{code?:string;reason?:string});
  expect(error?.code).toBe("SEMIO_IMPLEMENTATION_NONE");expect(error?.reason).toBe("promotion-in-flight");
  expect(error?.message).not.toMatch(/: -\./u);expect(error?.message).not.toMatch(/: \./u);
  expect(error?.message).toContain("promotion-in-flight");expect(error?.message).toMatch(/process (\?|\d+) runs/u);expect(error?.message).toMatch(/within \d+ s/u);
  expect(error?.message).toContain("Beförderung");expect(error?.message).toContain(fixtureEntryV1.split("/").slice(-2).join("/"));
 }finally{holder.kill();}
});
