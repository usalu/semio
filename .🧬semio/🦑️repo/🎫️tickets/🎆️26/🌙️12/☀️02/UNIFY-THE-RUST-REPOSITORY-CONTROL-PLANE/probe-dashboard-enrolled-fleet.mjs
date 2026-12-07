import {mkdtempSync, rmSync} from "node:fs";
import {join, resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const ticket=fileURLToPath(new URL(".",import.meta.url));
const root=resolve(ticket,"../../../../../../..");
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const source=path=>pathToFileURL(join(build,path)).href;
const {loadFleetSignerV1}=await import(source("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const {resolveRemoteExecutionEndpointV1}=await import(source("🌐️remote-execution/🧭️endpoint/🟦️.ts"));
const {openOffloadSessionV1}=await import(source("🌐️remote-execution/🚀️offload/🟦️.ts"));
const {fleetCheckoutReplicaV1}=await import(source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts"));
const environment={...process.env,SEMIO_WORKSPACE_ROOT:root};
for(const name of ["SEMIO_REMOTE_EXECUTION_ENDPOINT","SEMIO_REMOTE_EXECUTION_SCHEDULER","SEMIO_REMOTE_CACHE_ENDPOINT","SEMIO_REMOTE_CACHE_TOKEN"])delete environment[name];
const scratch=mkdtempSync(join(ticket,"🗑️generated","ns-fleet-"));
try {
  const signer=!!loadFleetSignerV1(root,"submit"),start=performance.now();
  const endpoint=resolveRemoteExecutionEndpointV1({root,environment})?.endpointFrom??null;
  const replica=fleetCheckoutReplicaV1(root);
  const mac=process.argv[2]??"g1-m06",win=process.argv[3]??"g1-m05";
  const [session,macos,windows]=await Promise.all([
    openOffloadSessionV1({root:scratch,workspace:root,environment,signal:AbortSignal.timeout(15_000)}),
    replica?.peers?.("darwin-arm64",AbortSignal.timeout(15_000),mac)??[],
    replica?.peers?.("win32-x64",AbortSignal.timeout(15_000),win)??[],
  ]);
  const store="decline" in session ? {result:session.decline,health:session.health??null,full:session.storeFull??false} : {result:"admitted"};
  console.log(JSON.stringify({version:1,signer,endpoint,seconds:(performance.now()-start)/1000,
    store,named:{[mac]:macos.includes(mac),[win]:windows.includes(win)}}));
} finally {
  rmSync(scratch,{recursive:true,force:true});
}
