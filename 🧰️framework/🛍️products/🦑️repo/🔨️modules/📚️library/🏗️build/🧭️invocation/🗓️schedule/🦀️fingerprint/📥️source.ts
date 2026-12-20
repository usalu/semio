import {createHash,randomUUID} from "node:crypto";
import {dirname,isAbsolute,join,relative} from "node:path";
import {rustCrateOfPathV1,rustGraphV1,rustMountedRootsByCrateV1,type RustGraphV1} from "../../../🦀️rust-change/🟦️.ts";
import {cargoFingerprintRootsV1,createRustCargoSourceReaderV1} from "../../../🦀️rust-change/📖️cargo-source/🟦️.ts";

const CARGO_ENVIRONMENT_V1=/^(?:RUSTFLAGS|RUSTDOCFLAGS|CARGO_ENCODED_RUSTFLAGS|CARGO_BUILD_.*|CARGO_PROFILE_.*|CARGO_TARGET_.*|CARGO_TARGET_DIR|RUSTC_WRAPPER|RUSTUP_TOOLCHAIN)$/u;
const CARGO_ROOT_FILES_V1=["Cargo.toml","Cargo.lock","rust-toolchain","rust-toolchain.toml",".cargo/config.toml",".cargo/config"];

/** 🧾️ Validates the named environment inputs shared by Cargo fingerprinting and test merging. */
export function cargoRuntimeInputsV1(environment:NodeJS.ProcessEnv):ReadonlySet<string>|undefined{
 const names=environment.SEMIO_CARGO_RUNTIME_INPUTS?.split(",")??[];
 const inputs=new Set(names);
 if(names.length>32||inputs.size!==names.length||names.some(name=>!(/^[A-Z_][A-Z0-9_]{0,127}$/u.test(name))||environment[name]===undefined))return undefined;
 return inputs;
}

/** 🌡️ The Cargo environment that changes what a command compiles (`RUSTFLAGS`, `CARGO_BUILD_*`, `CARGO_PROFILE_*`, ...) plus the named runtime inputs, sorted by name. */
export function cargoEnvironmentStampV1(environment:NodeJS.ProcessEnv,runtimeInputs:ReadonlySet<string>=new Set()):readonly (readonly [string,string])[]{
 return Object.entries(environment).filter((row):row is [string,string]=>row[1]!==undefined&&(CARGO_ENVIRONMENT_V1.test(row[0])||runtimeInputs.has(row[0]))).sort(([left],[right])=>left<right?-1:1);
}

/** 🦀️ The package selection of a cargo command line (the arguments after `--`): the names after `-p`, `--package` (also `--package=x`, `-px`), `workspace` for `--workspace` and `--all`, the names after `--exclude`; nothing named selects the package of the working directory. */
export function cargoSelectionV1(cargoArguments:readonly string[]):Readonly<{packages:readonly string[];workspace:boolean;excluded:readonly string[]}>{
 const packages:string[]=[],excluded:string[]=[];let workspace=false;
 for(let at=0;at<cargoArguments.length;at++){
  const token=cargoArguments[at]!,next=cargoArguments[at+1];
  if(token==="--workspace"||token==="--all"){workspace=true;continue;}
  const named=token.startsWith("--package=")?token.slice(10):token.startsWith("--exclude=")?token.slice(10):token.startsWith("-p")&&token.length>2&&!token.startsWith("--")?token.slice(2):undefined;
  if(named!==undefined){(token.startsWith("--exclude=")?excluded:packages).push(named);continue;}
  if((token==="-p"||token==="--package")&&next!==undefined){packages.push(next);at++;}
  else if(token==="--exclude"&&next!==undefined){excluded.push(next);at++;}
 }
 return{packages,workspace,excluded};
}

/** 🔭️ The packages a cargo selection compiles: the selected packages (the whole workspace, the `-p` names, or the package of the working directory when nothing is named) without the excluded ones, plus every workspace member they depend on; `undefined` when a named package or the working directory belongs to no member.
 * @see ../🧪️tests/🏷️work-class/🟦️.test.ts */
