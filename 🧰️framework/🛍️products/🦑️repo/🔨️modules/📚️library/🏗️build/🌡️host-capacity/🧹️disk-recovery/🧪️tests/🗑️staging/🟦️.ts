import {expect,mock,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import fixtures from "./🔣️.json" with {type:"json"};
import {DISK_BOUNDS_V1} from "../../🧺️bounds/🟦️.ts";

test("the leaked staging collector opens only idle repo-owned candidates",async()=>{
 const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"staging-law-")),now=Date.now();
 const fs=await import("node:fs/promises"),original=fs.readdir,opened=new Set<string>();
 const track=(...args:Parameters<typeof original>)=>{
  const [path]=args;
  if(typeof path==="string"&&dirname(path)===scratch)opened.add(path);
  return original(...args);
 };
 mock.module("node:fs/promises",()=>({...fs,readdir:track}));
 try{
  for(const row of fixtures){
   const path=join(scratch,row.name),file=join(path,"material");
   mkdirSync(path);writeFileSync(file,"test");
   const age=row.recent?0:DISK_BOUNDS_V1.temporaryDirectories.maximumAgeMilliseconds+10000;
   const stamp=new Date(now-age);utimesSync(file,stamp,stamp);utimesSync(path,stamp,stamp);
  }
  const {realDiskWritersV1}=await import("../../🔌️real/🟦️.ts");
  const collector=realDiskWritersV1({workspace:scratch,home:scratch,tmp:scratch,uid:0,environment:{},now:()=>now,alive:pid=>pid===45678})
   .find(writer=>writer.row.id==="leaked-staging")!;
  if(!collector.collect)throw Error("Leaked staging collector required");
  expect(await collector.collect({needBytes:1})).toBeGreaterThan(0);
  expect([...opened].sort()).toEqual(fixtures.filter(row=>row.inspect).map(row=>join(scratch,row.name)).sort());
  for(const row of fixtures)expect(existsSync(join(scratch,row.name))).toBe(!row.remove);
 }finally{
  mock.module("node:fs/promises",()=>({...fs,readdir:original}));
  rmSync(scratch,{recursive:true,force:true});
 }
});
