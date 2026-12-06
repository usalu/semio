import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd();
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {readRemoteExecutionFleetLoadV1}=await import(pathToFileURL(join(build,"🌐️remote-execution/🚢️status/🟦️.ts")).href);
const loaded=await readRemoteExecutionFleetLoadV1({root,environment:process.env,timeoutMilliseconds:3000});
if(!loaded)throw Error("Enrolled scheduler is not configured");
const row=loaded.table.machines.find((item:{origin:string})=>item.origin==="g1-m02");
if(!row)throw Error("Named worker is not in the live load table");
console.log(JSON.stringify({origin:row.origin,ageSeconds:row.ageSeconds,running:row.running,queued:row.queued,headroom:row.headroom,pressure:row.pressure,freeMegabytes:row.freeMegabytes,worker:row.worker,claim:row.claim,
 cohort:loaded.table.machines.filter((entry:typeof row)=>entry.headroom).map((entry:typeof row)=>entry.origin)}));
