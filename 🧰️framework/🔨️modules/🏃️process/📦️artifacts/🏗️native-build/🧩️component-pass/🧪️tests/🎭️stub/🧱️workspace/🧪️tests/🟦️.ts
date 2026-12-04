import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {writeStubWorkspaceFilesV1} from "../🟦️.ts";

/** 🔒️ The hand-written lock of a stub workspace is exactly what Cargo writes: Cargo's own `generate-lockfile` on the same manifests is the independent oracle, and `--locked` proves Cargo accepts the hand-written one unchanged. */
const cargo=process.env.SEMIO_TEST_CARGO??"cargo";
const run=(args:readonly string[],cwd:string)=>spawnSync(cargo,[...args],{cwd,encoding:"utf8",timeout:90_000,killSignal:"SIGKILL"});
for(const packages of[["comp-a"],["comp-b","comp-a"],["hub","z","a-b"]])test("stub lock of "+packages.join(",")+" equals Cargo's own",()=>{
 const mine=mkdtempSync(join(tmpdir(),"stub-lock-")),theirs=mkdtempSync(join(tmpdir(),"stub-lock-"));
 try{
  writeStubWorkspaceFilesV1(mine,packages);writeStubWorkspaceFilesV1(theirs,packages);rmSync(join(theirs,"Cargo.lock"));
  const generated=run(["generate-lockfile","--offline"],theirs);expect(generated.status,generated.stderr).toBe(0);
  expect(readFileSync(join(mine,"Cargo.lock"),"utf8")).toBe(readFileSync(join(theirs,"Cargo.lock"),"utf8"));
  const locked=run(["metadata","--locked","--offline","--no-deps","--format-version","1"],mine);expect(locked.status,locked.stderr).toBe(0);
 }finally{rmSync(mine,{recursive:true,force:true});rmSync(theirs,{recursive:true,force:true});}
},120_000);
