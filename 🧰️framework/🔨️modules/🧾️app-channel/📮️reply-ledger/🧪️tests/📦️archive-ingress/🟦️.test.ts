import {expect, test} from "bun:test";
import {Writer} from "protobufjs";
import {type ArchiveBytes,type AppCommandValue} from "../../../../🪢️wire-contracts/🟦️.ts";
import {ChannelLifecycle} from "../../../🔌️channel-lifecycle/🟦️.ts";
import {AppChannelRequestSequence} from "../../../🔢️request-sequence/🟦️.ts";
import {ReplyLedger} from "../../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("refuses an impossible archive command before reading its payload",async()=>{
 for(const row of cases){
  const seq=128;
  const framing=Writer.create().uint32(52).uint32(seq).uint32(row.parentBytes).uint32(0).uint32(0).finish().byteLength;
  const pages=Math.ceil((framing+row.parentBytes)/4096);
  expect(pages>row.maximumPages).toBe(row.refusesBeforeRead);
  let reads=0, submissions=0;
  const payload=new Proxy({length:row.parentBytes},{get(value,property){
   if(property==="length")return value.length;
   reads++;
   throw Error("payload read");
  }}) as unknown as ArchiveBytes;
  const ledger=new ReplyLedger({ enqueue:()=>{submissions++;}, outcomes:()=>[] },new AppChannelRequestSequence(),1,new ChannelLifecycle());
  const command={ [row.command]:{seq,archive:{parent_pack:payload,parent_spr:[],members:[]}} } as AppCommandValue;
  await expect(ledger.send(command)).rejects.toThrow(row.refusesBeforeRead?`command ingress exceeds ${row.maximumPages} pages`:"payload read");
  expect(reads).toBe(row.refusesBeforeRead?0:1);
  expect(submissions).toBe(0);
  expect(ledger.size).toBe(0);
 }
});
