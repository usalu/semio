import {realpath} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=await realpath(process.cwd());
const [source,output]=process.argv.slice(2);
if(!source||!output)throw Error("The generated fixture and result directory are required");
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const processRoot="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript";
const from=(path:string)=>import(pathToFileURL(join(root,path)).href);
const {createBuildBootstrapCapabilitiesV1}=await from(library+"/🏗️build/📥️caller/📤️child/🟦️.ts");
const {createScriptProcessEnvelope,withScriptProcessEnvelope}=await from(processRoot+"/🧭️routing/🟦️.ts");
const {runUnitsCliV1}=await from(library+"/🏗️build/🧩️units/⌨️command/🟦️.ts");
const args=["units","emit","bazel","--for=wit","--root",source,"--out",output,"--lang=de"];
const caller=await createBuildBootstrapCapabilitiesV1(root,args,process.env);
const envelope=createScriptProcessEnvelope({version:1,owner:"units-emission-fixture",maximumElapsedMilliseconds:45000},caller,Date.now());
const start=performance.now();
await withScriptProcessEnvelope(envelope,invocation=>runUnitsCliV1(root,args,invocation));
console.error(`Retained units handler completed in ${(performance.now()-start).toFixed(1)} ms.`);
