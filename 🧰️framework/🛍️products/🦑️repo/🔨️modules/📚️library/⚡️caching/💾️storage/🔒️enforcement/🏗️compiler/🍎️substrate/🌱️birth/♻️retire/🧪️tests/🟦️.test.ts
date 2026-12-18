import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeDirectoryAnchorBytesV1,nativeDirectoryLayoutV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {selectAnchoredNativeStorageBackendV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧭️selection/🟦️.ts";
import {observeOriginalCompilerCaseV1,retireFoldSafeOriginalCompilerV1,selectOriginalCompilerRetirementV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}} as never;

test("the original compiler partition is retired exactly when it folds case and a case-sensitive lane replaces it",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.decisions){
  const oracle=db.query("select case when ?1='retiring' or ?1='fold-safe' and ?2 then 'retire' else 'keep' end as decision").get(row.original,Number(row.lane)) as {decision:string};
  expect(selectOriginalCompilerRetirementV1(row.original as never,row.lane),row.id).toBe(row.decision);expect(oracle.decision,row.id).toBe(row.decision);
 }}finally{db.close();}
});

test("the case mode of the original partition is read from its published anchor alone",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.anchors){
  const directory=mkdtempSync(join(tmpdir(),"retire-"));
  try{
   if(row.anchor)writeFileSync(nativeDirectoryLayoutV1(directory).anchor,nativeDirectoryAnchorBytesV1(row.anchor as never));
   const text=row.anchor?JSON.stringify(row.anchor):"{}",oracle=db.query("select case when json_extract(?1,'$.caseFold') is not null then 'fold-safe' when json_extract(?1,'$.kind') is not null then 'sensitive' else 'absent' end as mode").get(text) as {mode:string};
   expect(observeOriginalCompilerCaseV1(directory),row.id).toBe(row.observed);expect(oracle.mode,row.id).toBe(row.observed);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }}finally{db.close();}
});

test("an unreadable anchor is refused instead of being taken for an absent partition",()=>{
 const directory=mkdtempSync(join(tmpdir(),"retire-"));
 try{writeFileSync(nativeDirectoryLayoutV1(directory).anchor,"not an anchor");expect(()=>observeOriginalCompilerCaseV1(directory)).toThrow();}finally{rmSync(directory,{recursive:true,force:true});}
});

test("retirement runs the whole-cache reset only for a decided retirement and reports what it did",async()=>{
 for(const row of fixture.decisions){
  let resets=0;
  const retired=await retireFoldSafeOriginalCompilerV1("/workspace",{} as never,control,{observe:()=>row.original as never,lane:()=>row.lane,retire:async()=>{resets++;return true;}});
  expect(resets,row.id).toBe(row.decision==="retire"?1:0);expect(retired,row.id).toBe(row.decision==="retire");
 }
 expect(await retireFoldSafeOriginalCompilerV1("/workspace",{} as never,control,{observe:()=>"fold-safe",lane:()=>true,retire:async()=>false})).toBe(false);
});

test("a darwin host without a published partition selects the mounted image, a published one keeps its owner until it is retired",()=>{
 for(const row of fixture.selection)expect(selectAnchoredNativeStorageBackendV1({platform:"darwin"},row.observed).id,row.id).toBe(row.backend);
});

test("a failed retirement keeps the partition and does not fail the setup, a cancelled one does",async()=>{
 const failing={observe:()=>"fold-safe" as const,lane:()=>true,retire:async()=>{throw Error("Directory partition capacity exceeded");}},quiet=console.error;let said="";console.error=(text:string)=>{said=text;};
 try{expect(await retireFoldSafeOriginalCompilerV1("/workspace",{} as never,control,failing)).toBe(false);expect(said).toContain("capacity exceeded");}finally{console.error=quiet;}
 const abort=new AbortController(),cancelled={signal:abort.signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}} as never;
 await expect(retireFoldSafeOriginalCompilerV1("/workspace",{} as never,cancelled,{...failing,retire:async()=>{abort.abort(Error("cancelled"));throw Error("late");}})).rejects.toThrow();
});
