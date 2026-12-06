import {chmod,readFile,mkdtemp,readdir,rm,stat,utimes,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const [owner,sealed,actor,observer,scratch,oracle,python,trace]=process.argv.slice(2);
const {landCloneTreeV1,landUpdateTreeV1}=await import(pathToFileURL(owner!).href);
const inspect=(path:string)=>{
 const run=Bun.spawnSync([python!,oracle!,path]);if(run.exitCode!==0)throw Error(run.stderr.toString());
 return JSON.parse(run.stdout.toString());
};
const prepared=await mkdtemp(join(scratch!,"src-")),source=join(prepared,"tree");
try{
process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=actor!;
await landCloneTreeV1(sealed,source);
await chmod(source,0o755);
const members=await readdir(source,{recursive:true,withFileTypes:true});
for(const entry of members)if(entry.isDirectory())await chmod(join(entry.parentPath,entry.name),0o755);
const leaf=members.find(entry=>entry.isFile()&&entry.name==="🦀️.rs")!;
if(!leaf)throw Error("Physical Rust source fixture required");
const offset=leaf.parentPath.slice(source!.length+1);
const original=inspect(source!),runs=[];
process.env.SEMIO_STAGE_BENCH_REPO=actor!;
process.env.SEMIO_STAGE_BENCH_TRACE=trace!;
await writeFile(trace!,"");
for(const native of [false,true,true,false,false,true]){
 const root=await mkdtemp(join(scratch!,"ov-")),target=join(root,"tree");
 try{
  process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=actor!;
  await landCloneTreeV1(source,target);
  const path=join(target,offset,leaf.name),prior=await stat(path),bytes=await readFile(path);
  if(!bytes.length)throw Error("Nonempty regular leaf required");
  bytes[0]^=1;await chmod(path,prior.mode|0o200);await writeFile(path,bytes);await chmod(path,prior.mode);await utimes(path,prior.atime,prior.mtime);
  if(native)process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=observer!;
  else delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;
  const start=performance.now();await landUpdateTreeV1(source,target);const ms=performance.now()-start;
  const observed=inspect(target);if(JSON.stringify(observed)!==JSON.stringify(original))throw Error("Material mismatch: "+JSON.stringify(observed));
  runs.push({native,ms});
 }finally{await rm(root,{recursive:true,force:true});}
}
const cohorts=(await readFile(trace!,"utf8")).trim().split("\n").filter(Boolean).map(line=>JSON.parse(line));
if(cohorts.length!==3||cohorts.some(row=>row.stable<=0))throw Error("Missing real native comparison: "+JSON.stringify(cohorts));
console.log(JSON.stringify({original,runs,cohorts}));
}finally{await rm(prepared,{recursive:true,force:true});}
