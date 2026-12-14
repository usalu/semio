import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import fixture from "../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🧾️commit-witness/🧪️tests/🔣️.json" with {type:"json"};
import schema from "../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🧾️commit-witness/🧬️schema/🔣️.json" with {type:"json"};
import {CommitWitnessAssemblerV1, observedCommittedWitnessV1} from "../🟦️.ts";
const hash=async(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const expected={operationId:"17",generation:"4"};
const [fragment,terminal]=fixture.valid;

test("shared neutral witness schema and fragmented UTF-8 bytes agree with SHA-256",async()=>{
 const oracle=new Ajv({strict:false}).compile(schema);for(const row of fixture.valid)expect(oracle(row)).toBe(true);for(const row of fixture.invalid)expect(oracle(row)).toBe(false);
 const source=fragment.bytes!, a=new CommitWitnessAssemblerV1(expected,hash);
 a.fragment({...fragment,index:0,bytes:source.slice(0,7)});a.fragment({...fragment,index:1,bytes:source.slice(7,29)});a.fragment({...fragment,index:2,bytes:source.slice(29)});
 const witness=await a.terminal({...terminal,fragments:3});expect(witness.items).toEqual([{documentId:"neutral-document",actor:"neutral-actor",mutationId:"neutral-mutation"}]);
 await expect(a.terminal({...terminal,fragments:3})).rejects.toThrow();
});

test("refuses foreign, missing, repeated, incomplete and corrupt witnesses",async()=>{
 const a=new CommitWitnessAssemblerV1(expected,hash);expect(()=>a.fragment({...fragment,generation:"5"})).toThrow();expect(()=>a.fragment({...fragment,operationId:"18"})).toThrow();expect(()=>a.fragment({...fragment,bytes:[]})).toThrow();expect(()=>a.fragment({...fragment,index:1})).toThrow();a.fragment(fragment);expect(()=>a.fragment(fragment)).toThrow();
 for(const change of [{outcome:"fault"},{coverage:"unavailable"},{fragments:2},{totalBytes:1},{committedCount:2},{sha256:"0".repeat(64)}]){
  const b=new CommitWitnessAssemblerV1(expected,hash);b.fragment(fragment);await expect(b.terminal({...terminal,...change})).rejects.toThrow();
 }
 const bad=new CommitWitnessAssemblerV1(expected,hash);const bytes=[0,0,0,1,255,0,0,0,1,97,0,0,0,1,98];bad.fragment({...fragment,bytes});await expect(bad.terminal({...terminal,totalBytes:bytes.length,sha256:await hash(Uint8Array.from(bytes))})).rejects.toThrow();
});

test("only exact observed actor document mutations on the selected accepted persisted socket match",async()=>{
 const a=new CommitWitnessAssemblerV1(expected,hash);a.fragment(fragment);const witness=await a.terminal(terminal);const socket={},other={};const item=witness.items[0]!;
 const batch={socket,batchId:1,envelopes:[{...item,mutationId:"unrelated"},item],accepted:true,persisted:true,rejected:false};
 expect(observedCommittedWitnessV1(witness,socket,[batch])).toBe(true);
 expect(observedCommittedWitnessV1({...witness},socket,[batch])).toBe(false);
 expect(observedCommittedWitnessV1(witness,other,[batch])).toBe(false);
 expect(observedCommittedWitnessV1(witness,socket,[{...batch,persisted:false}])).toBe(false);
 expect(observedCommittedWitnessV1(witness,socket,[{...batch,rejected:true}])).toBe(false);
 expect(observedCommittedWitnessV1(witness,socket,[{...batch,envelopes:[{...item,actor:"foreign"}]}])).toBe(false);
 expect(observedCommittedWitnessV1(witness,socket,[batch,batch])).toBe(false);
});


test("record lengths and multibyte code points may cross fragment boundaries",async()=>{
 const encode=new TextEncoder(), parts=["文","ä","m"].map(text=>encode.encode(text)), all:number[]=[];
 for(const part of parts){all.push(0,0,0,part.length,...part);}
 const a=new CommitWitnessAssemblerV1(expected,hash);for(let i=0;i<all.length;i++)a.fragment({...fragment,index:i,bytes:[all[i]!]});
 const result=await a.terminal({...terminal,fragments:all.length,totalBytes:all.length,sha256:await hash(Uint8Array.from(all))});
 expect(result.items).toEqual([{documentId:"文",actor:"ä",mutationId:"m"}]);
 const truncated=all.slice(0,-1), b=new CommitWitnessAssemblerV1(expected,hash);b.fragment({...fragment,bytes:truncated});
 await expect(b.terminal({...terminal,totalBytes:truncated.length,sha256:await hash(Uint8Array.from(truncated))})).rejects.toThrow();
});


test("empty successful witness is complete but cannot prove a mutation",async()=>{
 const a=new CommitWitnessAssemblerV1(expected,hash);const result=await a.terminal({...terminal,fragments:0,totalBytes:0,committedCount:0,sha256:await hash(new Uint8Array())});
 expect(result.items).toEqual([]);expect(observedCommittedWitnessV1(result,{},[])).toBe(false);
});
