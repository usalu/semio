import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const workspace=resolve(process.argv[2]??process.cwd());
const fromWorkspace=path=>pathToFileURL(resolve(workspace,path)).href;
const [{withCheckoutSnapshotV1},{requireNativeBuildSchedulerCompatibilityV1}]=await Promise.all([
 import(fromWorkspace("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")),
 import(fromWorkspace("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts")),
]);
const control=new AbortController(),cancel=()=>control.abort(new Error("Signed Hub snapshot capture cancelled"));
process.once("SIGTERM",cancel);process.once("SIGINT",cancel);
await withCheckoutSnapshotV1({workspace,omitGeneratedOutputLinks:true,signal:control.signal,onEvent:text=>console.log(text)},async snapshot=>{
 control.signal.throwIfAborted();
 requireNativeBuildSchedulerCompatibilityV1({cwd:snapshot.root,originCwd:workspace,schedulerFromPreparedCut:true,environment:{...process.env,SEMIO_BUILD_MODE:"release"}});
 console.log(JSON.stringify({kind:"hub-signed-cut-held",pid:process.pid,id:snapshot.id,digest:snapshot.digest,root:snapshot.root}));
 await new Promise(resolve=>{const timeout=setTimeout(resolve,20*60*1000);const stop=()=>{clearTimeout(timeout);resolve();};if(control.signal.aborted)stop();else control.signal.addEventListener("abort",stop,{once:true});});
});
