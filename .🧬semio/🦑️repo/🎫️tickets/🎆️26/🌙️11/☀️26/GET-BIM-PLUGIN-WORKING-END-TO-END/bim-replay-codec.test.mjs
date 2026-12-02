import { test } from "node:test";
import assert from "node:assert/strict";
import { parseBimReplay, parseBimReplayDiagnostic } from "./bim-replay-codec.mjs";
import { createHash } from "node:crypto";
const receipt={schema:"semio.plugin.component-receipt/v1",pluginId:"bim",wasmSha256:"a".repeat(64)};
const publication={receipt,bridgeSha256:"b".repeat(64)};
const rows=[
 {session:"worker",kind:"actor-open",value:{actorId:"bim#1",activationGeneration:{$bimReplayBigInt:"1"}}},
 {session:"worker",kind:"blob",id:0,base64:"AQID"},
 {session:"worker",kind:"poll",value:{actorId:"bim#1",events:[{kind:"message",payload:{$bimReplayBlob:0,$bimReplayType:"Uint8Array"}}],commandPage:{$bimReplayUndefined:true},budget:{max:1}}},
 {session:"worker",kind:"empty-polls",value:{actorId:"bim#1",budget:{max:1},budgetKey:"{\"max\":1}",count:4096}},
];
const encode=(input=rows,changes={})=>[...input,{kind:"capture-end",version:1,records:input.length,overflow:false,publicationStable:true,publication,...changes}].map(JSON.stringify).join("\n")+"\n";
test("reconstructs typed bytes, BigInt, undefined and bounded empty runs",()=>{const result=parseBimReplay(encode());const calls=result.sessions.get("worker").calls;assert.equal(calls[0].value.activationGeneration,1n);assert.deepEqual([...calls[1].value.events[0].payload],[1,2,3]);assert.equal(calls[1].value.commandPage,undefined);assert.equal(calls[2].value.count,4096);});
test("refuses truncated, overflowed, unstable and unbound captures",()=>{assert.throws(()=>parseBimReplay(encode().slice(0,-1)));assert.throws(()=>parseBimReplay(encode(rows,{publicationStable:false})));assert.throws(()=>parseBimReplay(encode([...rows,{session:"worker",kind:"overflow"}])));assert.throws(()=>parseBimReplay(encode(rows.filter(row=>row.kind!=="blob"))));assert.throws(()=>parseBimReplay(encode(rows,{publication:{receipt,bridgeSha256:"not-a-digest"}})));});
test("refuses malformed empty runs and noncanonical binary",()=>{const malformed=structuredClone(rows);malformed[3].value.count=4097;assert.throws(()=>parseBimReplay(encode(malformed)));const binary=structuredClone(rows);binary[1].base64="AQID!";assert.throws(()=>parseBimReplay(encode(binary)));});

test("legacy prefix requires matching unchanged raw and failure evidence",()=>{
 const raw=rows.map(JSON.stringify).join("\n")+"\n";
 const failure=JSON.stringify({body:"Family House",error:"bim-edit-world"});
 const hash=x=>createHash("sha256").update(x).digest("hex");
 const records=rows.map(row=>row.kind==="actor-open"?{...row,value:{...row.value,component:null,guestTrace:false}}:row);
 const envelope={kind:"diagnostic-prefix",version:1,incomplete:true,rawSha256:hash(raw),failureSha256:hash(failure),publication,records};
 const text=JSON.stringify(envelope);
 assert.equal(parseBimReplayDiagnostic(text,raw,failure).sessions.get("worker").calls.length,3);
 assert.throws(()=>parseBimReplayDiagnostic(text,raw+" ",failure));
 assert.throws(()=>parseBimReplayDiagnostic(text,raw,failure+" "));
 envelope.records[0].value.component="forged";assert.throws(()=>parseBimReplayDiagnostic(JSON.stringify(envelope),raw,failure));
});
