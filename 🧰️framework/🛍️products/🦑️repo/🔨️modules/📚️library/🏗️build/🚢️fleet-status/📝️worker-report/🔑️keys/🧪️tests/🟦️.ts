import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {readNativeKeyComparisonV1} from "../🟦️.ts";
import {readKeyComparisonV1,type KeySamplesRefV1} from "../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🔑️key-samples/🟦️.ts";

const worker=process.env.SEMIO_TEST_FLEET_KEYS_WORKER;
const bytes=(document:unknown)=>new TextEncoder().encode(JSON.stringify(document));
const sha=(body:Uint8Array)=>createHash("sha256").update(body).digest("hex");
const options=()=>({executable:worker!,root:process.cwd(),nowMs:100,signal:AbortSignal.timeout(3500)});

function recorded(){
 const refs:Record<string,KeySamplesRefV1>={},bodies=new Map<string,Uint8Array>();
 for(const [origin,rows] of Object.entries(fixture.documents)){
  const body=bytes({version:1,atMs:100,samples:rows.map((row,index)=>({...row,slot:row.slot.repeat(64),atMs:index}))});
  const blob=sha(body);
  refs[origin]={blob,count:rows.length,atMs:100};
  bodies.set(blob,body);
 }
 refs["g1-d"]=refs[fixture.duplicates["g1-d"]]!;
 for(const [origin,body] of Object.entries({"missing":bytes(null),"invalid":bytes({version:1,atMs:100,samples:[],extra:true}),"altered":bytes({version:1,atMs:99,samples:[]})})){
  const blob=sha(body);
  refs[origin]={blob,count:1,atMs:100};
  if(origin==="invalid")bodies.set(blob,body);
  if(origin==="altered")bodies.set(blob,bytes({version:1,atMs:100,samples:[]}));
 }
 return {refs,bodies};
}

test.skipIf(!worker)("the native key stream verifies raw references and matches the retained comparator and SQLite",async()=>{
 const {refs,bodies}=recorded(),calls:string[]=[];
 const read=async(blob:string)=>{calls.push(blob);return bodies.get(blob);};
 const expected={...fixture.expected,diffs:fixture.expected.diffs.map(row=>({...row,slot:row.slot.repeat(64)}))};
 const a=await readNativeKeyComparisonV1(options(),refs,read);
 const b=await readKeyComparisonV1(refs,async blob=>bodies.get(blob));
 expect(a).toEqual(expected);
 expect(b).toEqual(expected);
 expect(new Set(calls).size).toBe(calls.length);
 expect(calls).toHaveLength(new Set(Object.values(refs).map(row=>row.blob)).size);
 const transportDeadline=AbortSignal.timeout(50);
 const partial=await readNativeKeyComparisonV1(options(),refs,async blob=>{
  const body=bodies.get(blob);
  if(body!==undefined)return body;
  await new Promise<void>(resolve=>{
   if(transportDeadline.aborted)resolve();
   else transportDeadline.addEventListener("abort",()=>resolve(),{once:true});
  });
  return undefined;
 });
 expect(partial).toEqual(expected);
 const db=new Database(":memory:");
 try{
  const documents={...fixture.documents,"g1-d":fixture.documents["g1-c"]};
  const common=db.query("select count(*) as n from (select json_extract(s.value,'$.crate'),json_extract(s.value,'$.slot') from json_each(?1) m,json_each(m.value) s group by 1,2 having count(distinct m.key)>1)").get(JSON.stringify(documents)) as {n:number};
  expect(a?.units).toBe(common.n);
 }finally{db.close();}
});

function wire(refs:unknown,...frames:Buffer[]){
 const header=Buffer.from(JSON.stringify(refs)),count=Buffer.alloc(4);
 count.writeUInt32BE(header.length);
 return Buffer.concat([count,header,...frames]);
}

test("adaptive comparison retains available observations when an advertised batch is sparse",async()=>{
 const {refs,bodies}=recorded();
 const calls=new Map<string,number>();
 const expected=await readKeyComparisonV1(refs,async blob=>bodies.get(blob));
 const actual=await readNativeKeyComparisonV1({...options(),executable:process.execPath,adaptive:true},refs,async blob=>{
  calls.set(blob,(calls.get(blob)??0)+1);
  return bodies.get(blob);
 });
 expect(calls.size).toBeGreaterThanOrEqual(schema.definitions.NativeKeySamplePolicy.const.minimumNativeBlobs);
 expect([...calls.values()]).toEqual(Array(calls.size).fill(1));
 expect(actual).toEqual(expected);
});

test.skipIf(!worker)("the key worker publishes only after a bounded terminal frame",async()=>{
 const {refs,bodies}=recorded(),headers={version:1,refs:Object.entries(refs).map(([origin,{blob}])=>({origin,blob}))};
 const first=Object.values(refs)[0]!.blob,body=bodies.get(first)!;
 const size=Buffer.alloc(4),end=Buffer.alloc(4);
 size.writeUInt32BE(body.length);
 const one=Buffer.concat([size,Buffer.from(first),Buffer.from(body)]);
 const unbound=Buffer.concat([size,Buffer.from("f".repeat(64)),Buffer.from(body)]);
 const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/NativeKeySampleFrame"});
 const run=async(input:Buffer)=>{
  const child=Bun.spawn([worker!,"--read-fleet","key-samples",process.cwd(),"100"],{stdin:input,stdout:"pipe",stderr:"pipe"});
  const [lines,error,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
  return {frames:lines.split("\n").filter(Boolean).map(line=>JSON.parse(line)),error,exit};
 };
 const accepted=await run(wire(headers,one,end));
 expect([accepted.exit,accepted.error]).toEqual([0,""]);
 expect(accepted.frames).toEqual([{type:"keys",comparison:{origins:1,units:0,diffs:[],byComponent:{}}},{type:"complete",complete:true}]);
 for(const frame of accepted.frames)expect(validate(frame),JSON.stringify(validate.errors)).toBe(true);
 for(const input of [wire(headers,one),wire(headers,one,one,end),wire(headers,unbound,end),wire(headers,one,end,end),wire({...headers,extra:true},end),wire({...headers,refs:[headers.refs[0],headers.refs[0]]},end)]){
  expect(await run(input)).toEqual({frames:[],error:"",exit:2});
 }
 const controller=new AbortController();
 const result=readNativeKeyComparisonV1({...options(),signal:controller.signal},refs,async()=>{
  controller.abort();
  return undefined;
 });
 expect(await result).toBeUndefined();
});
