import {remoteCacheFetchV1,resolveAuthorisedRemoteCacheV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
const root="/Users/ueli/Documents/semio",signal=AbortSignal.timeout(60000),found=await resolveAuthorisedRemoteCacheV1({...process.env,SEMIO_WORKSPACE_ROOT:root},{root,maximumResponseBytes:8388608,signal}),r=found.resolution!;
const call=remoteCacheFetchV1(r.environment,{root,maximumResponseBytes:8388608});
const response=await call(r.contract.endpoint+"/status",{signal});console.log(response.status,r.contract.endpoint);console.log(await response.text());
