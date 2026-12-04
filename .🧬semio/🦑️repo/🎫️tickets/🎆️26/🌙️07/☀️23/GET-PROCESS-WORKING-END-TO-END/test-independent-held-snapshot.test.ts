/** 🧪️ Checks independent capture of a held source with shared vectors. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {tmpdir} from "node:os";
import {snapshotCaptureV1,snapshotRunV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import {snapshotTestRepoV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧪️tests/🚪️gate/🟦️.ts";
import {acceptedVerdict} from "./run-held-viewer-snapshot.ts";
import fixture from "./independent-held-snapshot.fixture.json" with {type:"json"};

test("an independent capture preserves the authored cut",async()=>{
 const dir=mkdtempSync(join(tmpdir(),"semio-held-"));
 try{
  const root=join(dir,"live"),firstBase=join(dir,"first"),secondBase=join(dir,"second");
  mkdirSync(join(root,"🧰️framework"),{recursive:true});
  writeFileSync(join(root,"🧰️framework","a"),"original");
  writeFileSync(join(root,"package.json"),"{}");
  const ports={heavyMembers:[],link:async()=>{},sleep:async()=>{}};
  const first=await snapshotCaptureV1({root,lane:"one"},{...ports,base:firstBase});
  for(const row of fixture.cases){
   if(row.mutate)writeFileSync(join(first.snapshotRoot,"🧰️framework","a"),"different");
   if(row.alias){rmSync(join(first.snapshotRoot,"🧰️framework","a"));symlinkSync(join(root,"🧰️framework","a"),join(first.snapshotRoot,"🧰️framework","a"));}
   const next=await snapshotCaptureV1({root:first.snapshotRoot,lane:row.id},{...ports,base:secondBase});
   expect(next.consistent).toBe(true);
   expect(next.digest===first.digest).toBe(row.equal);
  }
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("expected source is checked before an independent child starts",async()=>{
 const dir=mkdtempSync(join(tmpdir(),"semio-held-run-"));
 try{
  const root=join(dir,"live"),output=join(dir,"child"),firstBase=join(dir,"first");
  mkdirSync(join(root,"🧰️framework"),{recursive:true});
  writeFileSync(join(root,"🧰️framework","a"),"original");
  writeFileSync(join(root,"Cargo.lock"),"original");
  writeFileSync(join(root,"repo.mjs"),`import {existsSync,writeFileSync} from "node:fs"; if(existsSync(process.env.PHASE))process.exit(71); writeFileSync("Cargo.lock", "modified"); writeFileSync(process.env.PROBE, process.env.SEMIO_SOURCE_SNAPSHOT);`);
  const ports={heavyMembers:[],link:async()=>{},sleep:async()=>{}};
  const first=await snapshotCaptureV1({root,lane:"one"},{...ports,base:firstBase});
  const request={root:first.snapshotRoot,cwd:first.snapshotRoot,operation:["cargo"],mode:"root" as const,entry:join(first.snapshotRoot,"repo.mjs"),arguments:["cargo"],environment:{SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_FRESH:"1",PROBE:output,PHASE:join(dir,"phase")},isolated:true};
  let phaseRuns=0;
  const options={...ports,base:join(dir,"second"),repoCommand:snapshotTestRepoV1,notice:()=>{},runCapture:async(work:()=>Promise<unknown>)=>{phaseRuns++;writeFileSync(join(dir,"phase"),"held");try{return await work();}finally{rmSync(join(dir,"phase"));}}};
  const alias=join(dir,"alias");symlinkSync(first.snapshotRoot,alias,"dir");
  await expect(snapshotRunV1({...request,root:alias,cwd:alias,entry:join(alias,"repo.mjs"),expectedDigest:first.digest},{...options,base:join(dir,"alias-base")})).rejects.toThrow("Isolated exact source snapshot required");
  await expect(snapshotRunV1({...request,expectedDigest:"sha256:"+"0".repeat(64)},options)).rejects.toThrow("Expected source snapshot digest");
  expect(()=>readFileSync(output)).toThrow();
  const result=await snapshotRunV1({...request,expectedDigest:first.digest},{...options,base:join(dir,"third")});
  expect(result.kind).toBe("spawned");
  if(result.kind!=="spawned")throw Error("Expected child");
  expect(result.code).toBe(0);
  expect(phaseRuns).toBe(2);
  expect(result.receipt.digest).toBe(first.digest);
  expect(readFileSync(output,"utf8")).toBe(first.digest);
  expect(readFileSync(join(first.snapshotRoot,"Cargo.lock"),"utf8")).toBe("original");
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("managed verdict requires one valid source result",()=>{
 const digest="sha256:"+"a".repeat(64),valid="The 4 files this command used are unchanged on the live tree: the result holds for it.",bound=`Result is bound to source snapshot ${digest.slice(0,19)} (root).`;
 expect(acceptedVerdict([valid,bound],digest)).toBe(true);
 for(const lines of [[bound],[valid],[valid,bound,bound],[valid,valid,bound],[valid,bound.replace("aaa","bbb")],[valid,bound,"result is void"]])expect(acceptedVerdict(lines,digest)).toBe(false);
});
