import {mkdir,mkdtemp,realpath,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const repo=resolve(process.argv[2]??process.cwd());
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const at=(path:string)=>import(pathToFileURL(join(repo,owner,path)).href);
const fixtureURL="🕸️graph/📥️inference/🔎️owner-discovery/🧪️tests/🧩️command-halves/🔣️.json";
const {default:fixture}=await at(fixtureURL);
const [producer,observations,inputs,admission]=await Promise.all([
 at("🕸️graph/📥️inference/🟨️.mjs"),at("👁️observation/🟨️.mjs"),at("🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs"),at("🕸️graph/🚪️admission/🟦️.ts"),
]);
const {isMachineLocalPathV1}=await at("👁️observation/📂️source-names/🟨️.mjs");
const workspace=fixture.workspaces.find((row:{name:string})=>row.name==="script reads a resource and imports a module");
const root=await mkdtemp(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"watch-closure-"));
try {
 for(const [path,bytes] of Object.entries(workspace.files)){await mkdir(dirname(join(root,path)),{recursive:true});await writeFile(join(root,path),bytes as string);}
 const registry=admission.readBuildOwnerRegistryV1(fixture.registry);
 const owner=registry.owners.find((row:{name:string})=>row.name==="app");
 const context=()=>({workspaceRoot:root,selection:{kind:"all"},nativeCache:new Map(),nativeClosures:new Map()});
 const capture=()=>observations.captureObservedSourceInputsV1(()=>producer.discoverBuildOwnerAdmissionFactsV1(owner,["test"],registry,context(),[],"commands"),undefined,false);
 const bind=()=>{const cache=inputs.closureScriptsOfV1(root);return cache===undefined?"none":{provider:cache.providerDesignation,hasPass:!!cache.pass};};
 const facts=(set)=>set.observations.filter(row=>row.kind==="global"&&row.path.startsWith('["closure-graph"')).map(row=>({path:JSON.parse(row.path),fact:JSON.parse(row.fact)}));
 const check=async(capture)=>{await producer.prepareOwnerRowsV1(root,capture.observations);return {holds:await observations.observationsHold(capture.observations,undefined,undefined,undefined,undefined,undefined,undefined,true),binding:bind()};};
 const before=await capture();
 console.log(JSON.stringify({before:before.value.files,facts:facts(before),root,real:await realpath(root),fixtureSourceIsMachineLocal:isMachineLocalPathV1(join(root,"library/api.ts")),held:await check(before)}));
 await writeFile(join(root,"library/api.ts"),"export const thing = {value:2};\n");
 console.log(JSON.stringify({body:await check(before)}));
 await writeFile(join(root,"library/api.ts"),"import {x} from \"./x.ts\";export const thing = {value:x};\n");
 await writeFile(join(root,"library/x.ts"),"export const x = 1;\n");
 console.log(JSON.stringify({after:await check(before)}));
 await new Promise(setImmediate);
 console.log(JSON.stringify({afterTurn:await check(before)}));
 const rebuilt=await capture();
 console.log(JSON.stringify({rebuilt:rebuilt.value.files,facts:facts(rebuilt),oldAfterRebuild:await check(before)}));
}finally{try{await producer.flushClosureGraphsV1();}finally{await rm(root,{recursive:true,force:true});}}
