import {readFile,realpath} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=await realpath(process.cwd());
const [unitGraph,metadata,compilerCfg,generated]=process.argv.slice(2);
if(!unitGraph||!metadata||!compilerCfg||!generated)throw Error("Prepared Cargo graph, metadata, compiler cfg and build output are required.");
const framework="🧰️framework/🔨️modules/🏃️process";
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const native=framework+"/📦️artifacts/🏗️native-build";
const from=(path:string)=>import(pathToFileURL(join(root,path)).href);
const {createBuildBootstrapCapabilitiesV1}=await from(library+"/🏗️build/📥️caller/📤️child/🟦️.ts");
const {createScriptProcessEnvelope,createIssuedResourceControlV1,withScriptProcessEnvelope}=await from(framework+"/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {readCargoCompilationGraphV1}=await from(native+"/🕸️units/🟦️.ts");
const {admitCargoSourceBoundariesV1,cargoSourceBoundaryExcessV1,mergeCargoCfgFeaturesV1}=await from(native+"/📥️source/🎟️admission/🟦️.ts");
const {createPhysicalCargoSourceReaderV1}=await from(native+"/📥️source/🎟️admission/📖️read/🟦️.ts");
const {selectRustSourceV1}=await from(native+"/📥️source/🟦️.ts");
const policy=JSON.parse(await readFile(join(root,library,"⚡️caching/🔣️policy.json"),"utf8")).storage.sourceBoundary;
const cargo=JSON.parse(await readFile(unitGraph,"utf8")) as {roots:number[];units:{pkg_id:string;dependencies:{index:number}[]}[]};
const owners=JSON.parse(await readFile(metadata,"utf8")) as {packages:{id:string;name:string}[]};
const names=new Set(["semio-framework-repo-cli","semio-framework-repo-library-build-unit-planner"]);
for (const name of (process.env.SEMIO_NATIVE_EXTRA_UNITS??"").split(",").filter(Boolean)) names.add(name);
const packages=owners.packages.filter(row=>names.has(row.name)),packageIds=new Set(packages.map(row=>row.id));
const indices=cargo.units.flatMap((unit,index)=>packageIds.has(unit.pkg_id)?[index]:[]);
const relocated=new Map(indices.map((index,next)=>[index,next]));
const selectedCargo={...cargo,roots:cargo.roots.filter(index=>relocated.has(index)).map(index=>relocated.get(index)!),
 units:indices.map(index=>{const unit=cargo.units[index]!;return {...unit,dependencies:unit.dependencies.filter(edge=>relocated.has(edge.index))
  .map(edge=>({...edge,index:relocated.get(edge.index)!}))};})};
const graph=readCargoCompilationGraphV1(selectedCargo,{...owners,packages},root);
const selected=graph.units;
if(!selected.some((unit:{name:string})=>unit.name==="semio_framework_repo_cli")||
   !selected.some((unit:{name:string})=>unit.name==="semio_framework_repo_library_build_unit_planner"))
 throw Error("Both real compiler targets must be present.");
const args=["cargo","--","build","--locked","-p","semio-framework-repo-cli","--bin","repo"];
const cap=await createBuildBootstrapCapabilitiesV1(root,args,process.env);
const original=createScriptProcessEnvelope({version:1,owner:"units-source-extraction-check",maximumElapsedMilliseconds:45000},cap,Date.now());
const cfg=(await readFile(compilerCfg,"utf8")).trim().split(/\r?\n/);
const reader=createPhysicalCargoSourceReaderV1();
await withScriptProcessEnvelope(original,async invocation=>{
 const control=createIssuedResourceControlV1(invocation,"units:source-admission-proof",45000);
 const deferred=new Map();
 await admitCargoSourceBoundariesV1({...graph,units:selected},root,policy,control,{
  cfg:async (unit:{features:readonly string[]})=>mergeCargoCfgFeaturesV1(cfg,unit.features),
  read:(path:string,control:unknown,request:unknown)=>reader.read(path,request,control),
  recheck:(control:unknown)=>reader.sweep(control),
 },undefined,deferred);
 const cli=selected.find((unit:{name:string})=>unit.name==="semio_framework_repo_cli")!;
 const debt=deferred.get(cli.id);
 if(!debt||debt.files.size!==9)throw Error("Expected the nine existing CLI compiler-generated mounts.");
 const observed={...debt.authored};
 for(const [name,rust] of debt.files){
  const bytes=await reader.read(join(generated,name),{version:1,root,expectedBytes:null,
   maximumBytes:debt.limits.maxSourceBytes-observed.bytes,remainingFiles:debt.limits.maxSourceFiles-observed.files},control);
  if(!bytes)throw Error("Cargo did not publish "+name);
  observed.files++;
  observed.bytes+=bytes.byteLength;
  if(rust)observed.lines+=selectRustSourceV1(new TextDecoder("utf-8",{fatal:true}).decode(bytes),cli.compilerCfg??[],name).split("\n").length;
 }
 await reader.sweep(control);
 if(cargoSourceBoundaryExcessV1(debt.limits,observed).length)throw Error("Cargo outputs exceeded the existing CLI source boundary");
 console.log(JSON.stringify({cli:observed,generated:debt.files.size,admittedUnits:selected.length}));
});
