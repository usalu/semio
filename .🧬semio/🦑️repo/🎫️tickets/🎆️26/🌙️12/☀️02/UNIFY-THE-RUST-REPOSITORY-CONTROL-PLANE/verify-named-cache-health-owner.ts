import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd();
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {readLocalFleetCacheFactsV1,resolveRemoteCacheV1,remoteCacheFetchV1}=await import(pathToFileURL(join(build,"🌐️remote-cache/🛰️fleet/🟦️.ts")).href);
const copy=readLocalFleetCacheFactsV1(root),cache=resolveRemoteCacheV1(process.env,{root});
if(!copy||!cache?.contract.endpoint)throw Error("Configured enrolled content endpoint required");
const target=new URL("healthz",cache.contract.endpoint.replace(/\/+$/u,"")+"/");
const fetcher=remoteCacheFetchV1({...process.env,...cache.environment,SEMIO_WORKSPACE_ROOT:root},{root});
const start=performance.now();
const health=await fetcher(target,{signal:AbortSignal.timeout(3000)});
const stream=health.body?.getReader();
const first=await stream?.read();
await stream?.cancel();
const known=first?.value!==undefined&&first.value.byteLength<=80?new TextDecoder().decode(first.value):undefined;
console.log(JSON.stringify({publisher:copy.facts.publisher.origin,generation:copy.facts.generation,port:copy.facts.publisher.port,
 matchesPublishedSelection:target.origin===copy.selectedEndpoint,endpointFrom:cache.endpointFrom,transport:copy.facts.cache.transport,
 health:{status:health.status,retryAfter:health.headers.get("retry-after"),recognized:known==="Busy\n"?"request-ceiling-busy":known==='{"status":"ok"}\n'?"healthy":null,elapsedMs:Math.round(performance.now()-start)}}));
