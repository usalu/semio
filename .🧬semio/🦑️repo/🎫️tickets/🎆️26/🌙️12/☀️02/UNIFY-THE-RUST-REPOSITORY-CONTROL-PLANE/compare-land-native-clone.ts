import {mkdtemp,rm} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [owner,source,actor,scratch,oracle,python]=process.argv.slice(2);
const {landCloneTreeV1}=await import(pathToFileURL(owner!).href);
const inspect=(path:string)=>{
 const run=Bun.spawnSync([python!,oracle!,path]);if(run.exitCode!==0)throw Error(run.stderr.toString());
 return JSON.parse(run.stdout.toString());
};
const original=inspect(source!),runs=[];
for(const native of [false,true,true,false,false,true]){
 const root=await mkdtemp(join(scratch!,"lc-")),target=join(root,"tree");
 try{
  if(native)process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=actor!;else delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;
  const start=performance.now();await landCloneTreeV1(source,target);const ms=performance.now()-start;
  const observed=inspect(target);if(JSON.stringify(observed)!==JSON.stringify(original))throw Error("Material mismatch: "+JSON.stringify(observed));
  runs.push({native,ms});
 }finally{await rm(root,{recursive:true,force:true});}
}
console.log(JSON.stringify({original,runs}));
