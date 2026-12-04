import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),source=process.env.SEMIO_PROOF_SOURCE!;
if(root!==process.env.SEMIO_PRIVATE_REPOSITORY)throw Error("Exact private repository required");
process.chdir(process.env.SEMIO_PROOF_EXECUTION_CHECKOUT??source);
const from=(path:string)=>import(pathToFileURL(join(source,path)).href);
const moduleRoot="🧰️framework/🛍️products/🦑️repo/🔨️modules",library=moduleRoot+"/📚️library";
const {profilePhaseV1}=await from(library+"/🏗️build/⏱️profile/🟨️.mjs");
if(process.env.SEMIO_PROOF_PROJECT_WORKER){
 process.env.SEMIO_TOOL_REPO=process.env.SEMIO_PROOF_PROJECT_WORKER;
 process.env.SEMIO_ADMITTED_GRAPH_WORKER="1";
 if(process.env.SEMIO_PROOF_NATIVE_PROJECT_FRESH==="1")process.env.SEMIO_ADMITTED_PROJECT_SELECTION="1";
}else if(process.env.SEMIO_PROOF_NATIVE_PROJECT_FRESH==="1"){
 delete process.env.SEMIO_ADMITTED_GRAPH_WORKER;
 delete process.env.SEMIO_ADMITTED_PROJECT_SELECTION;
}
if(process.env.SEMIO_PROOF_CURRENT_CATALOGUE==="retained")delete process.env.SEMIO_ADMITTED_CURRENT_CATALOGUE;
const expectedCurrentPolicy=process.env.SEMIO_PROOF_CURRENT_CATALOGUE==="native"?JSON.parse(await Bun.file(join(source,library,"🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json")).text()).definitions.Policy.const:undefined;
if(expectedCurrentPolicy&&process.env[expectedCurrentPolicy.environment]!==String(expectedCurrentPolicy.version))
 throw Error("The public frontend did not advertise its current-catalogue worker");
const [workspacePort,queryPort,invocationPort,controlPort,outputPort]=await profilePhaseV1("fixture.imports",async()=>[
 await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts"),
 await from(library+"/🏗️build/⌨️command/🔎️graph-query/🟦️.ts"),
 await from(library+"/🏗️build/🧭️invocation/🟦️.ts"),
 await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
 await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts"),
]);
const workspace=await profilePhaseV1("fixture.workspace",()=>workspacePort.privateRepositoryWorkspaceV1("graph")),args=process.argv.slice(3);
if(process.argv[2]!=="repo")throw Error("Exact catalogue route required");
const invocation=invocationPort.parseBuildInvocationV1(args),[verb,subject,name]=invocation.args;
if(verb!=="graph"&&(verb!=="show"||!["projects","project","targets"].includes(subject!)))throw Error("Exact graph or catalogue route required");
outputPort.installOutputContractV1(args);
await profilePhaseV1("fixture.original",()=>workspace.invoke(async original=>{
 const control=controlPort.createIssuedResourceControlV1(original,"test:read-query-generation",0);
 const read=(actual:typeof control)=>profilePhaseV1("fixture.query",()=>queryPort.runBuildGraphQueryV1(root,invocation.args,original,actual,invocation.graphPolicy,invocation.graphPolicy==="current"&&verb==="show"&&subject==="project"?name:undefined));
 if(process.env.SEMIO_PROOF_COMMAND_CUSTODY==="1"){
  const {withRepositoryCommandDiagnosticsV1}=await from(library+"/🏗️build/⌨️command/📥️context/🟦️.ts");
  await withRepositoryCommandDiagnosticsV1(root,original,control,read,{diagnostics:args.some(arg=>arg==="--file"||arg.startsWith("--file="))});
 }else await read(control);
},{owner:"catalogue-fixture-consumer",maximumElapsedMilliseconds:process.env.SEMIO_PROOF_NATIVE_PROJECT_FRESH==="1"?45000:19000,arguments:args}));
if(process.env.SEMIO_PROOF_NATIVE_PROJECT_FRESH==="1")process.exit(process.exitCode??0);
