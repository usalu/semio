import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { calmByPollingV1,createCommitOrderV1 } from "../🟦️.ts";
import cases from "./cases.json" with {type:"json"};

test.each(cases)("$id", async row=>{
 let clock=0,polls=0;
 const actual=await calmByPollingV1({
  now:()=>clock,turn:async()=>{clock++;},wait:()=>new Promise(()=>{}),
  poll:async()=>{const value=row.polls[polls++];return value==="busy"?null:{moreWork:value==="more"};},
 },row.limit);
 using db=new Database(":memory:");
 expect(db.query(`select exists(select 1 from json_each(?1) as first where first.key + 2 < ?2 and (select count(*) from json_each(?1) as next where next.key between first.key and first.key + 2 and next.value = 'idle') = 3) as calm`).get(JSON.stringify(row.polls),row.limit)).toEqual({calm:Number(row.outcome)});
 expect(actual).toBe(row.outcome);
});
test("a second committing input and a later read stay behind held work while another actor proceeds", async()=>{
 const order=createCommitOrderV1({busy:()=>false,polls:()=>0,changed:async()=>{},turn:async()=>{}});
 const first=await order.hold(1,true), nested=await order.hold(1,false);
 let secondReady=false,readReady=false;
 const second=order.hold(1,true).then(release=>{secondReady=true;return release;});
 const reading=order.turn(1).then(()=>{readReady=true;});
 const independent=await order.hold(2,true);
 independent(); first();
 await Promise.resolve();
 expect([secondReady,readReady]).toEqual([false,false]);
 nested();
 const releaseSecond=await second;
 expect([secondReady,readReady]).toEqual([true,false]);
 releaseSecond(); releaseSecond();
 await reading;
 expect(readReady).toBe(true);
});
test("a follow-up rechecks after it quiets and a newer commit extends the wait", async()=>{
 let busy=true,polls=0,settled=false;
 let changed=Promise.withResolvers<void>();
 const order=createCommitOrderV1({busy:()=>busy,polls:()=>polls,changed:()=>changed.promise,turn:async()=>{}});
 order.committed(1);
 const pending=order.settled(1).then(()=>{settled=true;});
 await Promise.resolve();
 expect(settled).toBe(false);
 order.committed(1);
 polls++;busy=false;
 changed.resolve();
 changed=Promise.withResolvers<void>();
 await pending;
 expect(settled).toBe(true);
});
