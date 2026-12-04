import {readFile,readdir,realpath,writeFile} from "node:fs/promises";
import {join,relative} from "node:path";
import {pathToFileURL} from "node:url";

const source=await realpath(process.cwd()),binary=await realpath(process.argv[2]!), config=await realpath(process.argv[3]!),artifacts=process.argv[4]!;
const mode=process.argv[5]??"native";
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const processRoot="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript";
const from=(path:string)=>import(pathToFileURL(join(source,path)).href);
const {createBuildBootstrapCapabilitiesV1}=await from(library+"/🏗️build/📥️caller/📤️child/🟦️.ts");
const {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,scriptResourceProcessEnvironmentV1}=await from(processRoot+"/🧭️routing/🟦️.ts");
const {repositoryCachePartitionRootDataV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts");
const {captureOwnedCommandResultV1}=await from(processRoot+"/🎛️execution/🟦️.ts");
const script=join(source,library,"📦️packages/🟦️typescript/📜️script.ts"),project=relative(source,config);
const args=["run","@semio-tech/repo-lib:typecheck-units","--",project,"--replan"];
const base={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",SEMIO_WORKSPACE_ROOT:source};
delete base.SEMIO_TOOL_REPO;
const caller=await createBuildBootstrapCapabilitiesV1(source,args,base);
await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"typescript-units-public-script-proof",maximumElapsedMilliseconds:100000},caller,Date.now()),async original=>{
 const phase=createIssuedResourceControlV1(original,"typescript-units:script-proof",0);
 const result=await captureOwnedCommandResultV1(binary,[script,"typecheck","units",project,"--replan"],source,{control:phase,env:scriptResourceProcessEnvironmentV1(phase,base),output:{maximumBytes:262144,maximumLines:4096}});
 await writeFile(join(artifacts,`ts-unit-owned-${mode}.out`),result.stdout);
 await writeFile(join(artifacts,`ts-unit-owned-${mode}.log`),result.stderr);
 const served=result.stderr.includes("typecheck.units.native-plan.served");
 if(served!==(mode!=="retained"))throw Error(result.stderr.slice(-4000));
 if(mode==="failure"){
  if(result.status===0||!result.stderr.includes("TS2322"))throw Error(result.stderr.slice(-4000));
  console.log("The owned script propagated the compiler diagnostic from the native plan.");
 }else{
  if(result.status!==0)throw Error(result.stderr.slice(-4000));
  const plans=join(repositoryCachePartitionRootDataV1(source,"products"),"typescript","units","plans");
  let found=false;
  for(const name of await readdir(plans)){
   if(!/^[a-f0-9]{64}\.json$/.test(name))continue;
   const bytes=await readFile(join(plans,name)),plan=JSON.parse(bytes.toString());
   if(plan.family!==project)continue;
   if(found||name!==plan.digest+".json")throw Error("Expected one exact published plan for this proof configuration");
   found=true;
   await writeFile(join(artifacts,`ts-unit-owned-${mode}-plan.json`),bytes);
   console.log(mode,plan.digest,`${plan.units.length} checked units`);
  }
  if(!found)throw Error("Published TypeScript unit plan absent");
 }
});
