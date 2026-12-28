/** 🍽️ Contract: a stored serve verdict is read exactly when it is a fresh `Serving` of the origin, the same in TypeScript, in an independent Python model and in Ajv (the schema half); its verdict is the one of `🔬️checkout-test/🍽️serves`; a worker publishes it atomically and only into a store that answers.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import serves from "../../../../🚀️offload/🔬️checkout-test/🍽️serves/🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {checkoutServesV1} from "../../../../🚀️offload/🔬️checkout-test/🍽️serves/🟦️.ts";
import {createPromotionFailurePublisherV1,PROMOTION_FAILURE_POLICY_V1,promotionFailureRecordV1,publishReadyServingV1,READY_SERVING_POLICY_V1,readyServingOfV1} from "../🟦️.ts";
import failures from "../🧪️failure-vectors.json" with {type:"json"};
import {createImplementationFlightV1} from "../../../../🚀️offload/🔬️checkout-test/🛫️flight/🟦️.ts";
import {promotionFaultV1} from "../../../../🚀️offload/🔬️checkout-test/🩺️cause/🟦️.ts";
import {storeGateV1,type StoreGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import fleet from "../../../../../🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import {readReadyWorkersV1} from "../../🩺️workers/🟦️.ts";

const here=join(import.meta.dir,".."),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const valid=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Serving"});
const gate=(access:"ok"|"stalled"):StoreGateV1=>({settle:async()=>access,open:()=>access==="ok",access:()=>access,text:()=>undefined,skip:()=>undefined});

test("every record gives the verdict of the vectors and of the Python model, and Ajv agrees on its shape",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"..","🧬️schema","🔣️.json"),join(here,"🧪️vectors.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as unknown[];
 vectors.cases.forEach((row,index)=>{
  const got=readyServingOfV1(row.record,vectors.origin,row.nowMs);
  expect(got,row.name).toEqual(row.expected as typeof got);
  expect(got,row.name).toEqual(model[index] as typeof got);
  expect(valid(row.record),row.name).toBe(row.schemaValid);
  if(row.expected!==null)expect(row.schemaValid,row.name).toBe(true);
 });
 expect(new Set(vectors.cases.filter(row=>row.expected!==null).map(row=>row.expected!.reason))).toEqual(new Set(["promoting","promotion-failed","previous","sealed","waiting-memory"]));
});

test("the stored verdict is the verdict of the serve predicate: the same fields, types and reasons",()=>{
 const stored=schema.definitions.Serving.properties.verdict,own=serves.definitions.Verdict;
 expect(stored.required).toEqual(own.required);
 expect(Object.keys(stored.properties)).toEqual(Object.keys(own.properties));
 expect(schema.definitions.ServingReason.enum).toEqual(serves.definitions.Reason.enum);
 const {reason:_stored,...storedRest}=stored.properties,{reason:_own,...ownRest}=own.properties;
 expect(storedRest).toEqual(ownRest);
 const verdict=checkoutServesV1({implementation:{state:"promoting",sinceMs:1000},previous:null,readiness:null,job:null,nowMs:43000});
 expect(readyServingOfV1({version:1,origin:"g1-m11",updatedMs:43000,verdict},"g1-m11",43000)).toEqual(verdict);
});

test("a worker publishes its verdict atomically into a store that answers, and nothing into one that does not",async()=>{
 const store=mkdtempSync(join(tmpdir(),"ready-serving-"));roots.push(store);
 const verdict=checkoutServesV1({implementation:{state:"failed",atMs:5,detail:"error: could not compile `semio`"},previous:null,readiness:null,job:null,nowMs:9000});
 expect(await publishReadyServingV1({store,origin:"g1-m11",verdict,nowMs:9000,gate:gate("stalled")})).toBe(false);
 expect(await publishReadyServingV1({store:undefined,origin:"g1-m11",verdict,nowMs:9000,gate:gate("ok")})).toBe(false);
 expect(await publishReadyServingV1({store,origin:"g1-m11",verdict,nowMs:9000,gate:gate("ok")})).toBe(true);
 const folder=join(store,"v1","origins","g1-m11"),record=JSON.parse(readFileSync(join(folder,READY_SERVING_POLICY_V1.name),"utf8")) as unknown;
 expect(readdirSync(folder)).toEqual([READY_SERVING_POLICY_V1.name]);
 expect(valid(record)).toBe(true);
 expect(readyServingOfV1(record,"g1-m11",9000+READY_SERVING_POLICY_V1.freshMilliseconds-1)).toEqual(verdict);
 expect(readyServingOfV1(record,"g1-m11",9000+READY_SERVING_POLICY_V1.freshMilliseconds)).toBeNull();
});

const validFailure=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/PromotionFailure"});

test("every failure record of the vectors is bounded and has the shape Ajv accepts",()=>{
 for(const row of failures.cases){
  const record=promotionFailureRecordV1(failures.origin,failures.nowMs,row.code,row.lines);
  expect<unknown>(record,row.name).toEqual(row.record);
  expect(validFailure(record),row.name).toBe(true);
  expect(Buffer.byteLength(JSON.stringify(record)),row.name).toBeLessThanOrEqual(PROMOTION_FAILURE_POLICY_V1.maximumBytes);
 }
});

/** 🧪️ A worker whose one promotion fails until `heal`, publishing its verdict and its failure record the way the real worker does. */
const failingWorker=(store:string)=>{
 let healed=false,cut=0;
 const port=createImplementationFlightV1({now:()=>9000,prove:async()=>({exact:false,reason:"source",detail:"door"}),promote:async()=>healed?{ready:true,detail:""}:{ready:false,detail:"exit 75",fault:promotionFaultV1({output:"[implementation] nothing ran TOKEN=abc (exit 75)",code:75,expired:false,root:"/repo",home:"/home/w"})}});
 const failure=createPromotionFailurePublisherV1({store:()=>store,origin:"g1-m11",now:()=>9000,gate:gate("ok")});
 let written:Promise<unknown>=Promise.resolve();
 port.subscribe(end=>{const verdict=checkoutServesV1({implementation:end.ready?{state:"sealed"}:{state:"failed",atMs:9000,detail:end.detail,...end.cause===undefined?{}:{cause:end.cause}},previous:null,readiness:null,job:null,nowMs:9000});written=Promise.all([failure(end),publishReadyServingV1({store,origin:"g1-m11",verdict,nowMs:9000,gate:gate("ok")})]);});
 return{run:async()=>{await port.promote(String(++cut),new AbortController().signal);return await written as [boolean,boolean];},heal:()=>{healed=true;}};
};
const storedFile=(store:string,name:string):Record<string,unknown>=>JSON.parse(readFileSync(join(store,"v1","origins","g1-m11",name),"utf8")) as Record<string,unknown>;

