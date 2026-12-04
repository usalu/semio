import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const [workspace,id]=process.argv.slice(2);
if(!workspace||!id||!/^[a-f0-9]{12}$/.test(id))throw Error("Qualified snapshot identity required");
const origin=resolve(workspace),state=join(origin,".cache"),cut=join(state,"s",id);
const owner=await import(pathToFileURL(join(cut,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
const receipt=await owner.requireCheckoutSnapshotRootV1(cut,origin);
if(receipt.digest.slice(0,12)!==id)throw Error("Snapshot mismatch");
await owner.holdCheckoutSnapshotV1(origin,id,state);
console.log(JSON.stringify({pid:process.pid,source:receipt.digest}));
await new Promise<void>(finish=>{
 const expire=setTimeout(finish,60*60*1000);
 process.once("SIGTERM",()=>{clearTimeout(expire);finish();});
});
