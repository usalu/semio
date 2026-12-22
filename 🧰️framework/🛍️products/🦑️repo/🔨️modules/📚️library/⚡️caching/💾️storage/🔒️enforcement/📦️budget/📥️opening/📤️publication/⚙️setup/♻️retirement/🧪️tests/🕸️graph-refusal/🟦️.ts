/** 🕸️ Contract: a live dependency generation that references an unknown generation never fails `repo tools setup all` (retiring obsolete generations is best effort): the refusal is recognised, also inside an AggregateError, and nothing else is; the selection itself still refuses it.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {graphRefusalV1,selectRepositoryDependencyRetirementCandidateV1 as select} from "../../🟦️.ts";

const sha=(char:string)=>char.repeat(64),prefix=(generation:string)=>generation.slice(0,20);
const ready=(generation:string,references:readonly string[]=[])=>({prefix:prefix(generation),generation,status:"active",receiptFingerprint:"fp",rootStamp:"s",roles:["bindings.json"],ownerReferences:references.map(reference=>({scope:".",generation:reference}))});

test("the unknown live reference refusal is recognised, plain or inside an AggregateError, and nothing else",()=>{
 const current=sha("a"),plan={artifact:{},current:{sha256:sha("c"),scopes:[{generation:current}]},generations:{names:[prefix(current)]},pins:[],candidates:[ready(current,[sha("d")])]} as never;
 let refusal:unknown;try{select(plan);}catch(error){refusal=error;}
 expect(refusal).toBeDefined();
 expect(graphRefusalV1(refusal)).toBe(true);
 expect(graphRefusalV1(new AggregateError([Error("other"),refusal]))).toBe(true);
 for(const other of [Error("Unknown or obsolete live dependency reference retained"),new AggregateError([Error("x")]),"text",null,undefined])expect(graphRefusalV1(other)).toBe(false);
});
