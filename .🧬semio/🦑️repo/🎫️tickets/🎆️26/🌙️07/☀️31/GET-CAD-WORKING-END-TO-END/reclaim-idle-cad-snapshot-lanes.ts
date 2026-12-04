import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";

const root=process.cwd();
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const moduleAt=(name:string)=>import(pathToFileURL(resolve(root,name)).href);
const {snapshotBaseV1,snapshotPruneV1}=await moduleAt(library+"/🏗️build/📸️snapshot/🟦️.ts");
const {nativeFreeSpaceSyncV1}=await moduleAt("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts");
const policy=JSON.parse(readFileSync(resolve(root,library,"⚡️caching/💾️storage/🧾️ledger/🔣️policy.json"),"utf8"));
const quietMs=policy.areas.find((area:{id:string})=>area.id==="source-snapshots")?.collect?.quietMs;
const targetAvailableBytes=Number(process.argv[2]);
if(!Number.isSafeInteger(quietMs)||quietMs<0||!Number.isSafeInteger(targetAvailableBytes)||targetAvailableBytes<=0)throw Error("Finite snapshot recovery target required");
const base=await snapshotBaseV1(root);
const availableBytes=()=>nativeFreeSpaceSyncV1(base)?.availableBytes??null;
const before=availableBytes();
if(before===null)throw Error("Snapshot volume free space is unavailable");
const controller=new AbortController();
const abort=()=>controller.abort();
process.once("SIGINT",abort);
process.once("SIGTERM",abort);
try{
 const retired=before>=targetAvailableBytes?[]:await snapshotPruneV1(base,Date.now(),undefined,{
  signal:controller.signal,pressure:{targetAvailableBytes,quietMs,availableBytes},
  progress:lane=>console.error(JSON.stringify({version:1,lane,availableBytes:availableBytes()})),
 });
 console.log(JSON.stringify({version:1,base,before,after:availableBytes(),targetAvailableBytes,retired}));
}finally{
 process.off("SIGINT",abort);
 process.off("SIGTERM",abort);
}
