import {test} from "node:test";
import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {mkdtemp, mkdir, readFile, rm, writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {withCheckoutSnapshotV1, verifyCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {composeGuardedCut} from "./guarded-cut-compose.ts";

test("composes from an actually held checkout without changing its seal",async()=>{
 const dir=await mkdtemp(join(tmpdir(),"gc-")),live=join(dir,"live"),base=join(dir,"base");
 try{
  await mkdir(live); await writeFile(join(live,"a"),"base");
  const request={workspace:live,environment:{SEMIO_LAND_CACHE:base,SEMIO_LANGUAGE:"en"},entries:["a"],settle:false as const,retention:{minimumFreeBytes:0}};
  await withCheckoutSnapshotV1(request,async snapshot=>{
   const signal=new AbortController().signal;
   const cut=await composeGuardedCut(snapshot.root,dir,[{path:"a",base:createHash("sha256").update("base").digest("hex"),after:new TextEncoder().encode("stage")}],path=>path==="a",signal);
   assert.equal(await readFile(join(cut,"a"),"utf8"),"stage");
   assert.equal(await readFile(join(snapshot.root,"a"),"utf8"),"base");
   assert.equal((await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true})).ok,true);
  });
 }finally{await rm(dir,{recursive:true,force:true});}
});
