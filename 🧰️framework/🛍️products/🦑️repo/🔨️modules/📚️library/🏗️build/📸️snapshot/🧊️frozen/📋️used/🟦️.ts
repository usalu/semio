import {existsSync,readFileSync,statSync} from "node:fs";
import {dirname,isAbsolute,relative,resolve,sep} from "node:path";
import {resolveTypecheckPathsV1} from "../../../🔬️typecheck/🟦️.ts";
import {VERDICT_REUSE_FILE_SYSTEM_V1,VERDICT_REUSE_POLICY_V1,importClosureOfFileV1,memberDirectoryOfTestV1} from "../../../🔁️verdict-reuse/🟦️.ts";
import {landBareResolverV1} from "../../../🚉️land/🧭️resolver/🟦️.ts";
import {manifestClosureV1} from "../../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import type {EditHealthScopeV1} from "../../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts";

const slash=(path:string):string=>path.split(sep).join("/");

/** 📋️ The sources a command is known to use before it runs, from its arguments alone: for `test-file` and `test` every selected test file, its full resolved import closure (no bound: a reuse key may refuse a large closure, a snapshot must not) and its member directory, whose files include what a test reads at run time (oracles, fixtures, schemas); for `typecheck` the files it is asked to check. `files` are checkout-relative files, `directories` checkout-relative trees whose every file belongs to the scope.
 * @see ../../../🔁️verdict-reuse/🟦️.ts */
export function snapshotScopeOfOperationV1(request:Readonly<{root:string;cwd:string;operation:readonly string[];arguments:readonly string[]}>):Readonly<{files:readonly string[];directories:readonly string[]}>{
 const command=request.operation[0]??"",used=new Set<string>(),directories=new Set<string>(),files:string[]=[],named:string[]=[];
 for(const argument of request.arguments){
  if(argument.startsWith("-"))continue;
  const absolute=resolve(request.cwd,argument),inside=relative(request.root,absolute);
  if(inside===""||inside.startsWith("..")||isAbsolute(inside)||!existsSync(absolute))continue;
  named.push(absolute);
  if(statSync(absolute).isFile())files.push(absolute);
 }
 if(command==="test-file"||command==="test"){
  const ports={...VERDICT_REUSE_FILE_SYSTEM_V1,resolveBare:landBareResolverV1([request.root])},policy={...VERDICT_REUSE_POLICY_V1,maximumClosureFiles:Number.MAX_SAFE_INTEGER};
  for(const file of files){
   used.add(slash(relative(request.root,file)));
   for(const path of importClosureOfFileV1(file,request.root,ports,policy).files)used.add(slash(relative(request.root,path)));
   const member=relative(request.root,memberDirectoryOfTestV1(file,policy));
   if(member!==""&&!member.startsWith("..")&&!isAbsolute(member))directories.add(slash(member));
  }
 }
 if(command==="typecheck"&&named.length)try{for(const path of resolveTypecheckPathsV1(request.root,request.cwd,named).check)used.add(path);}catch{}
 const order=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));
 return {files:[...used].sort(order),directories:[...directories].sort(order)};
}

const treeFiles=(root:string,directory:string,found:Set<string>):void=>{
 for(const entry of VERDICT_REUSE_FILE_SYSTEM_V1.list(resolve(root,directory))??[]){
  if(entry.directory){if(!VERDICT_REUSE_POLICY_V1.skipFolders.includes(entry.name))treeFiles(root,directory+"/"+entry.name,found);}
  else found.add(directory+"/"+entry.name);
 }
};

/** 📋️ The files a command is known to use before it runs: the files and the files below the directories of its scope, sorted by bytes.
 * @see snapshotScopeOfOperationV1 */
export function snapshotUsedOfOperationV1(request:Readonly<{root:string;cwd:string;operation:readonly string[];arguments:readonly string[]}>):readonly string[]{
 const scope=snapshotScopeOfOperationV1(request),used=new Set(scope.files);
 for(const directory of scope.directories)treeFiles(request.root,directory,used);
 return [...used].sort((left,right)=>Buffer.compare(Buffer.from(left),Buffer.from(right)));
}

