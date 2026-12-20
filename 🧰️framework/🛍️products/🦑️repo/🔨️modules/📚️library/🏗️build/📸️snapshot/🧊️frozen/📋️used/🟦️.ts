import {existsSync,readFileSync,statSync} from "node:fs";
import {dirname,isAbsolute,relative,resolve,sep} from "node:path";
import {resolveTypecheckPathsV1} from "../../../🔬️typecheck/🟦️.ts";
import {VERDICT_REUSE_FILE_SYSTEM_V1,VERDICT_REUSE_POLICY_V1,importClosureOfFileV1,memberDirectoryOfTestV1} from "../../../🔁️verdict-reuse/🟦️.ts";
import testFileRules from "../../../🔬️test-file/🔣️.json" with {type:"json"};
import {testFileVitestDeclarationsV1} from "../../../🔬️test-file/🧪️vitest/📍️declarations/🟦️.ts";
import {landBareResolverV1} from "../../../🚉️land/🧭️resolver/🟦️.ts";
import {manifestClosureV1} from "../../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import type {EditHealthScopeV1} from "../../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts";

/** 🧪️ The Vitest project file and declared configs of the projects that may own a test file, relative to the root: the shape the test-file path hands the snapshot (`testFileVitestSourcesV1`). */
export type SnapshotVitestSourcesV1=(root:string,file:string)=>readonly Readonly<{projectFile:string;configs:readonly string[]}>[];
const slash=(path:string):string=>path.split(sep).join("/");
const posixDirectory=(path:string):string=>{const at=path.lastIndexOf("/");return at<0?".":path.slice(0,at);};
/** 🦀️ What a command that runs TypeScript only reads of the Rust lane: nothing, so a broken Cargo manifest or Rust file of a peer never makes it wait. */
const noCargoReachV1={files:[],directories:[],above:false} as const;
const cargoRootInputsV1=[".cargo/config",".cargo/config.toml","rust-toolchain","rust-toolchain.toml"] as const;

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
   try{for(const declaration of testFileVitestDeclarationsV1(request.root,slash(relative(request.root,file)),testFileRules as never,new Map(),true)){
    used.add(slash(declaration.project+"/"+testFileRules.vitest.projectFile));
    for(const config of declaration.configs){
     const path=resolve(request.root,declaration.project,config);
     if(!existsSync(path))continue;
     used.add(slash(relative(request.root,path)));
     for(const imported of importClosureOfFileV1(path,request.root,ports,policy).files)used.add(slash(relative(request.root,imported)));
    }
   }}catch{}
  }
 }
 if(command==="cargo"){
  const selection=snapshotCargoSelectionV1({root:request.root,cwd:request.cwd,operation:request.operation});
  if(selection!==undefined){
   for(const directory of selection.directories)directories.add(directory);
   const places=new Set<string>(selection.directories);
   for(const manifest of selection.manifests){used.add(manifest);places.add(posixDirectory(manifest));}
   for(const place of places)for(let at=place;;at=posixDirectory(at)){if(existsSync(resolve(request.root,at,"Cargo.lock")))used.add(at==="."?"Cargo.lock":at+"/Cargo.lock");if(at===".")break;}
   for(const input of cargoRootInputsV1)if(existsSync(resolve(request.root,input)))used.add(input);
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
const globalOptionValues=new Set(["--tool","--workers","--language"]),cargoOuterValues=new Set(["--store","-c","--configuration","--parallelism"]),cargoOuterSwitches=new Set(["--fresh-lane"]);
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
 const ports={...VERDICT_REUSE_FILE_SYSTEM_V1,resolveBare:landBareResolverV1([request.root])},policy=VERDICT_REUSE_POLICY_V1;
 const widened:EditHealthScopeV1={version:1,proof:"named-tests-widened",lanes:{rust:noCargoReachV1}};
 const used=new Set<string>(),directories=new Set<string>();let exact=true,remaining=policy.maximumClosureFiles;
 for(const file of files){
  if(remaining===0)return widened;
  const closure=importClosureOfFileV1(file,request.root,ports,{...policy,maximumClosureFiles:remaining});
  if(closure.truncated)return widened;
  remaining-=closure.files.length+1;
  if(closure.unresolved.length>0)exact=false;
  for(const path of [file,...closure.files]){
   const local=inside(request.root,path);
   if(local===undefined)return undefined;
   try{if(dynamicImport.test(readFileSync(path,"utf8")))exact=false;}catch{return undefined;}
   used.add(local);
  }
  const member=inside(request.root,memberDirectoryOfTestV1(file,policy));
  if(member===undefined)return undefined;
  directories.add(member);
 }
 if(!exact)for(const local of used){const member=inside(request.root,memberDirectoryOfTestV1(resolve(request.root,local),policy));if(member!==undefined)directories.add(member);}
 const order=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));
 return {version:1,proof:exact?"named-tests":"named-tests-widened",lanes:{typescript:{files:[...used].sort(order),directories:[...directories].sort(order)},rust:noCargoReachV1}};
}

