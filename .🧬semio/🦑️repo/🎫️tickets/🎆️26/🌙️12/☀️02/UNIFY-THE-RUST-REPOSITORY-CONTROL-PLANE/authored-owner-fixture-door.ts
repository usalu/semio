import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd(),source=process.env.SEMIO_PROOF_AUTHORED_SOURCE;
if(root!==process.env.SEMIO_PRIVATE_REPOSITORY||!source||source===root)throw Error("Exact private inference root required");
process.chdir(source);
const framework="🧰️framework/🔨️modules";
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const from=(path:string)=>import(pathToFileURL(join(root,path)).href);
const {privateRepositoryWorkspaceV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
const {createIssuedResourceControlV1}=await from(framework+"/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {parseBuildInvocationV1}=await from(library+"/🏗️build/🧭️invocation/🟦️.ts");
const {readBuildOwnerRegistryV1,buildInvocationGraphSelectionV1}=await from(library+"/🏗️build/🕸️graph/🚪️admission/🟦️.ts");
const {captureObservedSourceInputsV1}=await from(library+"/🏗️build/👁️observation/🟨️.mjs");
const {discoverBuildOwnerAdmissionFactsV1,readBuildOwnerRegistrySourceV1}=await from(library+"/🏗️build/🕸️graph/📥️inference/🟨️.mjs");
const workspace=await privateRepositoryWorkspaceV1("graph"),parsed=parseBuildInvocationV1(process.argv.slice(3).filter(argument=>!argument.startsWith("--lang=")));
if(workspace.root!==root)throw Error("Exact original Graph workspace required");
process.chdir(root);
if(process.argv[2]!=="repo"||parsed.tool!=="semio"||parsed.args[0]!=="inputs")throw Error("Exact fresh Inputs inference required");
const selection=buildInvocationGraphSelectionV1(parsed.args);
if(selection.kind!=="tasks"||selection.tasks.length!==1)throw Error("One actual selected authored task required");
const [{project,target}]=selection.tasks;
const registry=readBuildOwnerRegistryV1(JSON.parse(readBuildOwnerRegistrySourceV1(root)));
const owner=registry.owners.find((row:{name:string})=>row.name===project);
if(!owner)throw Error("Physically authored owner required");
const observed=await workspace.invoke(async original=>{
 const phaseControl=createIssuedResourceControlV1(original,"test:fresh-authored-owner",0);
 return captureObservedSourceInputsV1(()=>discoverBuildOwnerAdmissionFactsV1(owner,[target],registry,{
  workspaceRoot:root,selection,invocation:original,phaseControl,
 }));
},{owner:"fresh-authored-owner-observer",maximumElapsedMilliseconds:45000,arguments:parsed.args});
const {project:projectRecord,files,dependencies}=observed.value;
console.log(JSON.stringify({version:1,project:projectRecord.name,targets:Object.keys(projectRecord.targets),files,dependencies,
 observedScript:observed.observations.some((row:{kind:string;path:string})=>row.kind==="file"&&row.path===join(root,owner.root,"📜️script.ts"))}));
