import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";

const source=process.env.SEMIO_INPUTS_PROOF_SOURCE!,root=process.cwd();
if(process.env.SEMIO_PROOF_INPUTS_FORBID_DOOR==="1")throw Error("Native Inputs entered the retained script");
process.chdir(source);
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const from=(path:string)=>import(pathToFileURL(join(source,path)).href);
if(process.env.SEMIO_PRIVATE_REPOSITORY!==root)throw Error("Exact original isolated repository required");
const typed=process.argv.slice(2),request=JSON.parse(process.env.SEMIO_INPUTS_REQUEST!);
const raw=typed.filter(word=>!word.startsWith("--lang="));
if(request[0]==="dependencies"){
 if(raw[0]!=="repo"||JSON.stringify(raw.slice(1))!==JSON.stringify(request))throw Error("Dependency owner received a different request");
 const {readBuildDependencyInvocationV1}=await from(library+"/🏗️build/🧭️invocation/🟦️.ts");
 console.log(JSON.stringify(readBuildDependencyInvocationV1(raw.slice(1))));
 process.exit(0);
}
if(request[0]==="test"){
 const operation=raw.slice(1),alias=["test-file","--affected",...request.slice(1)];
 if(raw[0]!=="repo"||![request,alias].some(candidate=>JSON.stringify(candidate)===JSON.stringify(operation)))throw Error("Expected original test-file or its public alias");
 const {runBuildDoorV1}=await from(library+"/🏗️build/🚪️door/🟦️.ts");
 process.chdir(root);
 if(await runBuildDoorV1(root,typed,process.env)!=="handled")throw Error("Expected original test-file route");
 process.exit(process.exitCode??0);
}
const {privateRepositoryWorkspaceV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
const {loadBuildGraphV1}=await from(library+"/🏗️build/🕸️graph/🟦️.ts");
const {parseBuildInvocationV1,resolveBuildInvocationV1}=await from(library+"/🏗️build/🧭️invocation/🟦️.ts");
const {buildInvocationGraphSelectionV1}=await from(library+"/🏗️build/🕸️graph/🚪️admission/🟦️.ts");
const {withRepositoryCacheStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
const {loadBuildBackendV1}=await from(library+"/🏗️build/🔌️backends/🚚️loading/🟦️.ts");
const {createIssuedResourceControlV1}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const repository=await privateRepositoryWorkspaceV1("graph");
if(repository.root!==root)throw Error("Exact original graph repository required");
if(raw.shift()!=="repo"||JSON.stringify(raw)!==process.env.SEMIO_INPUTS_REQUEST)throw Error("Expected literal public fixture argv");
const parsed=parseBuildInvocationV1(raw),resolved=resolveBuildInvocationV1(root,parsed.args);
const projectQuery=resolved.args[0]==="show"&&["project","projects","targets"].includes(resolved.args[1]??"");
if(parsed.tool!=="semio"&&!projectQuery&&resolved.args[0]!=="exec")throw Error("Expected original Semio build tool");
const selection=buildInvocationGraphSelectionV1(resolved.args);
Object.assign(process.env,resolved.env);
const declared=JSON.parse(process.env.SEMIO_INPUTS_OWNER_DECLARATIONS!);
for(const [path,digest] of Object.entries(declared)){
 const actual=createHash("sha256").update(await readFile(join(root,path))).digest("hex");
 if(actual!==digest)throw Error("Fixture source owner no longer matches the original graph publication");
}
if(process.env.SEMIO_PROOF_PINNED_GRAPH_KERNEL==="1"){
 const {runBuildCliV1}=await import(pathToFileURL(join(root,library,"🏗️build/📜️script.ts")).href);
 process.chdir(root);
 process.env.SEMIO_BUILD_REUSE_GRAPH="true";
 await runBuildCliV1(root,typed,process.env);
 process.exit(process.exitCode??0);
}
if(projectQuery){
 const {runBuildGraphQueryV1}=await from(library+"/🏗️build/⌨️command/🔎️graph-query/🟦️.ts");
 const {installOutputContractV1}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts");
 const worker=process.env.SEMIO_PROOF_PROJECT_WORKER;
 if(worker){
  process.env.SEMIO_ADMITTED_GRAPH_WORKER="1";process.env.SEMIO_TOOL_REPO=worker;
  if(process.env.SEMIO_PROOF_NATIVE_PROJECT_SELECTION==="1")process.env.SEMIO_ADMITTED_PROJECT_SELECTION="1";
 }
 installOutputContractV1(raw);
 process.env.SEMIO_BUILD_REUSE_GRAPH="true";
 await repository.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"graph:public-project-fixture",0);
  const read=(control:typeof phase)=>withRepositoryCacheStoreV1(root,"graph",original,control,(_store:unknown,reader:any)=>runBuildGraphQueryV1(root,resolved.args,original,reader));
  if(raw.some(arg=>arg.startsWith("--file="))){
   const {withRepositoryCommandDiagnosticsV1}=await from(library+"/🏗️build/⌨️command/📥️context/🟦️.ts");
   await withRepositoryCommandDiagnosticsV1(root,original,phase,read,{diagnostics:true});
  }else await read(phase);
 },{owner:"public-project-consumer",maximumElapsedMilliseconds:20000,arguments:raw});
 process.exit(process.exitCode??0);
}
if(process.env.SEMIO_PROOF_INPUTS_RESIDENT==="1"){
 const {runBuildCliV1}=await from(library+"/🏗️build/📜️script.ts");
 process.chdir(root);
 await runBuildCliV1(root,typed,process.env);
 process.exit(process.exitCode??0);
}
await repository.invoke(async original=>{
 const phase=createIssuedResourceControlV1(original,"graph:public-inputs-fixture",0);
 await withRepositoryCacheStoreV1(root,"graph",original,phase,async (_store:unknown,readPhase:any)=>{
  if(resolved.args[0]==="inputs"){
   const {nativeTaskInputsEnabledV1,projectPinnedSemioTaskInputsV1}=await from(library+"/🏗️build/📥️inputs/⌨️command/🟦️.ts");
   if(nativeTaskInputsEnabledV1(process.env)){
    console.log(await projectPinnedSemioTaskInputsV1(root,resolved.args,original,readPhase));
    return;
   }
  }
  const graph=await loadBuildGraphV1(root,original,readPhase,{selection,reuse:true});
  await (await loadBuildBackendV1(parsed.tool)).execute({root,graph,phase:readPhase,invocation:original,tool:parsed.tool,args:resolved.args,release:async()=>{}});
 });
},{owner:"public-inputs-consumer",maximumElapsedMilliseconds:100000,arguments:raw,capabilities:(issued:Readonly<Record<string,unknown>>)=>({...issued,tool:parsed.tool})});
