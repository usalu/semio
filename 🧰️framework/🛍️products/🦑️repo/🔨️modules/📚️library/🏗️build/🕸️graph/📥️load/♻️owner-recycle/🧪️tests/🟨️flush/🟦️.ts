/** 💾 Contract: a worker that leaves the owners it completed (a heavy owner that fell back to the parent, an abort) makes the owner checkpoint and the vouch ledger durable, each on its own, so a failing holder never keeps the other from landing; a restarted worker then finds the recorded owners vouched. Equal to an independent CPython model.
 * @see ../../🟦️.ts `flushOwnerProgressV1` */
import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {openOwnerVouchV1,ownerVouchFileV1} from "../../../🪪️owner-vouch/🟦️.ts";
import type {JournalFeedV1} from "../../../🗞️journal-clean/🟦️.ts";
import {flushOwnerProgressV1} from "../../🟦️.ts";
import fixture from "./🔣️.json";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const digestOf=(owner:string)=>createHash("sha256").update(owner).digest("hex");
const feed:JournalFeedV1={excluder:()=>()=>false,cursor:async()=>({epoch:"e1",seq:1}),since:async()=>({exact:true,cursor:{epoch:"e1",seq:2},rows:[]})};

test("every holder is flushed on its own and the count equals an independent model",()=>{
 const model=spawnSync(requireTestToolV1("python"),["-I",join(dirname(fileURLToPath(import.meta.url)),"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(model.stderr).toBe("");
 const actual=fixture.cases.map(row=>{
  const landed:string[]=[];
  const holders=row.holders.map((kind,at)=>kind==="absent"?undefined:{flush:(final?:boolean)=>{if(final!==true)throw new Error("final flush required");if(kind==="fail")throw new Error("disk");landed.push(String(at));}});
  const flushed=flushOwnerProgressV1(holders);
  expect(landed.length).toBe(flushed);
  return flushed;
 });
 expect(actual).toEqual(JSON.parse(model.stdout));
});

test("a vouch whose owners were recorded below the flush threshold is durable after the handoff even when the checkpoint fails, and a restarted worker finds them vouched",async()=>{
 const root=mkdtempSync(join(tmpdir(),"owner-flush-")),file=join(root,"owners.vouched.json");
 try{
  const first=await openOwnerVouchV1({feed,root,file,key:"k",insensitive:false});
  for(const owner of fixture.owners)first.record(digestOf(owner));
  expect(existsSync(ownerVouchFileV1(file,"e1"))).toBe(false);
  expect(flushOwnerProgressV1([{flush:()=>{throw new Error("checkpoint");}},first])).toBe(1);
  expect(existsSync(ownerVouchFileV1(file,"e1"))).toBe(true);
  const again=await openOwnerVouchV1({feed,root,file,key:"k",insensitive:false});
  expect(again.counts().vouched).toBe(fixture.owners.length);
  expect(again.counts().reason).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
