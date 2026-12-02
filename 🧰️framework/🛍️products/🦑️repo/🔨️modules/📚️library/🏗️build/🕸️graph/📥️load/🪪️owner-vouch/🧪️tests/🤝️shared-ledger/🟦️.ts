/** 🤝️ Contract: the vouch ledger is shared by every selected read, and it vouches for an owner only together with the digest of the path rows it was verified with. A second scope that holds the same owner with the same rows probes nothing of it, an owner with other rows is probed, and an edit to one owner's file re-probes that owner alone, in every scope that holds it. The probed owners of every step equal an independent model written in Python.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {spawnSync} from "node:child_process";
import {openOwnerVouchV1,ownerRowsDigestV1,vouchedOwnerV1} from "../../🟦️.ts";
import type {JournalFeedV1,JournalRowV1} from "../../../🗞️journal-clean/🟦️.ts";
import fixture from "./🔣️.json";

type ChangeV1=readonly [string,0|1,string];
const feedOf=(rows:readonly ChangeV1[]):JournalFeedV1=>({excluder:()=>()=>false,cursor:async()=>({epoch:"e1",seq:10}),since:async()=>({exact:true,cursor:{epoch:"e1",seq:12},rows})});
const changesOf=(rows:readonly (readonly (string|number)[])[]):ChangeV1[]=>rows.map(([kind,flag,path])=>[kind as string,flag as 0|1,path as string] as const);
const rowsOf=(root:string,name:keyof typeof fixture.rows):JournalRowV1[]=>fixture.rows[name].map(([kind,path,fact])=>({kind:kind as string,path:root+"/"+path,fact}));

async function run(root:string,file:string,steps:typeof fixture.steps){
  const probes:string[][]=[];
  for(const step of steps){
    const vouch=await openOwnerVouchV1({feed:feedOf(changesOf(step.changes)),root,file,key:"format",insensitive:false}),probed:string[]=[];
    for(const [owner,variant] of Object.entries(fixture.scopes[step.read as keyof typeof fixture.scopes])){
      const rows=rowsOf(root,variant as keyof typeof fixture.rows);
      await vouchedOwnerV1(vouch,owner,async (all,clean)=>{if(all.some(row=>clean?.(row)!==true))probed.push(owner);return true;}).hold(rows);
    }
    vouch.flush();probes.push(probed.sort());
  }
  return probes;
}

test("two scopes share the ledger: shared owners are not probed again, an edit re-probes its owner alone, equal to an independent model",async()=>{
  const root=mkdtempSync(join(tmpdir(),"shared-ledger-"));
  try{
    for(const name of ["a","b","c","d"])mkdirSync(join(root,"pkg",name),{recursive:true});
    const actual=await run(root,join(root,"owners.vouched.json"),fixture.steps);
    expect(actual).toEqual(fixture.steps.map(step=>step.expect.probed));
    const model=spawnSync("python3",["-I",join(dirname(fileURLToPath(import.meta.url)),"🐍️.py")],{input:JSON.stringify(fixture)});
    expect(model.stderr.toString()).toBe("");
    expect(JSON.parse(model.stdout.toString())).toEqual(actual);
  }finally{rmSync(root,{recursive:true,force:true});}
});

test("the digest moves with the rows of one owner only and ignores their order",()=>{
  const rows=rowsOf("/w","a"),wider=rowsOf("/w","a-wider");
  expect(ownerRowsDigestV1("o",[...rows].reverse())).toBe(ownerRowsDigestV1("o",rows));
  expect(ownerRowsDigestV1("o",wider)).not.toBe(ownerRowsDigestV1("o",rows));
  expect(ownerRowsDigestV1("p",rows)).not.toBe(ownerRowsDigestV1("o",rows));
  expect(ownerRowsDigestV1("o",rows.map(row=>({...row,fact:9})))).not.toBe(ownerRowsDigestV1("o",rows));
});

test("opening the shared ledger drops the per-scope ledgers of the old format",async()=>{
  const root=mkdtempSync(join(tmpdir(),"shared-ledger-"));
  try{
    writeFileSync(join(root,"abc.vouched.json"),"{}");writeFileSync(join(root,"keep.txt"),"x");
    await openOwnerVouchV1({feed:feedOf([]),root,file:join(root,"owners.vouched.json"),key:"format",insensitive:false});
    expect(readdirSync(root).sort()).toEqual(["keep.txt"]);
    expect(readFileSync(join(root,"keep.txt"),"utf8")).toBe("x");
  }finally{rmSync(root,{recursive:true,force:true});}
});
