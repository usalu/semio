import {test,expect} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import schema from "./signed-actor-paging.schema.json";
import fixture from "./signed-actor-paging.fixture.json";
import {CandidatePagedCommand} from "./signed-actor-paging-candidate";

const validate=new Ajv({strict:true,allErrors:true}).compile(schema);
const owner=fixture.owner;
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");

test("neutral envelopes match independent Ajv and physical byte limits",()=>{
 for(const row of fixture.cases){
  const value=row.kind==="begin"?{kind:row.kind,owner,totalBytes:row.totalBytes}:{kind:row.kind,owner,offset:row.offset,bytes:Array.from({length:row.length!},()=>7)};
  expect(validate(value),row.name).toBe(row.valid);
 }
 expect(validate({kind:"page",owner,offset:0,bytes:[-1]})).toBe(false);
 expect(validate({kind:"page",owner,offset:0,bytes:[256]})).toBe(false);
 expect(validate({kind:"finish",owner,sha256:"z".repeat(64)})).toBe(false);
 expect(validate({kind:"abort",owner,extra:1})).toBe(false);
});

test("paced 351278-byte payload assembles exactly without permitting another action to overtake",()=>{
 const data=Uint8Array.from({length:fixture.extent.exampleBytes},(_,i)=>(i*31+17)&255),candidate=new CandidatePagedCommand();
 candidate.begin(owner,data.length);expect(()=>candidate.otherAction(8)).toThrow();
 for(let offset=0;offset<data.length;offset+=fixture.extent.pageBytes){const bytes=data.subarray(offset,offset+fixture.extent.pageBytes);expect(candidate.page(owner,offset,Array.from(bytes))).toBe(offset+bytes.length);}
 expect(candidate.finish(owner,sha(data))).toEqual(data);candidate.otherAction(8);expect(candidate.pendingBytes()).toBe(0);
});

test("owner, ordering, extent, digest and every cancellation edge refuse safely",()=>{
 for(const key of Object.keys(owner).filter(k=>k!=="scope") as Exclude<keyof typeof owner,"scope">[]){
  const c=new CandidatePagedCommand();c.begin(owner,2);const changed={...owner,[key]:typeof owner[key]==="number"?(owner[key] as number)+1:String(owner[key])+"x"};
  expect(()=>c.page(changed,0,[1])).toThrow();expect(()=>c.finish(changed,"0".repeat(64))).toThrow();expect(()=>c.abort(changed)).toThrow();c.abort(owner);
 }
 for(const key of ["spaceId","documentId"] as const){const x=new CandidatePagedCommand();x.begin(owner,1);const changed={...owner,scope:{...owner.scope,[key]:"foreign"}};expect(()=>x.page(changed,0,[1])).toThrow();x.abort(owner);}
 const c=new CandidatePagedCommand();c.begin(owner,4097);expect(()=>c.page(owner,1,[1])).toThrow();expect(()=>c.page(owner,0,[1,2])).toThrow();expect(c.page(owner,0,Array(4096).fill(1))).toBe(4096);expect(()=>c.page(owner,0,[1])).toThrow();expect(()=>c.page(owner,4096,[1,2])).toThrow();expect(()=>c.finish(owner,"0".repeat(64))).toThrow();expect(c.page(owner,4096,[3])).toBe(4097);expect(()=>c.finish(owner,"0".repeat(64))).toThrow();c.abort(owner);expect(c.pendingBytes()).toBe(0);expect(()=>c.page(owner,4097,[4])).toThrow();expect(()=>c.begin(owner,1)).toThrow();c.otherAction(8);
 for(let stop=0;stop<4;stop++){const x=new CandidatePagedCommand();x.begin(owner,4*4096);for(let n=0;n<stop;n++)x.page(owner,n*4096,Array(4096).fill(n));x.abort(owner);expect(x.pendingBytes()).toBe(0);expect(()=>x.finish(owner,"0".repeat(64))).toThrow();}
});
