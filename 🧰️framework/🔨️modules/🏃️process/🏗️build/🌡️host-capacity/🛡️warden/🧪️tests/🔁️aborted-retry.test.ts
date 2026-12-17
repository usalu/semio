import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {randomUUID} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {HostWardenCancelledErrorV1,retryAfterHostWardenCancelV1} from "../🔁️loop/🟦️.ts";
import fixture from "./🔁️aborted-retry.json" with {type:"json"};

test("an aborted retry owner never announces another attempt",async()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,sys; print(json.dumps([[1,0] if x['aborted'] else [2,2] for x in json.load(sys.stdin)['cases']]))"],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status).toBe(0);const expected=JSON.parse(oracle.stdout) as number[][];
 for(const [index,row] of fixture.cases.entries()){
  const controller=new AbortController(),failure=new HostWardenCancelledErrorV1([{version:1,pid:1,start:"s",kind:"cargo",owner:"o",command:"c",megabytes:1,atMs:1,reason:"danger",ancestors:[]}]),notices:string[]=[];let attempts=0;
  const run=retryAfterHostWardenCancelV1(async()=>{attempts++;if(attempts===1){if(row.aborted)controller.abort(failure);throw failure;}return "ok";},{directory:join(tmpdir(),"warden-retry-"+randomUUID()),signal:controller.signal,report:line=>notices.push(line)});
  if(row.aborted)await expect(run).rejects.toBe(failure);else expect(await run).toBe("ok");
  expect([attempts,notices.length],row.name).toEqual(expected[index]);expect([row.attempts,row.notices]).toEqual(expected[index]);
 }
});