test("a failed promotion writes the verdict with its present keys and the failure beside it, a success removes the failure",async()=>{
 const store=mkdtempSync(join(tmpdir(),"ready-serving-failure-"));roots.push(store);
 const worker=failingWorker(store),folder=join(store,"v1","origins","g1-m11");
 expect(await worker.run()).toEqual([true,true]);
 expect(readdirSync(folder).sort()).toEqual([PROMOTION_FAILURE_POLICY_V1.name,READY_SERVING_POLICY_V1.name]);
 expect(Object.keys(storedFile(store,READY_SERVING_POLICY_V1.name)).sort()).toEqual(["origin","updatedMs","verdict","version"]);
 expect(storedFile(store,PROMOTION_FAILURE_POLICY_V1.name)).toEqual({version:1,origin:"g1-m11",updatedMs:9000,code:75,lines:["[implementation] nothing ran TOKEN=<redacted> (exit 75)"]});
 worker.heal();
 expect(await worker.run()).toEqual([true,true]);
 expect(readdirSync(folder)).toEqual([READY_SERVING_POLICY_V1.name]);
});

test("a failure record that cannot be written leaves the verdict published",async()=>{
 const store=mkdtempSync(join(tmpdir(),"ready-serving-blocked-"));roots.push(store);
 const folder=join(store,"v1","origins","g1-m11");mkdirSync(join(folder,PROMOTION_FAILURE_POLICY_V1.name),{recursive:true});
 expect(await failingWorker(store).run()).toEqual([false,true]);
 expect(readyServingOfV1(storedFile(store,READY_SERVING_POLICY_V1.name),"g1-m11",9000)?.reason).toBe("promotion-failed");
 expect(readdirSync(folder).sort()).toEqual([PROMOTION_FAILURE_POLICY_V1.name,READY_SERVING_POLICY_V1.name]);
});

test("the worker rows of the fleet carry the fresh verdict, declared by the fleet report the same as the stored one",async()=>{
 for(const row of["WorkerRow","WorkerReportRow"]as const){
  const declared=fleet.definitions[row].properties.serving;
  expect(declared.required,row).toEqual(schema.definitions.Serving.properties.verdict.required);
  expect(declared.properties.reason.enum,row).toEqual(schema.definitions.ServingReason.enum);
  const {reason:_declared,...declaredRest}=declared.properties,{reason:_stored,...storedRest}=schema.definitions.Serving.properties.verdict.properties;
  expect(declaredRest,row).toEqual(storedRest);
 }
 const store=mkdtempSync(join(tmpdir(),"ready-serving-rows-"));roots.push(store);
 const verdict=checkoutServesV1({implementation:{state:"promoting",sinceMs:1000},previous:null,readiness:null,job:null,nowMs:43000});
 for(const origin of["g1-m11","g1-m12"]){const folder=join(store,"v1","origins",origin);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"ready.json"),JSON.stringify({version:1,origin,state:"ready",platform:"linux",ready:true,stage:null,stageIndex:0,stageCount:5,updatedMs:43000}));}
 writeFileSync(join(store,"v1","origins","g1-m11",READY_SERVING_POLICY_V1.name),JSON.stringify({version:1,origin:"g1-m11",updatedMs:43000,verdict}));
 await storeGateV1.settle(store);
 const rows=readReadyWorkersV1({store,nowMs:43000});
 expect(rows.map(row=>[row.origin,row.serving??null])).toEqual([["g1-m11",verdict],["g1-m12",null]]);
});
