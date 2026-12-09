/** 🎟️ Contract: the waiters of the persistent snapshot are served in arrival order, a crashed or silent waiter never blocks the ones behind it, and a holder of the lease is never entered twice.
 * @see ../../⏩️advance/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync,existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotQueueHeadV1,snapshotWithBaseLockV1} from "../../⏩️advance/🟦️.ts";

const scratch=()=>mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-queue-"));
const ticket=(queue:string,name:string,touchedMs:number)=>{mkdirSync(queue,{recursive:true});const path=join(queue,name);writeFileSync(path,"");const at=new Date(touchedMs);utimesSync(path,at,at);return path;};

test("the oldest live ticket is the head; dead owners and silent tickets are skipped and removed",()=>{
 const directory=scratch(),queue=join(directory,"q"),now=1_000_000_000_000;
 try{
  const first=ticket(queue,"0000000000000001-10-aa",now-1000),second=ticket(queue,"0000000000000002-11-bb",now-500),dead=ticket(queue,"0000000000000000-12-cc",now-100),silent=ticket(queue,"0000000000000000-13-dd",now-60_000);
  const alive=(pid:number)=>pid!==12;
  expect(snapshotQueueHeadV1(queue,first,now,policy,alive)).toBe(true);
  expect(snapshotQueueHeadV1(queue,second,now,policy,alive)).toBe(false);
  expect(existsSync(dead)&&existsSync(silent)).toBe(false);
  rmSync(first);
  expect(snapshotQueueHeadV1(queue,second,now,policy,alive)).toBe(true);
  expect(snapshotQueueHeadV1(join(directory,"missing"),join(directory,"missing","x"),now,policy,alive)).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("two contenders for the lease run one after the other, in arrival order, and leave no ticket",async()=>{
 const directory=scratch(),order:string[]=[];
 try{
  let open=()=>{};const gate=new Promise<void>(done=>{open=done;});
  const first=snapshotWithBaseLockV1(directory,async()=>{order.push("first:in");await gate;order.push("first:out");},{},policy);
  await new Promise(done=>setTimeout(done,30));
  const second=snapshotWithBaseLockV1(directory,async()=>{order.push("second:in");},{},policy);
  await new Promise(done=>setTimeout(done,250));
  expect(order).toEqual(["first:in"]);
  open();
  await Promise.all([first,second]);
  expect(order).toEqual(["first:in","first:out","second:in"]);
  expect(existsSync(join(directory,policy.incremental.lane+policy.incremental.queueSuffix,"x"))).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
