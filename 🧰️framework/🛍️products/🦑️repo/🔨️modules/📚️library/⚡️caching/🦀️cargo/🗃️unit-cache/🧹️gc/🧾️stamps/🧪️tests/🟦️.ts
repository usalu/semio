/** 🧾️ The stamp memos of compiler lanes are bounded by age and count, and only they are removed. */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import corpus from "./🔣️.json" with {type:"json"};
import {pruneLaneStampsV1,staleStampsV1} from "../🟦️.ts";

test.each(corpus.cases)("$name",row=>{
 expect(staleStampsV1(row.files.map(([path,mtimeMs])=>({path:path as string,mtimeMs:mtimeMs as number})),corpus.policy,row.nowMs)).toEqual(row.dropped);
});

test("only the stamp files of the lanes are removed, a dry run removes nothing",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-stamps-")),put=(path:string,seconds:number)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),"12345");utimesSync(join(root,path),seconds,seconds);};
 try{
  put("l/d/m/ab/old",1);put("l/d/m/ab/new",100);put("l/p1/m/cd/old",1);put("l/d/prototype/build/unit",1);put("l/d/lane.json",1);
  const options={nowMs:101_000,policy:{maximumFiles:10,maximumAgeMilliseconds:50_000}};
  expect(pruneLaneStampsV1(root,{...options,dryRun:true})).toEqual({files:2,bytes:10});expect(existsSync(join(root,"l/d/m/ab/old"))).toBe(true);
  expect(pruneLaneStampsV1(root,{...options,dryRun:false})).toEqual({files:2,bytes:10});
  expect(["l/d/m/ab/old","l/p1/m/cd/old","l/d/m/ab/new","l/d/prototype/build/unit","l/d/lane.json"].map(path=>existsSync(join(root,path)))).toEqual([false,false,true,true,true]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
