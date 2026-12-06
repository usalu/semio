import {pathToFileURL} from "node:url";
import {join} from "node:path";

const root=process.cwd();
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {resolveRemoteCacheV1,remoteCacheFetchV1}=await import(pathToFileURL(join(build,"🌐️remote-cache/🛰️fleet/🟦️.ts")).href);
const cache=resolveRemoteCacheV1(process.env,{root});
if(!cache?.contract.endpoint)throw Error("Configured content endpoint required");
const url=new URL("healthz",cache.contract.endpoint.replace(/\/+$/u,"")+"/");
const probe=async(fn:typeof fetch)=>{
 const start=performance.now();
 try {
  const response=await fn(url,{signal:AbortSignal.timeout(2500)});
  await response.body?.cancel();
  return {status:response.status,elapsedMs:Math.round(performance.now()-start)};
 } catch(error) {
  return {error:(error as Error).name,elapsedMs:Math.round(performance.now()-start)};
 }
};
console.log(JSON.stringify({plain:await probe(fetch),owned:await probe(remoteCacheFetchV1({...process.env,...cache.environment,SEMIO_WORKSPACE_ROOT:root},{root}))}));
