/** 🧹️ Contract: the files a dead holder left beside a grant (`.upgrade`, `.phases`, `.rebuild.*`, `.need`, `.wait.*`, `.preempt`) are removed once their grant row is gone and the grace passed, and nothing else is: a younger file may belong to a grant being written. The shared vector is also the vector of the Rust ledger.
 * @see ./🔣️.json
 * @see ../../🎫️gate/🟦️.ts (`strayHostGrantFilesV1`, `sweepStrayHostGrantFilesV1`) */
import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,mkdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {strayHostGrantFilesV1,sweepStrayHostGrantFilesV1} from "../../🎫️gate/🟦️.ts";
import fixture from "./🔣️.json";

test("the stray files of the shared vector are exactly the expected ones",()=>{
 const ages=fixture.files as Record<string,number>;
 expect(strayHostGrantFilesV1(Object.keys(ages),name=>ages[name],fixture.graceMilliseconds)).toEqual(fixture.expected);
});

test("the shipped grace is the grace of the vector and the sweep removes the stray files from disk only",()=>{
 expect(buildPolicy.hostCapacity.wait.strayGrantMilliseconds).toBe(fixture.graceMilliseconds);
 const directory=mkdtempSync(join(tmpdir(),"stray-")),now=Date.now();
 try{
  mkdirSync(join(directory,"grants"));
  for(const [name,age] of Object.entries(fixture.files as Record<string,number>)){
   if(name.includes("/"))continue;
   const path=join(directory,"grants",name);writeFileSync(path,"x");const at=new Date(now-Math.min(age,1e11));utimesSync(path,at,at);
  }
  const removed=sweepStrayHostGrantFilesV1(directory,fixture.graceMilliseconds,now);
  expect([...removed].sort()).toEqual([...fixture.expected].sort());
  for(const name of Object.keys(fixture.files))expect(existsSync(join(directory,"grants",name)),name).toBe(!fixture.expected.includes(name));
 }finally{rmSync(directory,{recursive:true,force:true});}
});
