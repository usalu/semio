import assert from "node:assert/strict";
import { createHash,randomUUID } from "node:crypto";
import { lstat,open,readFile,rename,rm } from "node:fs/promises";
import { basename,dirname,join,relative,resolve } from "node:path";

const mode=process.argv[2]??"--check";
assert(process.argv.length<=3&&(mode==="--check"||mode==="--run"));
const root=resolve(import.meta.dirname,"../../../../../../..");
assert.equal(process.cwd(),root);
const generated=join(import.meta.dirname,"🗑️generated"),stage=join(generated,"nd");
const stageFile=await readFile(join(stage,"stage.json"));
const sha=(body:Uint8Array)=>createHash("sha256").update(body).digest("hex");
assert.equal(sha(stageFile),"c112270b7cb838106b5abe82ba90a3d6b9d5a15c6cfe1c670ec7038ad73e07a9");
const meta=JSON.parse(stageFile.toString("utf8"));
assert.equal(meta.id,"nd");
assert.deepEqual(meta.deletes,[]);
const pins=[
 ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏷️claims/🟦️.ts","2a86af66d2f4e923b281e8622dd77d8a4b020462938497d94c960a2a99a395cc"],
 ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🛎️claims/🧪️tests/🔣️warning-deadline.json","eca656825968dd9985cad1f7277e60dd0d0190347391e75c37a4488985142766"],
 ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🛎️claims/🧪️tests/🟦️.ts","5029a55f387fc000bd86fd6634fe23aa4b6835420d3ab24e534d6c49e6c7349b"],
 ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🛎️claims/🟦️.ts","69f8d773ef2a45d1cc73c5193958ea879703b964a32d6eb2d8f7105cb63599c3"],
] as const;
const gate="20261229T135230382Z-24556-h0fur2",run=JSON.parse(await readFile(join(root,".cache","f","runs",gate,"run.json"),"utf8"));
const scoped=relative(root,stage),prefix="repo stage test "+scoped;
assert.equal(run.id,gate);
assert.equal(run.state,"finished");
assert.equal(run.exitCode,0);
assert(run.command.startsWith(prefix));
const live=async(path:string)=>{try{
 const status=await lstat(path);
 assert(status.isFile(),path);
 return {digest:sha(await readFile(path)),mode:status.mode&0o777};
}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}};
const rows=await Promise.all(pins.map(async ([path,digest])=>{
 const source=await readFile(join(stage,"tree",path)),target=join(root,path),before=await live(target);
 assert.equal(sha(source),digest,path);
 assert.equal(before?.digest,meta.bases[path],path);
 return {path,target,digest,source,before};
}));
const stop=new AbortController(),onInterrupt=()=>stop.abort();
const env:NodeJS.ProcessEnv={...process.env,SEMIO_AGENT_ID:"jack-release-claims"};
delete env.SEMIO_RUN_ID;
delete env.SEMIO_RUN_DIRECTORY;

async function change(verb:string,paths:string[]=[]){
 stop.signal.throwIfAborted();
 const command=Bun.spawn(["repo","land","change",verb,...paths],{cwd:root,env,stdin:"ignore",stdout:"inherit",stderr:"inherit",signal:stop.signal});
 assert.equal(await command.exited,0,"Repo change "+verb+" failed");
}

if(mode==="--check"){
 console.log(JSON.stringify({gate,stage:meta.id,files:rows.map(({path,digest})=>({path,digest}))}));
}else{
 process.once("SIGINT",onInterrupt);
 process.once("SIGTERM",onInterrupt);
 try{
  await change("begin",rows.map(({path})=>path));
  for(const row of rows)assert.deepEqual(await live(row.target),row.before,row.path);
  for(const row of rows){
   stop.signal.throwIfAborted();
   const temporary=join(dirname(row.target),"."+basename(row.target)+".jack-"+randomUUID().slice(0,8));
   try{
    const output=await open(temporary,"wx",row.before?.mode??0o644);
    try{await output.writeFile(row.source);await output.sync();}finally{await output.close();}
    assert.deepEqual(await live(row.target),row.before,row.path);
    await rename(temporary,row.target);
   }finally{await rm(temporary,{force:true});}
  }
  for(const row of rows)assert.equal((await live(row.target))?.digest,row.digest,row.path);
  await change("publish");
  for(const row of rows)assert.equal((await live(row.target))?.digest,row.digest,row.path);
  console.log(JSON.stringify({stage:meta.id,status:"published",gate,paths:rows.length}));
 }finally{
  process.removeListener("SIGINT",onInterrupt);
  process.removeListener("SIGTERM",onInterrupt);
 }
}
