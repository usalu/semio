import {hostEndpointsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {liveServicesV1, requestHostStatusV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs";
const root=process.cwd();
const runtime=hostEndpointsV1("0".repeat(64),process.env,process.platform,undefined,root);
for(const row of liveServicesV1({runtime})){
 const status=await requestHostStatusV1({implementation:row.implementation,root,timeoutMilliseconds:1000}).catch(()=>undefined);
 console.log(JSON.stringify({implementation:row.implementation,pid:row.pid,exact:status?.pid===row.pid&&status?.identity?.root===root,state:status?.identity?.state,clients:status?.clients,queued:status?.queue,active:status?.inFlight,workers:status?.sliceWorkers?.map((worker:Record<string,unknown>)=>Object.fromEntries(Object.entries(worker).filter(([key,value])=>["pid","phase","elapsedMilliseconds","treeMegabytes","peakMegabytes","running","lastProgress"].includes(key)&&typeof value!=="object"))),reload:status?.reload}));
}