export function cargoReachV1(selection:ReturnType<typeof cargoSelectionV1>,graph:Pick<RustGraphV1,"directories"|"dependencies">,ownerOfWorkingDirectory:()=>string|undefined):ReadonlySet<string>|undefined{
 const seeds=selection.workspace?[...graph.directories.keys()].sort():[...selection.packages];
 if(!selection.workspace&&seeds.length===0){
  const owner=ownerOfWorkingDirectory();
  if(owner===undefined)return undefined;
  seeds.push(owner);
 }
 if(seeds.some(name=>!graph.directories.has(name)))return undefined;
 const reach=new Set<string>(seeds.filter(name=>!selection.excluded.includes(name))),pending=[...reach];
 while(pending.length>0)for(const dependency of graph.dependencies.get(pending.pop()!)??[])if(!reach.has(dependency)){reach.add(dependency);pending.push(dependency);}
 return reach;
}

/** 🧬️ The content identity of what a `repo cargo` command compiles, from its real inputs and not from a directory scan: the selected packages (the workspace, `-p` names, or the package of the working directory), the whole command line after `--` (profile, features, target, test selection), the cargo environment that changes the output (`RUSTFLAGS`, \`CARGO_BUILD_*\`, \`CARGO_PROFILE_*\`, ...), the workspace root files (manifest, lock file, toolchain, cargo config) and the Cargo workspace manifest and lock file of those members, and the SHA-256 of every file of every workspace member the selection depends on (the forward closure of the dependency graph of the checkout, `rustCrateFilesV1`, with the source roots mounted for a member from outside its directory). A selection that cannot be resolved, a command without a `--` part or a graph that cannot be read gets a unique fingerprint, so such a command is never merged. Names listed in SEMIO_CARGO_RUNTIME_INPUTS also bind their exact environment values to the scheduled job. Invalid or missing declarations prevent coalescing. */
export async function cargoFingerprintV1(root:string,cwd:string,args:readonly string[],environment:NodeJS.ProcessEnv,ports:Readonly<{graph?:RustGraphV1;reader?:ReturnType<typeof createRustCargoSourceReaderV1>;signal?:AbortSignal}>={}):Promise<string>{
 const unique=():string=>"unresolved:"+randomUUID(),boundary=args.indexOf("--");
 ports.signal?.throwIfAborted();
 if(boundary<0)return unique();
 try{
  const runtimeInputs=cargoRuntimeInputsV1(environment);
  if(runtimeInputs===undefined)return unique();
  const cargoArguments=args.slice(boundary+1),selection=cargoSelectionV1(cargoArguments),graph=ports.graph??rustGraphV1(root);
  const reach=cargoReachV1(selection,graph,()=>rustCrateOfPathV1((isAbsolute(cwd)?relative(root,cwd):cwd).split("\\").join("/"),graph)?.crate);
  if(reach===undefined)return unique();
  const reader=ports.reader??createRustCargoSourceReaderV1(root,graph,ports.signal);
  const mounts=rustMountedRootsByCrateV1(graph,reach);
  const crates:(readonly [string,string])[]=[];
  for(const name of [...reach].sort()){
   ports.signal?.throwIfAborted();
   const own=graph.directories.get(name)!,hash=createHash("sha256");
   for(const directory of cargoFingerprintRootsV1(own,mounts.get(name)??[],graph))
    for await(const file of reader.files(directory))hash.update((directory===own?"":directory+"/")+file.name+"\0").update(file.digest).update("\n");
   crates.push([name,hash.digest("hex")]);
  }
  const workspaces:(readonly [string,string,string])[]=[],rootFiles:(readonly [string,string])[]=[];
  const paths=[...new Set([...reach].map(name=>graph.workspaces.get(name)).filter((path):path is string=>path!==undefined))].sort();
  for(const path of paths)workspaces.push([path,await reader.digest(path)??"absent",await reader.digest(join(dirname(path),"Cargo.lock"))??"absent"]);
  for(const name of CARGO_ROOT_FILES_V1){const digest=await reader.digest(name);if(digest!==undefined)rootFiles.push([name,digest]);}
  ports.signal?.throwIfAborted();
  const stamp=cargoEnvironmentStampV1(environment,runtimeInputs);
  return createHash("sha256").update(JSON.stringify({selection:{workspace:selection.workspace,packages:[...selection.packages].sort(),excluded:[...selection.excluded].sort()},command:cargoArguments,environment:stamp,rootFiles,workspaces,crates})).digest("hex");
 }catch{ports.signal?.throwIfAborted();return unique();}
}
