import {join,resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {checkoutSnapshotBaseOfV1,withExistingCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const digest=process.argv[2]??"",workspace=resolve(process.cwd());
if(!/^[a-f0-9]{64}$/u.test(digest))throw Error("A complete retained source digest is required.");
const id=digest.slice(0,12),directory=checkoutSnapshotBaseOfV1(workspace,id),controller=new AbortController();
const stop=()=>controller.abort();
process.once("SIGINT",stop);
process.once("SIGTERM",stop);
try{
 await withExistingCheckoutSnapshotV1(workspace,join(directory,id),controller.signal,async snapshot=>{
  if(snapshot.digest!==digest)throw Error("The managed source receipt has another digest.");
  console.log(JSON.stringify({held:true,pid:process.pid,id,digest}));
  while(!controller.signal.aborted){
   await delay(30000,undefined,{signal:controller.signal}).catch(error=>{if(!controller.signal.aborted)throw error;});
  }
 });
}finally{
 process.removeListener("SIGINT",stop);
 process.removeListener("SIGTERM",stop);
}
