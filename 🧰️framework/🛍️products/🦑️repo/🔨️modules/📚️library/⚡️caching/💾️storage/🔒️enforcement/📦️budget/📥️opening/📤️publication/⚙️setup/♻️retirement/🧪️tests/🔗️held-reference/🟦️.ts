/** 🔗️ Contract: a retained inactive generation that references a present but unready generation is retired before it, instead of refusing the whole store as an unknown live reference; a live (active) reference to an unknown generation stays a refusal.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {selectRepositoryDependencyRetirementCandidateV1 as select} from "../../🟦️.ts";

const sha=(char:string)=>char.repeat(64),prefix=(generation:string)=>generation.slice(0,20);
const ready=(generation:string,status:"active"|"inactive",references:readonly string[]=[])=>({prefix:prefix(generation),generation,status,receiptFingerprint:"fp"+generation[0],rootStamp:"s",roles:["bindings.json"],ownerReferences:references.map(reference=>({scope:".",generation:reference}))});
const unready=(generation:string)=>({prefix:prefix(generation),generation:null,status:"unready",receiptFingerprint:null,rootStamp:"s",roles:["bindings.json"],ownerReferences:[]});
const plan=(candidates:readonly unknown[],current:string)=>({artifact:{},current:{sha256:sha("c"),scopes:[{generation:current}]},generations:{names:candidates.map(row=>(row as {prefix:string}).prefix)},pins:[],candidates}) as never;

test("an inactive owner of an unready generation is retired first, then the unready one",()=>{
 const current=sha("a"),owner=sha("b"),dangling=sha("d"),rows=[ready(current,"active"),ready(owner,"inactive",[dangling]),unready(dangling)];
 expect(select(plan(rows,current))!.prefix).toBe(prefix(owner));
 expect(select(plan([rows[0],rows[2]],current))!.prefix).toBe(prefix(dangling));
});

test("an active generation that references an unknown generation stays a refusal",()=>{
 const current=sha("a"),dangling=sha("d");
 expect(()=>select(plan([ready(current,"active",[dangling]),unready(dangling)],current))).toThrow();
});
