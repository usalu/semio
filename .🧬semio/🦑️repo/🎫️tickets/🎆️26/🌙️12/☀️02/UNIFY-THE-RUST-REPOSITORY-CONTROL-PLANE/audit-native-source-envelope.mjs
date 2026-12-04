/** 📏️ Attribute authored input envelopes from the pinned Cargo unit graph without compiling. */
import {constants} from "node:fs";
import {lstat,open,readFile,realpath} from "node:fs/promises";
import {dirname,relative,resolve,sep} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const [file,workspace,platform="macos",arch="aarch64",prepare,compilerCfg,generatedRecord]=process.argv.slice(2),root=resolve(workspace);
if(file==="--cargo-profile"){
 const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";
 const {renderCargoProfileConfigurationV1}=await import(pathToFileURL(resolve(root,owner)).href);
 console.log(JSON.stringify(renderCargoProfileConfigurationV1({version:1,mode:"prototype",producer:"artifact",operation:"build",target:platform},"Cargo.toml","repository")));
 process.exit(0);
}
if(!["macos","linux","windows"].includes(platform)||!["aarch64","x86_64"].includes(arch))throw Error("Supported compiler cfg required");
const source="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const {readRustSourceClosureV1,createRustSourceAnalysisV1,selectRustSourceV1}=await import(pathToFileURL(resolve(root,source)).href);
const nativeBuild=dirname(dirname(source));
const {effectiveCargoSourceBoundaryV1,cargoSourceBoundaryExcessV1,mergeCargoCfgFeaturesV1}=await import(pathToFileURL(resolve(root,dirname(source),"🎟️admission/🟦️.ts")).href);
const {cargoCompilationUnitKindV1}=await import(pathToFileURL(resolve(root,nativeBuild,"🕸️units/🟦️.ts")).href);
const policy=JSON.parse(await readFile(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"),"utf8")).storage.sourceBoundary;
const output=generatedRecord?JSON.parse(await readFile(generatedRecord,"utf8")):{};
const rendered=new Map();
if(prepare==="--project-ui"){
 const producer="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🎚️ui-inputs/🟦️.ts";
 const {projectRepoUiRustInputsV1}=await import(pathToFileURL(resolve(root,producer)).href);
 for(const row of projectRepoUiRustInputsV1(root))rendered.set(resolve(root,row.path),Buffer.from(row.content));
}else if(prepare!==undefined)throw Error("Unknown source audit option");
const wire=JSON.parse(await readFile(file,"utf8")),memo=createRustSourceAnalysisV1(),results=[];
const family=platform==="windows"?"windows":"unix";
const cfg=compilerCfg?JSON.parse(await readFile(compilerCfg,"utf8")):null;
const inferredCfg=[family,"target_os="+platform,"target_family="+family,"target_arch="+arch,"target_pointer_width=64","target_endian=little"];
const readPhysical=async path=>{
 const before=await lstat(path,{bigint:true});
 if(!before.isFile()||before.nlink!==1n)throw Error("One regular compiler Source file required: "+path);
 if(await realpath(path)!==path)throw Error("No-follow compiler Source file required: "+path);
 const file=await open(path,constants.O_RDONLY|constants.O_NOFOLLOW|(constants.O_NONBLOCK??0));
 try{
  const identity=actual=>["dev","ino","mode","nlink","size","mtimeNs","ctimeNs"].every(key=>before[key]===actual[key]);
  if(!identity(await file.stat({bigint:true})))throw Error("Compiler Source changed before preflight read: "+path);
  const bytes=await file.readFile(),after=await file.stat({bigint:true});
  if(BigInt(bytes.length)!==before.size||!identity(after)||!identity(await lstat(path,{bigint:true})))throw Error("Compiler Source changed during preflight: "+path);
  return bytes;
 }finally{await file.close();}
};
const selectedPackages=new Set((process.env.SEMIO_NATIVE_SOURCE_AUDIT_PACKAGES??"").split(",").filter(Boolean));
const strict=process.env.SEMIO_NATIVE_SOURCE_AUDIT_STRICT==="1";
if(strict&&(!cfg||!generatedRecord||prepare!=="--project-ui"||selectedPackages.size))throw Error("Complete compiler configuration and generated source inventory required for admission");
for(const [index,unit] of wire.units.entries()){
 if(!unit.pkg_id.startsWith("path+file:"))continue;
 const entry=resolve(unit.target.src_path),distance=relative(root,entry);
 if(distance.startsWith(".."+sep))continue;
 const kind=cargoCompilationUnitKindV1(unit);
 const manifestDirectory=fileURLToPath(unit.pkg_id.slice(5).split("#",1)[0]),generated=new Map();
 const hasGenerator=unit.dependencies.some(edge=>wire.units[edge.index].mode==="run-custom-build"&&wire.units[edge.index].pkg_id===unit.pkg_id);
 try{
  if(cfg&&!Array.isArray(cfg[index]))throw Error("Missing compiler cfg for selected unit "+index);
  const unitCfg=mergeCargoCfgFeaturesV1(cfg?cfg[index]:[...inferredCfg,...(unit.profile.debug_assertions?["debug_assertions"]:[]),...(unit.mode==="test"?["test"]:[])],unit.features);
  const manifest=resolve(manifestDirectory,"Cargo.toml"),packageFacts=Bun.TOML.parse(await readFile(manifest,"utf8")).package;
  const packageName=packageFacts.name;
  if(selectedPackages.size&&!selectedPackages.has(packageName))continue;
  const limits=effectiveCargoSourceBoundaryV1(policy,packageFacts.metadata?.semio?.["rust-source-boundary"]??null,{manifest:relative(root,manifest),packageName,target:unit.target.name,kind});
  const rows=await readRustSourceClosureV1([entry],root,unitCfg,
   path=>Promise.resolve(rendered.get(path)??readPhysical(path)).catch(error=>{if(error.code==="ENOENT"||error.code==="ENOTDIR")return null;throw error;}),
   {manifestDirectory,generated:()=>{},...(hasGenerator?{compilerGenerated:(path,rust)=>generated.set(path,rust||generated.get(path)===true)}:{})},memo,false);
  const authored={files:rows.length,bytes:rows.reduce((sum,row)=>sum+row.bytes,0),lines:rows.reduce((sum,row)=>sum+row.activeLines,0)};
  const observed={...authored,files:authored.files+generated.size},missingGenerated=[];
  for(const [name,rust] of generated){
   const directory=output[packageName];
   if(!directory){missingGenerated.push(name);continue;}
   const physical=resolve(directory,name),bytes=await readPhysical(physical);
   const selected=rust?selectRustSourceV1(new TextDecoder("utf-8",{fatal:true}).decode(bytes),unitCfg,physical):"";
   observed.bytes+=bytes.length;
   observed.lines+=selected.trim()?selected.split("\n").length:0;
  }
  const excess=cargoSourceBoundaryExcessV1(limits,observed);
  const selectedInventory=packageName===process.env.SEMIO_NATIVE_SOURCE_AUDIT_INVENTORY;
  const inventory=compilerCfg&&(excess.length||unit.target.name==="semio_framework_repo_cli"||selectedInventory);
  results.push({index,name:unit.target.name,packageName,kind,entry:distance,...authored,generated:[...generated.keys()],limits,observed,excess,missingGenerated,...inventory?{inventory:rows.map(row=>({path:relative(root,resolve(root,row.path)),bytes:row.bytes,lines:row.activeLines,...selectedInventory?{digest:row.digest}:{}}))}:{}});

 }catch(error){results.push({index,name:unit.target.name,entry:distance,error:error.message});}
}
console.log(JSON.stringify(results));
if(strict){
 const failures=results.filter(row=>row.error||row.excess.length||row.missingGenerated.length);
 for(const row of failures)console.error(row.packageName??row.name,row.kind??"",row.error??JSON.stringify({excess:row.excess,missingGenerated:row.missingGenerated}));
 if(!results.length||failures.length)process.exitCode=1;
}