const harmlessTestFileFlags=new Set(["--json","--bail","--dry-run","--remote-only"]),dynamicImport=/\b(?:import|require)\s*\(\s*(?!["'`])/u,testExtensions=/\.(?:ts|tsx|mts)$/u;
const globalOptionValues=new Set(["--tool","--workers","--lang"]),cargoOuterValues=new Set(["--store","-c","--configuration","--parallelism"]),cargoOuterSwitches=new Set(["--fresh-lane"]);
const cargoCommands=new Set(["check","test","build","clippy"]),cargoSwitches=new Set(["--lib","--bins","--tests","--examples","--benches","--all-targets","--no-run","--release","--locked","--offline","--frozen","-q","--quiet","--no-default-features"]),cargoValued=new Set(["--bin","--test","--example","--bench","-F","--features","--profile","--target"]);
const inside=(root:string,absolute:string):string|undefined=>{const path=relative(root,absolute);return path===""||path.startsWith("..")||isAbsolute(path)?undefined:slash(path);};

function editHealthTestScopeV1(request:Readonly<{root:string;cwd:string;operation:readonly string[]}>):EditHealthScopeV1|undefined{
 const files:string[]=[];let rest=false;
 for(const argument of request.operation.slice(1)){
  if(!rest&&argument==="--"){rest=true;continue;}
  if(!rest&&argument.startsWith("-")){if(harmlessTestFileFlags.has(argument)||globalOptionValues.has(argument.split("=")[0]!)&&argument.includes("="))continue;return undefined;}
  const absolute=[resolve(request.cwd,argument),resolve(request.root,argument)].find(path=>existsSync(path)&&statSync(path).isFile()&&inside(request.root,path)!==undefined);
  if(absolute===undefined||!testExtensions.test(absolute))return undefined;
  files.push(absolute);
 }
 if(files.length===0)return undefined;
 const ports={...VERDICT_REUSE_FILE_SYSTEM_V1,resolveBare:landBareResolverV1([request.root])},policy={...VERDICT_REUSE_POLICY_V1,maximumClosureFiles:Number.MAX_SAFE_INTEGER};
 const used=new Set<string>(),directories=new Set<string>();
 for(const file of files){
  const closure=importClosureOfFileV1(file,request.root,ports,policy);
  if(closure.unresolved.length>0||closure.truncated)return undefined;
  for(const path of [file,...closure.files]){
   const local=inside(request.root,path);
   if(local===undefined)return undefined;
   try{if(dynamicImport.test(readFileSync(path,"utf8")))return undefined;}catch{return undefined;}
   used.add(local);
  }
  const member=inside(request.root,memberDirectoryOfTestV1(file,policy));
  if(member===undefined)return undefined;
  directories.add(member);
 }
 const order=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));
 return {version:1,proof:"named-tests",lanes:{typescript:{files:[...used].sort(order),directories:[...directories].sort(order)}}};
}

function editHealthCargoScopeV1(request:Readonly<{root:string;cwd:string;operation:readonly string[]}>):EditHealthScopeV1|undefined{
 const names=new Set<string>();let manifest="Cargo.toml",index=1;
 const args=request.operation;
 for(;index<args.length;index++){
  const argument=args[index]!;
  if(argument==="--"){index++;break;}
  if(!argument.startsWith("-"))break;
  const [flag,attached]=[argument.split("=")[0]!,argument.includes("=")];
  if(cargoOuterSwitches.has(argument))continue;
  if(cargoOuterValues.has(flag)||globalOptionValues.has(flag)){if(!attached)index++;continue;}
  return undefined;
 }
 const subcommand=args[index++];
 if(subcommand==="update"){
  const tail=args.slice(index),flags=new Set<string>();let file:string|undefined,packageName:string|undefined;
  for(let i=0;i<tail.length;i++){
   const arg=tail[i]!;
   if(arg==="--workspace"||arg==="--offline"){if(flags.has(arg))return undefined;flags.add(arg);continue;}
   if(arg==="--manifest-path"&&file===undefined){file=tail[++i];if(!file||file.startsWith("-"))return undefined;continue;}
   if((arg==="-p"||arg==="--package")&&packageName===undefined){packageName=tail[++i];if(!packageName||!/^[A-Za-z0-9][A-Za-z0-9_-]*$/u.test(packageName))return undefined;continue;}
   return undefined;
  }
  if(!flags.has("--offline")||flags.has("--workspace")===(packageName!==undefined)||file===undefined)return undefined;
  const absolute=resolve(request.cwd,file);
  if(inside(request.root,absolute)===undefined||absolute.split(sep).pop()!=="Cargo.toml"||!statSync(absolute).isFile())return undefined;
  return {version:1,proof:"cargo-workspace-lock",lanes:{typescript:{files:[],directories:[]}}};
 }
 if(subcommand===undefined||!cargoCommands.has(subcommand))return undefined;
 for(;index<args.length;index++){
  const argument=args[index]!;
  if(argument==="--")break;
  const flag=argument.split("=")[0]!,attached=argument.includes("="),value=attached?argument.slice(flag.length+1):args[index+1];
  if(cargoSwitches.has(argument))continue;
  if(flag==="-p"||flag==="--package"||flag==="--manifest-path"||cargoValued.has(flag)){
   if(value===undefined||value==="")return undefined;
   if(!attached)index++;
   if(flag==="--manifest-path")manifest=value;else if(flag==="-p"||flag==="--package")names.add(value);
   continue;
  }
  return undefined;
 }
 const file=resolve(request.cwd,manifest),local=relative(request.root,dirname(file)),directory=local.startsWith("..")||isAbsolute(local)?undefined:slash(local)||".";
 if(directory===undefined||file.split(sep).pop()!=="Cargo.toml")return undefined;
 try{
  const all=manifestClosureV1(request.root,[directory],{scope:"workspace",tests:true});
  if(all.unsupported.length>0)return undefined;
  let roots:string[];
  if(names.size===0){if(!all.crates.some(crate=>crate.directory===directory))return undefined;roots=[directory];}
  else{
   const found=all.crates.filter(crate=>names.has(crate.name));
   if(new Set(found.map(crate=>crate.name)).size!==names.size)return undefined;
   roots=found.map(crate=>crate.directory);
  }
  const closure=manifestClosureV1(request.root,roots,{scope:"package",tests:true});
  if(closure.unsupported.length>0||closure.crates.length===0)return undefined;
  if(closure.crates.some(crate=>crate.directory==="."))return undefined;
  const reach={files:[],directories:closure.crates.map(crate=>crate.directory)};
  return {version:1,proof:"cargo-packages",lanes:{typescript:reach,rust:reach}};
 }catch{return undefined;}
}

/** 🎯️ The proof an exact command gives the edit health wait: for `test-file` of existing regular test files with only inert flags, the complete import closure and member directories of the typescript lane (undefined when an import is unresolved, dynamic or truncated); for `cargo check|test|build|clippy` of named packages (`-p`, or the package of the manifest) the local crate closure of `Cargo.toml` files for both lanes (undefined for workspace wide selection, unknown flags, patched manifests or a package that is not found); for a strictly scoped offline workspace or named-package lock update, the TypeScript lane is disjoint. Everything else is `undefined`: the wait then covers every broken lane.
 * @see ../../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/🧬️schema/🔣️.json */
export function snapshotEditHealthScopeV1(request:Readonly<{root:string;cwd:string;operation:readonly string[]}>):EditHealthScopeV1|undefined{
 try{
  if(request.operation[0]==="test-file")return editHealthTestScopeV1(request);
  if(request.operation[0]==="cargo")return editHealthCargoScopeV1(request);
 }catch{}
 return undefined;
}
