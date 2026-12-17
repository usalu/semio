import{createHash}from"node:crypto";
import{mkdir,readFile,rename,rm,writeFile}from"node:fs/promises";
import{dirname,join}from"node:path";
import{canonicalJsonV1}from"../../🕰️generations/🧮️fact-codec/🟨️.mjs";
const digestOf=value=>createHash("sha256").update(canonicalJsonV1(value)).digest("hex");

/**
 * 🧾️ The record of the tasks a workspace ran successfully: one record per task in the host content store (`cas`, see `🗄️cas`), named by the digest of its content, and one small pointer file per task below `directory`. A task is up to date when its pointer names a record that still exists with the key the plan computes now; a record that the store collected makes the task stale again, so the state is bounded by the store's own retention.
 */
export function createTaskRecorderV1({directory,cas,now=Date.now,leased=body=>body()}){
 const pointerOf=(workspace,id)=>{const name=digestOf([workspace,id]);return join(directory,name.slice(0,2),name+".json");};
 return Object.freeze({
  record:(workspace,entries)=>leased(async()=>{
   for(const{id,key}of entries){
    if(key===null||key===undefined)continue;
    const record=await cas.put(new TextEncoder().encode(canonicalJsonV1({version:1,workspace,id,key,at:now()}))),path=pointerOf(workspace,id),temporary=path+"."+process.pid+"."+Math.random().toString(36).slice(2)+".tmp";
    await mkdir(dirname(path),{recursive:true});
    await writeFile(temporary,JSON.stringify({key,record:record.hash}));await rename(temporary,path).catch(async error=>{await rm(temporary,{force:true});throw error;});
   }
  }),
  upToDate:(workspace,keys)=>leased(async()=>{
   const fresh=new Set(),checked=[...keys].filter(([,key])=>key!==null);
   await Promise.all(checked.map(async([id,key])=>{
    let pointer;try{pointer=JSON.parse(await readFile(pointerOf(workspace,id),"utf8"));}catch{return;}
    if(pointer?.key!==key||typeof pointer.record!=="string")return;
    if((await cas.has([pointer.record]))[0]===true){await cas.touch(pointer.record);fresh.add(id);}
   }));
   return fresh;
  }),
 });
}
