import {existsSync,readFileSync,readdirSync} from "node:fs";
import {join,posix} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};

/** 🧭️ One crate as its manifest declares it: package name, manifest directory, the manifest of the Cargo workspace that owns it, the directories its sources are mounted from outside the manifest directory (`[lib] path`, `[[bin]] path`, `build`), and the crates it depends on by package name (path dependencies resolved by directory, renamed and workspace-inherited ones by their package name). */
export type RustCrateRowV1=Readonly<{name:string;directory:string;workspace:string;roots:readonly string[];needs:readonly string[]}>;
/** 🗂️ What a manifest says before the crates are linked: its package (if any), whether it is a workspace root, its explicit workspace, its target paths and its dependency tables. */
export type RustManifestV1=Readonly<{name?:string;isWorkspace:boolean;workspace?:string;targets:readonly string[];dependencies:readonly Readonly<{key:string;package?:string;path?:string;inherited:boolean}>[];workspaceDependencies:ReadonlyMap<string,string>}>;

const table=(value:unknown):Record<string,any>=>typeof value==="object"&&value!==null&&!Array.isArray(value)?value as Record<string,any>:{};
const rows=(value:unknown):Record<string,any>[]=>Array.isArray(value)?value.map(table):[];
const flat=(path:string):string=>posix.normalize(path.split("\\").join("/"));

/** 📜️ Reads one manifest text under the closed table of this module: `[package]`, `[workspace]`, `[lib]`, `[[bin]]`, `build` and every dependency table (also `target.*`). An unreadable text is a manifest without a package. */
export function rustReadManifestV1(text:string):RustManifestV1{
 let doc:Record<string,any>;
 try{doc=table(runtimeParseTomlV1(text));}catch{return {isWorkspace:false,targets:[],dependencies:[],workspaceDependencies:new Map()};}
 const pkg=table(doc.package),targets:string[]=[],dependencies:{key:string;package?:string;path?:string;inherited:boolean}[]=[];
 const lib=table(doc.lib);if(typeof lib.path==="string")targets.push(lib.path);
 for(const kind of ["bin","test","bench","example"])for(const row of rows(doc[kind]))if(typeof row.path==="string")targets.push(row.path);
 if(typeof pkg.build==="string")targets.push(pkg.build);
 const read=(tables:unknown):void=>{for(const [key,value] of Object.entries(table(tables))){const row=table(value);dependencies.push({key,...typeof row.package==="string"?{package:row.package}:{},...typeof row.path==="string"?{path:row.path}:{},inherited:row.workspace===true});}};
 for(const name of policy.dependencyTables)read(doc[name]);
 for(const target of Object.values(table(doc.target)))for(const name of policy.dependencyTables)read(table(target)[name]);
 const shared=new Map<string,string>();
 for(const [key,value] of Object.entries(table(table(doc.workspace).dependencies)))shared.set(key,typeof table(value).package==="string"?table(value).package:key);
 return {...typeof pkg.name==="string"?{name:pkg.name}:{},isWorkspace:doc.workspace!==undefined,...typeof pkg.workspace==="string"?{workspace:pkg.workspace}:{},targets,dependencies,workspaceDependencies:shared};
}

type RustLimitsV1=Readonly<{roots:readonly string[];excludedSegments:readonly string[];manifestName:string}>;
const reader=(root:string,limits:RustLimitsV1)=>{
 const read=new Map<string,RustManifestV1|null>();
 const manifestOf=(directory:string):RustManifestV1|null=>{
  if(read.has(directory))return read.get(directory)!;
  const file=join(root,directory,limits.manifestName);let value:RustManifestV1|null=null;
  if(existsSync(file))try{value=rustReadManifestV1(readFileSync(file,"utf8"));}catch{value=null;}
  read.set(directory,value);return value;
 };
 const workspaceOf=(directory:string):string=>{
  const explicit=manifestOf(directory)?.workspace;
  if(explicit!==undefined)return posix.join(flat(posix.join(directory,explicit)),limits.manifestName);
  for(let at=directory;;at=posix.dirname(at)){
   const here=at==="."?"":at;
   if(manifestOf(here)?.isWorkspace===true)return here===""?limits.manifestName:posix.join(here,limits.manifestName);
   if(here==="")return posix.join(directory,limits.manifestName);
  }
 };
 return {manifestOf,workspaceOf};
};

