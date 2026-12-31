/** 🧪 Runs the extracted actual worker function against neutral synthetic states. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./native-quiescent-cases.json";
import schema from "./native-quiescent-cases.schema.json";
import {quiescentFrontierOverlayV1} from "./native-quiescent-overlay";
const path="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📌️document-check-in/🟦️.ts";
const frontier=()=>({document_id:"doc",head_edit_ordinal:5,head_edit_id:"e5",last_commit_seq:8,chain_hash:Array(32).fill(5)});
const state=(v:any)=>({closed:v.closed,openClientInstanceId:v.client,frontier:v.frontier?frontier():null,status:{remote:{kind:v.live?"live":"offline"}},pendingBatches:new Set(Array(v.batches).fill(1)),outbox:Array(v.outbox).fill(1),pendingMutations:Array(v.mutations).fill(1)});
async function load(getState:(doc:string,space:string)=>unknown,wait:()=>void=()=>{},current:()=>boolean=()=>true){
 const raw=await Bun.file(path).text(), overlay=quiescentFrontierOverlayV1(raw), begin=overlay.indexOf("export async function acknowledgedDocumentHeadV1"),end=overlay.indexOf("\n\nconst settlingDocuments",begin);
 const typed=overlay.slice(begin,end).replace("export async","async"), js=new Bun.Transpiler({loader:"ts"}).transformSync(typed);
 let now=0;
 const run=new Function("artifactState","Date","setTimeout","DOCUMENT_CHECK_IN_QUIESCENCE_MS","DOCUMENT_CHECK_IN_POLL_MS",js+";return acknowledgedDocumentHeadV1")(getState,{now:()=>now},(fn:()=>void,ms:number)=>{now+=ms;wait();fn()},15000,100);
 return {overlay,run:()=>run({scope:{spaceId:"space",documentId:"doc"},clientInstanceId:"client"},current)};
}
test("guarded overlay extracts only the existing actual function",async()=>{
 const raw=await Bun.file(path).text(),next=quiescentFrontierOverlayV1(raw);
 expect(next).toBe(raw.replace("async function acknowledgedDocumentHeadV1","export async function acknowledgedDocumentHeadV1").replace("return state.frontier;","return structuredClone(state.frontier);"));
 expect(next).toContain("export async function acknowledgedDocumentHeadV1");
 expect(next.match(/await acknowledgedDocumentHeadV1\(/g)?.length).toBe(2);
 expect(()=>quiescentFrontierOverlayV1(next)).toThrow();
 expect(()=>quiescentFrontierOverlayV1(raw.replace("state.outbox.length === 0","state.outbox.length === 1"))).toThrow();
});
test("neutral state vectors retain the actual scope and quiescence conditions",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 for(const row of cases){
  const mounted=state(row),calls:string[]=[];
  const {run}=await load((doc,space)=>{calls.push(doc+":"+space);return mounted});
  const result=await run();
  expect(result!==null,row.name).toBe(row.expected);
  expect(calls.every(x=>x==="doc:space")).toBe(true);
  if(result){result.chain_hash[0]=255;expect(mounted.frontier!.chain_hash[0]).toBe(5);}
 }
});
test("replacement, retirement and loss of quiescence fail closed",async()=>{
 const original=state(cases[4]), replacement=state(cases[0]);let mounted:any=original,live=true;
 const {run}=await load(()=>mounted,()=>{mounted=replacement});
 expect(await run()).toBeNull();
 const pending=state(cases[4]);
 const cancel=await load(()=>pending,()=>{live=false},()=>live);
 expect(await cancel.run()).toBeNull();
 const vanished=await load(()=>undefined);
 expect(await vanished.run()).toBeNull();
});
test("pending local work can settle in the same actor incarnation",async()=>{
 const mounted=state(cases[4]);
 const {run}=await load(()=>mounted,()=>mounted.pendingBatches.clear());
 expect(await run()).toEqual(frontier());
});

test("scoped lookup refuses a foreign document or space",async()=>{
 const mounted=state(cases[0]);
 const {run}=await load((doc,space)=>doc==="other" && space==="space"?mounted:undefined);
 expect(await run()).toBeNull();
 const foreign=await load((doc,space)=>doc==="doc" && space==="other"?mounted:undefined);
 expect(await foreign.run()).toBeNull();
});
