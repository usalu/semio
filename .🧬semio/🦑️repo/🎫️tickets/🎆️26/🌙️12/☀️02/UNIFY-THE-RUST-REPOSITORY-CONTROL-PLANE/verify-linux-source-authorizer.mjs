/** 🧬️ Preflight the production action's source closure against the isolated Linux source view. */
import {relative} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.env.SEMIO_SOURCE_VIEW??process.cwd();
const kernel="🧰️framework/🛍️products/🦑️repo/🔨️modules/";
const load=file=>import(pathToFileURL(root+"/"+kernel+file).href);
if(!process.argv.includes("--read-only")){
 const {prepareBootstrapWorkspaceV1}=await load("🚀️launcher/📥️install/🔗️workspace.mjs");
 prepareBootstrapWorkspaceV1(root,()=>{});
}
const {repositoryCommandKernelV1}=await load("📚️library/🏗️build/⌨️command/🧭️selection/🟦️.ts");
const {captureNxAuthorizerSourcesV1}=await load("📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts");
const entry=relative(root,repositoryCommandKernelV1(["run","repo-mcp:install","--parallel=1"],process.env).entry);
const result=await captureNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(90000),{installed:true});
console.log(JSON.stringify({entry,digest:result.digest,count:result.manifest.sources.length}));
