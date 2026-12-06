/** 🧊️ Contract: a restarted worker of a read over a frozen source skips the probe of every owner an earlier worker of the same source verified, because nothing of the source can have changed; an owner with other rows, a row outside the source and a ledger of another source are probed in full. Equal to an independent Python model.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {spawnSync} from "node:child_process";
import {immutableJournalFeedV1,openOwnerVouchV1,vouchedOwnerV1} from "../../🟦️.ts";
import type {JournalRowV1} from "../../../🗞️journal-clean/🟦️.ts";
import fixture from "./🔣️.json";

const rowsOf=(root:string,name:keyof typeof fixture.rows):JournalRowV1[]=>fixture.rows[name].map(([kind,path,fact])=>({kind:kind as string,path:(path as string).startsWith("/")?path as string:root+"/"+path,fact}));

test("the feed of a frozen source answers exactly for its own cursor and refuses every other",async()=>{
  const feed=immutableJournalFeedV1("lane-1"),cursor=await feed.cursor();
  expect(cursor).toEqual({epoch:expect.stringMatching(/^[a-f0-9]{64}$/u),seq:0});
  expect(await feed.since(cursor as {epoch:string;seq:number},[""])).toEqual({exact:true,cursor,rows:[]});
  expect(await feed.since({epoch:"other",seq:0},[""])).toEqual({exact:false});
  expect(await immutableJournalFeedV1("lane-2").since(cursor as {epoch:string;seq:number},[""])).toEqual({exact:false});
});

test("a restarted worker of the same frozen source repeats no completed owner check, equal to an independent model",async()=>{
  const root=mkdtempSync(join(tmpdir(),"immutable-vouch-")),file=join(root,"owners.vouched.json"),probes:string[][]=[];
  try{
    for(const name of ["a","b"])mkdirSync(join(root,"pkg",name),{recursive:true});
    for(const step of fixture.steps){
      const vouch=await openOwnerVouchV1({feed:immutableJournalFeedV1(step.source),root,file,key:"format",insensitive:false}),probed:string[]=[];
      for(const [owner,variant] of Object.entries(fixture.owners[step.read as keyof typeof fixture.owners])){
        await vouchedOwnerV1(vouch,owner,async(all,clean)=>{if(all.some(row=>clean?.(row)!==true))probed.push(owner);return true;}).hold(rowsOf(root,variant as keyof typeof fixture.rows));
      }
      vouch.flush();probes.push(probed.sort());
    }
    expect(probes).toEqual(fixture.steps.map(step=>step.expect.probed));
    const model=spawnSync("python3",["-I",join(dirname(fileURLToPath(import.meta.url)),"🐍️.py")],{input:JSON.stringify(fixture)});
    expect(model.stderr.toString()).toBe("");
    expect(JSON.parse(model.stdout.toString())).toEqual(probes);
  }finally{rmSync(root,{recursive:true,force:true});}
});
