import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {linkSync,mkdtempSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {putCasObjectSyncV1} from "../../../../../../🏗️build/🗄️cas/🗃️store/🔁️sync/🟦️.ts";
import {casRootV1} from "../../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {restoreUnitV1,type UnitEntryV1} from "../../🟦️.ts";

/** ♻️ Contract: restoring a cached unit into a lane that already holds exactly its bytes keeps the file, its inode and its hard links (only the time is refreshed), so a build that shares the lane and transfers that file never sees it swapped; other bytes are replaced. The fixture and an independent Python model agree on the digests.
 * @see ./🐍️.py */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const entry=(sha256:string,bytes:number):UnitEntryV1=>({version:1,key:"b".repeat(64),crate:"fixture",dependencies:[],environment:[],outputs:[{name:"libfixture-canon.dylib",sha256,bytes,executable:true}],stderr:null,stdout:null,createdMs:1,provenance:null} as UnitEntryV1);

test("a restore keeps an output that already holds the cached bytes and replaces one that does not",()=>{
 for(const row of fixture.cases){
  const root=realpathSync(mkdtempSync(join(tmpdir(),"restore-idempotent-")));scratch.push(root);
  const outDir=join(root,"out"),first=putCasObjectSyncV1(casRootV1(),row.first),second=putCasObjectSyncV1(casRootV1(),row.second);
  restoreUnitV1(root,entry(first,row.first.length),{outDir,laneRoot:undefined,stampDirectory:undefined});
  const named=join(outDir,"libfixture-cargo.dylib");linkSync(join(outDir,"libfixture-canon.dylib"),named);
  const before=statSync(join(outDir,"libfixture-canon.dylib"),{bigint:true});
  restoreUnitV1(root,entry(second,row.second.length),{outDir,laneRoot:undefined,stampDirectory:undefined});
  const after=statSync(join(outDir,"libfixture-canon.dylib"),{bigint:true});
  expect(after.ino===before.ino,row.label).toBe(row.inodeKept);
  expect(readFileSync(join(outDir,"libfixture-canon.dylib"),"utf8")).toBe(row.second);
  expect(readFileSync(named,"utf8")).toBe(row.inodeKept?row.second:row.first);
  expect((after.mode&0o111n)!==0n).toBe(true);
 }
});

test("an independent Python model agrees on the digests and the identity law",()=>{
 const model=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 const expected=JSON.parse(model.stdout) as {digest:string;inodeKept:boolean}[];
 expect(expected.map(row=>row.inodeKept)).toEqual(fixture.cases.map(row=>row.first===row.second));
 for(const [index,row] of fixture.cases.entries())expect(putCasObjectSyncV1(casRootV1(),row.second)).toBe(expected[index]!.digest);
});
