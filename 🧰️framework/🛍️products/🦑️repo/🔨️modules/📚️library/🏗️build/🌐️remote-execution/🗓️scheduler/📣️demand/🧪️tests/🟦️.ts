/** 📣️ Contract: what wants one worker (queued operations it may take, operations pinned to it, declined operations within the window) and the ledger of declined operations equal an independent Python judgment over hand-written vectors.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {DemandLedgerV1,remoteDemandOfV1} from "../🟦️.ts";
import {readRemoteExecutionPolicyV1} from "../../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const oracle=():{counts:unknown[];ledger:unknown[]}=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8",input:JSON.stringify(vectors)});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};

test("the demand of a worker equals the independent judgment and the hand-written expectation",()=>{
 const expected=oracle().counts;
 for(const [index,row] of vectors.cases.entries()){
  const counts=remoteDemandOfV1(row.origin,{nowMs:vectors.nowMs,windowMilliseconds:vectors.windowMilliseconds,declined:row.declined as never,queued:row.queued as never});
  expect(counts,row.id).toEqual(row.counts);
  expect(counts,row.id).toEqual(expected[index] as never);
 }
});

test("the ledger keeps one entry per requester and operation inside the window and settles by requester",()=>{
 const expected=oracle().ledger;
 for(const [index,row] of vectors.ledger.entries()){
  const ledger=new DemandLedgerV1(vectors.windowMilliseconds,row.maximum);let live:readonly unknown[]=[];
  for(const step of row.steps as unknown as readonly (readonly (string|number)[])[]){
   if(step[0]==="record")ledger.record(step[1] as string,step[2] as string,step[3] as number,step[4] as string|undefined);
   else if(step[0]==="settle")ledger.settle(step[1] as string,step[2] as string|undefined);
   else live=ledger.live(step[1] as number).map(entry=>[entry.key,entry.atMs]);
  }
  expect(live,row.id).toEqual(row.live);
  expect(live,row.id).toEqual(expected[index] as never);
 }
});

test("authored scheduler policy requires bounded demand limits",()=>{
 const authored=readRemoteExecutionPolicyV1();
 for(const row of vectors.policyAdmission){
  const server:Record<string,unknown>={...authored.server,...row.set};
  if(row.unset!==undefined)delete server[row.unset];
  const validate=()=>readRemoteExecutionPolicyV1({...authored,server});
  if(row.accepted)expect(validate().server,row.id).toEqual(server);
  else expect(validate,row.id).toThrow("Closed remote execution policy required");
 }
});
