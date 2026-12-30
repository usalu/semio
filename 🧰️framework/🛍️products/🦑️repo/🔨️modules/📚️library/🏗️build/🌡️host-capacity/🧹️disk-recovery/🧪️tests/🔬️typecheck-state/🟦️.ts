/** 🔬️ Contract: the type check state of a checkout that is gone goes with `repo cache gc` and when the volume is short, a day after its last write; the state of a checkout that exists stays however old, and so does an entry that cannot say its checkout. The names of the entries are proven by two that were found on a real machine and by the digest `openssl` prints.
 * @see ../../🧺️bounds/🔬️typecheck-state/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {DISK_WRITERS_V1} from "../../🟦️.ts";
import {DISK_BOUNDS_V1} from "../../🧺️bounds/🟦️.ts";
import {typecheckStateCheckoutV1,typecheckStateRootV1} from "../../🧺️bounds/🔬️typecheck-state/🟦️.ts";
import {collectMachineBoundsV1,realDiskWritersV1} from "../../🔌️real/🟦️.ts";
import table from "./🔣️.json" with {type:"json"};

const roots:string[]=[],fresh=(tag:string)=>{const root=mkdtempSync(join(tmpdir(),tag+"-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("an entry names its checkout by the digest of the path, as two real entries and openssl say",()=>{
 for(const row of table.digests){
  expect(typecheckStateCheckoutV1(row.name,[row.checkout+"/a/b/tsconfig.json"])).toBe(row.checkout);
  const other=spawnSync("openssl",["dgst","-sha256"],{input:row.checkout,encoding:"utf8"});
  if(other.status===0)expect(other.stdout).toContain(row.name);
 }
 expect(typecheckStateCheckoutV1("000000000000",["/a/b/tsconfig.json"])).toBeUndefined();
});

test("the state is a registered writer that a short volume frees, with both languages",()=>{
 const row=DISK_WRITERS_V1.find(item=>item.id==="typecheck-state")!;
 expect([row.class,row.relief,row.collector,row.command,row.floor]).toEqual(["derivable","host","age-prune","repo cache gc",true]);
 expect(row.bound.en).toContain("access time");expect(row.bound.de).toContain("Zugriffszeit");
 expect(DISK_BOUNDS_V1.typecheckState).toEqual({maximumAgeMilliseconds:86400000,keepNewest:0});
});

test("only the old state of a checkout that is gone goes, a dry run removes nothing",async()=>{
 const home=fresh("tc-home"),checkouts=fresh("tc-checkouts"),now=Date.now(),context={workspace:home,home,tmp:fresh("tc-tmp"),uid:501,environment:{},now:()=>now,alive:()=>false},state=typecheckStateRootV1({},home),names=new Map<string,string>();
 for(const row of table.entries){
  const checkout=join(checkouts,row.id.replaceAll(/[^a-z]/gu,"-")),name=createHash("sha256").update(checkout).digest("hex").slice(0,12),folder=join(state,name),at=new Date(now-row.ageHours*3600000);
  if(row.exists)mkdirSync(checkout);
  mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"library.tsbuildinfo"),"x".repeat(9000));
  if(row.config)writeFileSync(join(folder,"library.tsconfig.json"),JSON.stringify({extends:join(checkout,"packages","tsconfig.json")}));
  for(const path of[...readdirSync(folder).map(file=>join(folder,file)),folder])utimesSync(path,at,at);
  names.set(row.id,folder);
 }
 expect(realDiskWritersV1(context).some(writer=>writer.row.id==="typecheck-state")).toBe(true);
 await collectMachineBoundsV1({...context,dryRun:true},"en");
 for(const folder of names.values())expect(existsSync(folder)).toBe(true);
 const done=await collectMachineBoundsV1(context,"en");
 expect(done.freed["typecheck-state"]).toBeGreaterThan(0);
 for(const row of table.entries)expect(existsSync(names.get(row.id)!),row.id).toBe(!row.goes);
});
