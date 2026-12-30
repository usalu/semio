/** 🧪️ A sealed copy that a living process runs from is never pruned: the shared cases (also decided by the Python oracle), real processes and injected process tables, on scratch folders only.
 * @see ../🟦️.ts `pruneCodeSnapshotsV1` */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {claimSealed} from "../../🔁️replica/🛟️supervisor/🟦️.ts";
import {CODE_SNAPSHOT_LAYOUT_V1,claimCodeSnapshotV1,codeSnapshotDirectoryV1,codeUseDirectoryV1,codeUseHoldsV1,pruneCodeSnapshotsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🪧️code-use.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"code-use-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const digests=["a","b","c"].map(letter=>letter.repeat(64));
function sealed():string{
 const root=temp();
 digests.forEach((digest,at)=>{const directory=codeSnapshotDirectoryV1(root,digest);mkdirSync(join(directory,"files"),{recursive:true});writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs:1000+at,moduleRoot:"m",files:[]}));});
 return root;
}
const kept=(root:string):boolean=>existsSync(codeSnapshotDirectoryV1(root,digests[0]!));

test("the cases, the schema of a note and the Python oracle",async()=>{
 for(const row of fixture.cases)expect([row.name,codeUseHoldsV1(row.markedMs??undefined,row.seen as number,fixture.toleranceMs)]).toEqual([row.name,row.holds]);
 const root=sealed();
 await claimCodeSnapshotV1(root,digests[0]!,4242,5000);
 const note=JSON.parse(await Bun.file(join(codeUseDirectoryV1(root),readdirSync(codeUseDirectoryV1(root))[0]!)).text()) as unknown;
 const check=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/CodeUse"});
 expect([check(note),check.errors??[],CODE_SNAPSHOT_LAYOUT_V1.useDirectory]).toEqual([true,[],"use"]);
 const ran=spawnSync("python3",["-I",join(import.meta.dir,"🪧️code-use.py")],{encoding:"utf8"});
 expect([ran.status,ran.stdout.trim()]).toEqual([0,`${fixture.cases.length} cases, 0 failed`]);
});

test("the copy a living process runs from survives every prune and goes once the process has ended",async()=>{
 const root=sealed(),child=Bun.spawn([process.execPath,"-e","setInterval(()=>{},1000)"],{stdout:"ignore",stderr:"ignore"});
 try{
  await claimCodeSnapshotV1(root,digests[0]!,child.pid);
  expect([await pruneCodeSnapshotsV1(root,2),kept(root)]).toEqual([[],true]);
  expect([await pruneCodeSnapshotsV1(root,0),kept(root)]).toEqual([[digests[2]!,digests[1]!],true]);
 }finally{child.kill("SIGKILL");await child.exited;}
 expect([await pruneCodeSnapshotsV1(root,0),kept(root),readdirSync(codeUseDirectoryV1(root))]).toEqual([[digests[0]!],false,[]]);
});

test("a pid that went to another process frees the copy, an unknown table or an unreadable note keeps it",async()=>{
 for(const[seen,note,survives]of [[9_000_000,undefined,false],["unknown",undefined,true],[1,undefined,true],[1,"not json",true],["gone","not json",false]] as const){
  const root=sealed();
  await claimCodeSnapshotV1(root,digests[0]!,4242,5_000_000);
  if(note!==undefined)writeFileSync(join(codeUseDirectoryV1(root),readdirSync(codeUseDirectoryV1(root))[0]!),note);
  await pruneCodeSnapshotsV1(root,2,Date.now(),()=>seen);
  expect([seen,note,kept(root)]).toEqual([seen,note,survives]);
 }
});

test("notes that cannot be listed count as use",async()=>{
 const root=sealed();
 writeFileSync(codeUseDirectoryV1(root),"a file where the notes belong");
 expect([await pruneCodeSnapshotsV1(root,2),kept(root)]).toEqual([[],true]);
});

test("the supervisor notes a base only when it is the files of a sealed copy",()=>{
 const root=sealed();
 claimSealed(root,root,process.pid);claimSealed(root,join(codeSnapshotDirectoryV1(root,digests[0]!),"files"),undefined);
 expect(existsSync(codeUseDirectoryV1(root))).toBe(false);
 claimSealed(root,join(codeSnapshotDirectoryV1(root,digests[0]!),"files"),process.pid);
 expect(readdirSync(codeUseDirectoryV1(root))).toEqual([`${"a".repeat(12)}-${process.pid}.json`]);
});
