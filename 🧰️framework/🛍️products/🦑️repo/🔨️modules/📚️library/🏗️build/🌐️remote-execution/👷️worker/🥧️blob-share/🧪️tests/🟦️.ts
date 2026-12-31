/** 🥧️ Law: the inputs a worker keeps of lent work take a small share of a full disk and never less than their minimum; the bound of the policy stays the upper end.
 * @see ../🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {remoteExecutionBlobBoundBytesV1} from "../../🟦️.ts";
import {remoteExecutionBlobShareBytesV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}),model=JSON.parse(run.stdout||"{}") as Record<string,number>;
const freeOf=(item:typeof fixture.cases[number])=>item.freeBytes.map(bytes=>bytes??undefined);

test("every case equals the independent model",()=>{
 expect(run.stderr).toBe("");
 for(const item of fixture.cases)expect(remoteExecutionBlobShareBytesV1({cacheBytes:item.cacheBytes,freeBytes:freeOf(item)}),item.id).toBe(model[item.id]===-1?Infinity:model[item.id]!);
});

test("the policy's bound stays the upper end, and the disk rules may lower it further",()=>{
 const maximumBytes=12*2**30;
 for(const item of fixture.cases){
  const [workFreeBytes,hostFreeBytes]=freeOf(item),share=remoteExecutionBlobShareBytesV1({cacheBytes:item.cacheBytes,freeBytes:[workFreeBytes,hostFreeBytes]});
  const bound=remoteExecutionBlobBoundBytesV1({maximumBytes:Math.min(maximumBytes,share),cacheBytes:item.cacheBytes,workFreeBytes,keepWorkBytes:0,hostFreeBytes,hostReserveBytes:0});
  expect(bound,item.id).toBeLessThanOrEqual(Math.min(maximumBytes,share));
 }
});

