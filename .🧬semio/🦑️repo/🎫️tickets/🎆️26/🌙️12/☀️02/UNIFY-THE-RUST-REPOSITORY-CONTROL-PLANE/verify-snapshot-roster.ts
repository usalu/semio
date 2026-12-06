import {mkdirSync,mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
const ticket=resolve(fileURLToPath(new URL(".",import.meta.url))),repo=process.cwd(),parent=mkdtempSync(join(ticket,"🗑️generated","q"));
const {captureCheckoutSnapshotV1}=await import(pathToFileURL(join(repo,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
const quiet={settleMilliseconds:0,concurrency:1,sleep:async()=>{},sleepSync:()=>{},onRetry:()=>{},onSettle:()=>{}};
const results=[];
for(const name of ["appeared","removed-directory","file-to-directory"]){
 const here=join(parent,name[0]),workspace=join(here,"w"),state=join(here,"s");mkdirSync(workspace,{recursive:true});let changed=false;
 if(name==="appeared")writeFileSync(join(workspace,"anchor"),"anchor");
 else {mkdirSync(join(workspace,"tree","old"),{recursive:true});writeFileSync(join(workspace,"tree","old","swap"),"old");}
 const trigger=name==="appeared"?join(workspace,"anchor"):join(workspace,"tree","old","swap");
 try{
  const snapshot=await captureCheckoutSnapshotV1({workspace,state,entries:name==="appeared"?["anchor","new"]:["tree"],fresh:true,readOnly:false,retention:{minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:"en"},observation:quiet,afterCopy:async path=>{
   if(changed||path!==trigger)return;changed=true;
   if(name==="appeared")writeFileSync(join(workspace,"new"),"new");
   else if(name==="removed-directory")rmSync(join(workspace,"tree","old"),{recursive:true,force:true});
   else {rmSync(trigger);mkdirSync(trigger);writeFileSync(join(trigger,"child"),"new");}
  }});
  results.push({name,workspace,snapshot:snapshot.root,attempts:snapshot.attempts,rows:snapshot.rows.map(row=>row.path),changed});
 }catch(error){results.push({name,workspace,error:String(error),code:error?.code,changed});}
}
writeFileSync(join(parent,"result.json"),JSON.stringify(results,null,2));console.log(JSON.stringify({parent,results}));
