import {test,expect} from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import {sha256} from "@noble/hashes/sha2.js";
import {compareGuardedLedgersV1} from "../🧾️inventory/🟦️.ts";
import fixture from "./guarded-ledger-chunks-dec12.json" with {type:"json"};
import schema from "./guarded-ledger-chunks-dec12.schema.json" with {type:"json"};

test("bounded ledger law matches independent digest and always closes held sources",async()=>{
 expect(new Ajv2020().validate(schema,fixture)).toBe(true);
 const digest=(bytes:Uint8Array)=>Buffer.from(sha256(bytes)).toString("hex");
 for(const row of fixture.cases){
  const stop=new AbortController(),counts={baseRead:0,candidateRead:0,opened:0,closed:0};let original=Buffer.from(fixture.base),candidate=Buffer.from(fixture.candidate);
  if(row.mutation==="wrong-lock")candidate=Buffer.from(fixture.candidate.replace(fixture.entries[1]!.after!,"0".repeat(64)));
  if(row.mutation==="extra-row")candidate=Buffer.concat([candidate,Buffer.from("f\tz\t"+"0".repeat(64)+"\t-\n")]);
  if(row.mutation==="unterminated")candidate=candidate.subarray(0,candidate.length-1);
  if(row.mutation==="invalid-utf8")candidate=Buffer.from([255,10]);
  const source=(bytes:Buffer,kind:"base"|"candidate")=>({digest:row.mutation==="wrong-digest"&&kind==="candidate"?"0".repeat(64):digest(bytes),open:async()=>{
   counts.opened++;let verifies=0;return {size:row.mutation==="over-budget"&&kind==="base"?fixture.maximumBytes+1:bytes.length,
    verify:async()=>{if(row.mutation==="mutated-identity"&&++verifies>1)throw Error("identity");},
    read:async(offset:number,maximum:number)=>{kind==="base"?counts.baseRead++:counts.candidateRead++;if(row.mutation==="early-eof")return new Uint8Array();if(row.mutation==="cancel-between-chunks")stop.abort(Error("cancel"));return bytes.subarray(offset,offset+maximum);},
    close:async()=>{counts.closed++;}};}});
  const run=compareGuardedLedgersV1(source(original,"base"),source(candidate,"candidate"),fixture.entries,{chunkBytes:fixture.chunkBytes,maximumBytes:fixture.maximumBytes,maximumLineBytes:fixture.maximumLineBytes,maximumRows:fixture.maximumRows,signal:stop.signal});
  if(row.expected==="accept")await expect(run).resolves.toBeUndefined();else await expect(run).rejects.toThrow();
  if(row.expected==="refuse-before-read")expect(counts.baseRead).toBe(0);
  expect(counts.closed).toBe(counts.opened);
 }
});
