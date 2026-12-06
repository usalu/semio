import assert from "node:assert/strict";
import {mkdtemp,mkdir,readFile,rm,stat,utimes,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const [owner,actor,observer,scratch,trace]=process.argv.slice(2);
const {landUpdateTreeV1}=await import(pathToFileURL(owner!).href);
const root=await mkdtemp(join(scratch!,"overlay-race-"));
try{
 const source=join(root,"source"),overlay=join(root,"overlay");
 const time=1730000000;
 for(const directory of [source,overlay]){
  await mkdir(directory);
  await writeFile(join(directory,"sample"),"first");
  await utimes(join(directory,"sample"),time,time);
 }
 const path=join(overlay,"sample"),identity=await stat(path,{bigint:true});
 process.env.SEMIO_STAGE_BENCH_TRACE=trace!;
 process.env.SEMIO_STAGE_BENCH_REPO=actor!;
 process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=observer!;
 process.env.SEMIO_STAGE_PROOF_MUTATE=join(source,"sample");
 await writeFile(trace!,"");
 await assert.rejects(landUpdateTreeV1(source,overlay),/Overlay file changed during refresh/u);
 assert.equal(await readFile(path,"utf8"),"first");
 assert.equal((await stat(path,{bigint:true})).ino,identity.ino);
 assert.equal(JSON.parse((await readFile(trace!,"utf8")).trim()).stable,1);
 delete process.env.SEMIO_STAGE_PROOF_MUTATE;
 await landUpdateTreeV1(source,overlay);
 assert.equal(await readFile(path,"utf8"),await readFile(join(source,"sample"),"utf8"));
 console.log(JSON.stringify({sourceStampDrift:true,priorOverlayPreserved:true,ordinaryRetry:true}));
}finally{await rm(root,{recursive:true,force:true});}
