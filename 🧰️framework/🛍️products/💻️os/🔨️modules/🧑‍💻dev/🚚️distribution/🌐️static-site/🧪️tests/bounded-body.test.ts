import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./bounded-body.json" with {type:"json"};
import {readStaticBodyV1,StaticBodyTooLargeV1} from "../🛰️routes/📥️bounded-body.ts";

test("bounded streamed admission agrees with the independent byte count",async()=>{
 using db=new Database(":memory:");
 for(const row of cases){
  let index=0,cancelled=false;
  const body=new ReadableStream<Uint8Array>({pull(controller){if(index===row.chunks.length)controller.close();else controller.enqueue(Uint8Array.from(row.chunks[index++]!));},cancel(){cancelled=true;}});
  const request=new Request("https://example.test/",{method:"POST",body,duplex:"half"} as RequestInit);
  const accepted=(db.query<{accepted:number},[number,number]>("select ?1 <= ?2 as accepted").get(row.chunks.flat().length,row.limit)!.accepted===1);
  expect(accepted).toBe(row.accepted);
  if(accepted)expect([...await readStaticBodyV1(request,row.limit)]).toEqual(row.bytes);
  else{await expect(readStaticBodyV1(request,row.limit)).rejects.toBeInstanceOf(StaticBodyTooLargeV1);expect(cancelled).toBe(true);}
 }
});
