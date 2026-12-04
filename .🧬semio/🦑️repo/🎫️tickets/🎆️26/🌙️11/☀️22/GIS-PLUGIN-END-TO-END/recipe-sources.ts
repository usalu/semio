import {realpathSync} from "node:fs";
import {isAbsolute,join,relative,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";

const root=process.cwd();
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const native="⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation";
const fromLibrary=(path:string)=>import(pathToFileURL(join(root,library,path)).href);
const [{createNativeBuildCallerCapabilitiesV1},{nativeCallerPhaseV1},{cargoPreparationControlV1},{cargoPreparationProgramSourcesV1}]=await Promise.all([
 fromLibrary("🏗️build/📥️caller/🟦️.ts"),fromLibrary(native+"/🟦️.ts"),fromLibrary(native+"/🛠️preparation/🟦️.ts"),fromLibrary("🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts")
]);
const recipes=[
 "🧰️framework/🔨️modules/🧬️schema/📦️packages/🦀️rust/📜️script.ts",
 "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/📦️packages/🦀️rust/📜️script.ts",
 "🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust/📜️script.ts"
];
const argv=["dev","playground","s","react","prototype","--source-cut=gis"];
const capabilities=createNativeBuildCallerCapabilitiesV1(root,argv,"nx",{...process.env,SEMIO_BUILD_MODE:"prototype"});
const pathClass=(path:string)=>{const local=relative(root,path);return isAbsolute(local)||local===".."||local.startsWith(".."+sep)?"external":local.split(sep).includes("node_modules")?"modules":"workspace";};
const resolved=(path:string)=>{try{return realpathSync(path);}catch{return null;}};
await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:gis-recipe-resolution",maximumElapsedMilliseconds:300000},capabilities,Date.now()),async original=>{
 const control=cargoPreparationControlV1(nativeCallerPhaseV1(original,root,createIssuedResourceControlV1(original,"gis:recipe-resolution",0)));
 for(const recipe of process.argv.length>2?process.argv.slice(2):recipes){
  const found=await cargoPreparationProgramSourcesV1(root,join(root,recipe),control);
  const externalEdges=found.resolutions.filter(edge=>pathClass(edge.source)!=="workspace"||pathClass(edge.selected)!=="workspace");
  const dependencyKinds=Object.fromEntries(["sources","resolverInputs","inputs"].map(group=>[group,Object.fromEntries([...new Set(found[group].map(row=>row.kind))].map(kind=>[kind,found[group].filter(row=>row.kind===kind).length]))]));
  const externalInputs=Object.fromEntries(["sources","resolverInputs","inputs"].map(group=>[group,found[group].filter(row=>pathClass(row.path)!=="workspace").slice(0,8).map(row=>({path:row.path,kind:row.kind,select:resolved(row.path)}))]));
  console.log(JSON.stringify({recipe,sourceRoot:found.sourceRoot,edges:found.resolutions.length,externalEdges:externalEdges.slice(0,8).map(edge=>({...edge,select:resolved(edge.selected)})),outside:externalEdges.length,dependencyKinds,externalInputs}));
 }
});