/** 🦀️ Skips the outer switches and options of a cargo command line and names its subcommand and the index of its first argument (undefined for a switch it does not know). */
function cargoHeadV1(args:readonly string[]):Readonly<{subcommand:string|undefined;next:number}>|undefined{
 let index=1;
 for(;index<args.length;index++){
  const argument=args[index]!;
  if(argument==="--"){index++;break;}
  if(!argument.startsWith("-"))break;
  const [flag,attached]=[argument.split("=")[0]!,argument.includes("=")];
  if(cargoOuterSwitches.has(argument))continue;
  if(cargoOuterValues.has(flag)||globalOptionValues.has(flag)){if(!attached)index++;continue;}
  return undefined;
 }
 return {subcommand:args[index],next:index+1};
}

/** 🦀️ The local crates and the manifests a `cargo check|test|build|clippy` of named packages (`-p`, or the package of `--manifest-path`) builds, from the manifests alone: the repository-relative directories of the crate closure and every `Cargo.toml` the closure read (the workspace manifests included). Undefined for a workspace-wide selection, a flag it does not know, patched manifests, a package that is not found, or a closure that contains the checkout root.
 * @see ../../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts */
export function snapshotCargoSelectionV1(request:Readonly<{root:string;cwd:string;operation:readonly string[]}>):Readonly<{directories:readonly string[];manifests:readonly string[]}>|undefined{
 const names=new Set<string>();let manifest="Cargo.toml";
 const args=request.operation,head=cargoHeadV1(args);
 if(head===undefined)return undefined;
 let index=head.next;
 const subcommand=head.subcommand;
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
  const closure=manifestClosureV1(request.root,roots,{scope:"package",tests:"all"});
  if(closure.unsupported.length>0||closure.crates.length===0)return undefined;
  if(closure.crates.some(crate=>crate.directory==="."))return undefined;
  return {directories:closure.crates.map(crate=>crate.directory),manifests:closure.inputs.filter(input=>input.digest!==null&&input.path.endsWith("Cargo.toml")).map(input=>input.path)};
 }catch{return undefined;}
}

function editHealthCargoScopeV1(request:Readonly<{root:string;cwd:string;operation:readonly string[]}>):EditHealthScopeV1|undefined{
 const head=cargoHeadV1(request.operation);
 if(head?.subcommand==="update"){
  const tail=request.operation.slice(head.next),flags=new Set<string>();let file:string|undefined,packageName:string|undefined;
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
 const selection=snapshotCargoSelectionV1(request);
 if(selection===undefined)return undefined;
 const directories=selection.directories;
 return {version:1,proof:"cargo-packages",lanes:{typescript:{files:[],directories,above:false},rust:{files:[],directories}}};
}

/** 🎯️ The proof an exact command gives the edit health wait: for `test-file` of existing regular test files with only inert flags, the bounded import closure and member directories of the TypeScript lane (the whole lane remains in scope if the import budget runs out); for `cargo check|test|build|clippy` of named packages (`-p`, or the package of the manifest) the local crate closure of `Cargo.toml` files for both lanes (undefined for workspace wide selection, unknown flags, patched manifests or a package that is not found). `typecheck` reads TypeScript only, so it is proven to read nothing of the Rust lane (the TypeScript lane always waits); a named-test scope states the same for its Rust lane. Everything else is `undefined`: the wait then covers every broken lane.
 * @see ../../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/🧬️schema/🔣️.json */
export function snapshotEditHealthScopeV1(request:Readonly<{root:string;cwd:string;operation:readonly string[]}>):EditHealthScopeV1|undefined{
 try{
  if(request.operation[0]==="test-file")return editHealthTestScopeV1(request);
  if(request.operation[0]==="cargo")return editHealthCargoScopeV1(request);
  if(request.operation[0]==="typecheck")return {version:1,proof:"typescript-only",lanes:{rust:noCargoReachV1}};
 }catch{}
 return undefined;
}
