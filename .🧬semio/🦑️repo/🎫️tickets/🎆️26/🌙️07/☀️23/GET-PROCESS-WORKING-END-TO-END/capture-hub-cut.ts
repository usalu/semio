import {resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {withCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

if(process.argv.slice(2).length!==0)throw Error("Run from the original workspace without arguments.");
const workspace=resolve(process.cwd()),controller=new AbortController();
const stop=()=>controller.abort();
process.once("SIGINT",stop);
process.once("SIGTERM",stop);
try{
 await withCheckoutSnapshotV1({workspace,signal:controller.signal,omitGeneratedOutputLinks:true},async snapshot=>{
  console.log(JSON.stringify({held:true,pid:process.pid,id:snapshot.id,digest:snapshot.digest,root:snapshot.root}));
  while(!controller.signal.aborted){
   await delay(30000,undefined,{signal:controller.signal}).catch(error=>{if(!controller.signal.aborted)throw error;});
  }
 });
}finally{
 process.removeListener("SIGINT",stop);
 process.removeListener("SIGTERM",stop);
}