/** 🔗️ The directories of the Rust files a crate mounts by `#[path = "..."]` or `include!("....rs")`, followed from its target files and `src/lib.rs` / `src/main.rs` through every mounted file (a bounded number of files, relative to the mounting file): a module of a crate that sits outside its manifest directory has no Cargo.toml above it, yet a change of it changes that crate. */
function rustMountedDirectoriesV1(root:string,directory:string,targets:readonly string[]):readonly string[]{
 const queue=[...targets.map(path=>flat(posix.join(directory,path))),posix.join(directory,"src/lib.rs"),posix.join(directory,"src/main.rs")],seen=new Set<string>(),found=new Set<string>();
 for(const file of queue){
  if(seen.has(file)||seen.size>=policy.limits.maximumMountedFiles)continue;seen.add(file);
  let text:string;try{text=readFileSync(join(root,file),"utf8");}catch{continue;}
  for(const match of text.matchAll(/#\[\s*path\s*=\s*"([^"]+)"\s*\]|\binclude!\(\s*"([^"]+\.rs)"\s*\)/gu)){const target=flat(posix.join(posix.dirname(file),(match[1]??match[2])!));found.add(posix.dirname(target));queue.push(target);}
 }
 return [...found];
}

/** 🗺️ The crates below the policy roots of a checkout: every manifest with a `[package]`, linked to its workspace (the explicit `workspace` key, else the nearest ancestor manifest with `[workspace]`, else itself), its mounted source roots and its dependencies. Folders of the policy exclusions and symbolic links are not entered. */
export function rustReadCratesV1(root:string,limits:RustLimitsV1=policy):ReadonlyMap<string,RustCrateRowV1>{
 const excluded=new Set(limits.excludedSegments),{manifestOf,workspaceOf}=reader(root,limits),found:string[]=[];
 const walk=(directory:string):void=>{
  let entries;try{entries=readdirSync(join(root,directory),{withFileTypes:true});}catch{return;}
  for(const entry of entries){
   if(excluded.has(entry.name))continue;
   if(entry.isDirectory())walk(directory===""?entry.name:directory+"/"+entry.name);
   else if(entry.name===limits.manifestName&&manifestOf(directory)?.name!==undefined)found.push(directory);
  }
 };
 for(const name of limits.roots)walk(name);
 const byDirectory=new Map(found.map(directory=>[directory,manifestOf(directory)!.name!] as const)),crates=new Map<string,RustCrateRowV1>();
 for(const directory of [...found].sort()){
  const manifest=manifestOf(directory)!,workspace=workspaceOf(directory),home=posix.dirname(workspace),shared=manifestOf(home==="."?"":home)?.workspaceDependencies??new Map<string,string>();
  const roots=[...new Set([...manifest.targets.map(path=>posix.dirname(flat(posix.join(directory,path)))),...rustMountedDirectoriesV1(root,directory,manifest.targets)].filter(path=>path!==directory&&!path.startsWith(directory+"/")))].sort();
  const needs=new Set<string>();
  for(const row of manifest.dependencies){
   const byPath=row.path===undefined?undefined:byDirectory.get(flat(posix.join(directory,row.path)));
   needs.add(byPath??row.package??(row.inherited?shared.get(row.key):undefined)??row.key);
  }
  crates.set(directory,{name:manifest.name!,directory,workspace,roots,needs:[...needs].sort()});
 }
 return crates;
}

/** 📦️ The crates named by the manifests of a gate (paths relative to `root`) with the one Cargo workspace they share: what a worker needs to build the `cargo` call of a group. A manifest without a package, or manifests of different workspaces, are refused. */
export function rustGroupOfManifestsV1(root:string,manifests:readonly string[],limits:RustLimitsV1=policy):Readonly<{crates:readonly string[];workspace:string}>{
 const {manifestOf,workspaceOf}=reader(root,limits),crates:string[]=[],spaces=new Set<string>();
 for(const path of manifests){
  const directory=posix.dirname(flat(path)),name=manifestOf(directory==="."?"":directory)?.name;
  if(name===undefined||posix.basename(flat(path))!==limits.manifestName)throw Error("rust-manifest-without-package:"+path);
  crates.push(name);spaces.add(workspaceOf(directory==="."?"":directory));
 }
 if(spaces.size!==1)throw Error("rust-manifests-in-"+spaces.size+"-workspaces");
 return {crates,workspace:[...spaces][0]!};
}

/** 🎯️ The crate a path belongs to: the nearest ancestor directory that is the manifest directory of a crate or a source root mounted for one (a manifest wins over a source root in the same directory). */
export function rustOwnerOfPathV1(path:string,owners:ReadonlyMap<string,string>):Readonly<{crate:string;dir:string}>|undefined{
 for(let directory=posix.dirname(path);directory!=="."&&directory!=="/"&&directory!=="";directory=posix.dirname(directory)){
  const crate=owners.get(directory);
  if(crate!==undefined)return {crate,dir:directory};
 }
 return undefined;
}

/** 🧱️ The table of directories to crates: mounted source roots first, then manifest directories, so a manifest directory wins. */
export function rustOwnersV1(crates:ReadonlyMap<string,RustCrateRowV1>):ReadonlyMap<string,string>{
 const owners=new Map<string,string>();
 for(const row of crates.values())for(const root of row.roots)if(!owners.has(root))owners.set(root,row.name);
 for(const row of crates.values())owners.set(row.directory,row.name);
 return owners;
}
