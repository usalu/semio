/** 💽️ Waits for the enrolled CAS to report fresh space above its write reserve. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {setTimeout as delay} from "node:timers/promises";

const root=process.cwd();
const path=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts");
const {resolveRemoteCacheV1,remoteCacheFetchV1}=await import(pathToFileURL(path).href);
const cache=resolveRemoteCacheV1(process.env,{root});
if(cache?.endpointFrom!=="fleet-facts")throw Error("Enrolled cache host required");
const fetcher=remoteCacheFetchV1({...process.env,...cache.environment,SEMIO_WORKSPACE_ROOT:root},{root});
const endpoint=new URL("status",cache.contract.endpoint.replace(/\/+$/u,"")+"/");
const until=Date.now()+180_000;
while(Date.now()<until){
 const response=await fetcher(endpoint,{signal:AbortSignal.timeout(6000)});
 if(!response.ok){await response.body?.cancel();throw Error("Cache status HTTP "+response.status);}
 const status=await response.json(),row=status.casCapacity,now=Date.now();
 if(!row||![row.sampledAtMs,row.freeBytes,row.reserveBytes].every(Number.isSafeInteger)||now-row.sampledAtMs>15_000||row.sampledAtMs>now+5_000)throw Error("Fresh capacity sample required");
 const room=row.freeBytes-row.reserveBytes;
 console.log(JSON.stringify({observedAt:now,room,readOnly:status.readOnly,casCapacity:row,bytes:status.bytes,reservedBytes:status.reservedBytes,maximumBytes:status.maximumBytes,blobs:status.blobs}));
 if(process.argv.includes("--once"))break;
 if(status.readOnly===false && room>=8*1024*1024)process.exit(0);
 await delay(15_000);
}
if(!process.argv.includes("--once"))process.exitCode=2;
