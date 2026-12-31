/** 🦀️ What the gate reads of Cargo, by manifests alone and only as far as a set asks: the crate that owns a file, the crates that depend on it directly and whether a workspace's lock still fits its manifests. No compiler, no Cargo, no graph of the whole checkout.
 * Everything is read through `GateTreeV1`, so the tree can be the checkout with the author's bytes over it or the checkout as it was before them.
 * @see https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html */
import {spawnSync} from "node:child_process";
import {readFileSync,readdirSync,statSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {join,posix} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {rustGraphOfIndexV1,type RustGraphV1} from "../../../../📚️library/🏗️build/🦀️rust-change/🟦️.ts";

/** 🌳️ A tree of files by repository-relative path: text of a file (`undefined`: absent), the entries of a directory and every `Cargo.toml` it knows. `prepare` reads the manifests ahead, several at once. */
export type GateTreeV1=Readonly<{text(path:string):string|undefined;entries(directory:string):readonly Readonly<{name:string;directory:boolean}>[];manifests():readonly string[];prepare?():Promise<void>}>;

/** 🧾️ One declared dependency of a manifest. */
export type GateDependencyV1=Readonly<{key:string;package?:string;path?:string;inherited:boolean;optional:boolean;dev:boolean}>;
/** 📜️ What the gate reads of one manifest; `targets` are the declared source roots. */
export type GateManifestV1=Readonly<{name?:string;pointer?:string;workspace?:Readonly<{members:readonly string[];exclude:readonly string[];dependencies:ReadonlyMap<string,Readonly<{package?:string;path?:string}>>}>;targets:readonly string[];library?:string;patches:readonly string[];dependencies:readonly GateDependencyV1[]}>;
/** 🕳️ One line a lock lacks: the dependency of a crate, or with no dependency the crate itself. */
export type GateLockGapV1=Readonly<{manifest:string;lock:string;crate:string;dependency?:string}>;

const table=(value:unknown):Record<string,any>=>typeof value==="object"&&value!==null&&!Array.isArray(value)?value as Record<string,any>:{};
const list=(value:unknown):string[]=>Array.isArray(value)?value.filter(row=>typeof row==="string"):[];
const under=(directory:string,name:string):string=>directory===""?name:`${directory}/${name}`;
const up=(path:string):string=>{const at=path.lastIndexOf("/");return at<0?"":path.slice(0,at);};
const MANIFEST="Cargo.toml",LOCK="Cargo.lock",KINDS=["dependencies","dev-dependencies","build-dependencies"] as const;

/** 🔤️ A repository-relative path without `.` and `..` segments; the root is the empty text. */
export const gatePathV1=(...parts:string[]):string=>{const found=posix.normalize(posix.join(...parts));return found==="."?"":found.replace(/\/$/u,"");};

/** 📖️ Reads one manifest text; an unreadable one is a manifest without a package. */
export function gateManifestV1(text:string):GateManifestV1{
 let doc:Record<string,any>;
 try{doc=table(runtimeParseTomlV1(text));}catch{return {targets:[],patches:[],dependencies:[]};}
 const pkg=table(doc.package),dependencies:GateDependencyV1[]=[],targets:string[]=[],library=table(doc.lib).path;
 for(const scope of [doc,...Object.values(table(doc.target)).map(table)])for(const kind of KINDS)for(const[key,value]of Object.entries(table(scope[kind]))){
  const row=table(value);
  dependencies.push({key,...typeof row.package==="string"?{package:row.package}:{},...typeof row.path==="string"?{path:row.path}:{},inherited:row.workspace===true,optional:row.optional===true,dev:kind==="dev-dependencies"});
 }
 if(typeof library==="string")targets.push(library);
 for(const kind of ["bin","test","bench","example"])for(const row of Array.isArray(doc[kind])?doc[kind]:[])if(typeof table(row).path==="string")targets.push(table(row).path);
 if(typeof pkg.build==="string")targets.push(pkg.build);
 const workspace=doc.workspace===undefined?undefined:{members:list(table(doc.workspace).members),exclude:list(table(doc.workspace).exclude),dependencies:new Map(Object.entries(table(table(doc.workspace).dependencies)).map(([key,value])=>[key,table(value) as {package?:string;path?:string}]))};
 const patches=Object.values(table(doc.patch)).flatMap(source=>Object.values(table(source)).flatMap(row=>typeof table(row).path==="string"?[table(row).path as string]:[]));
 return {...typeof pkg.name==="string"?{name:pkg.name}:{},...typeof pkg.workspace==="string"?{pointer:pkg.workspace}:{},...workspace?{workspace}:{},...typeof library==="string"?{library}:{},targets,patches,dependencies};
}

/** 💽️ The tree of a checkout with `over` laid over it (`null`: deleted). The manifests are the ones git's index names, the ones of `over` and `extra` (files the journals name that git does not track yet). */
export function gateDiskTreeV1(root:string,over:ReadonlyMap<string,string|null>=new Map(),extra:()=>readonly string[]=()=>[]):GateTreeV1{
 const held=new Map<string,string|undefined>();
 let listed:readonly string[]|undefined;
 const manifests=():readonly string[]=>{
  if(listed)return listed;
  const git=spawnSync("git",["-C",root,"ls-files","-z","--",MANIFEST,"**/"+MANIFEST],{encoding:"utf8",maxBuffer:1<<28});
  if(git.status!==0)throw Error("gate-manifest-list: "+git.stderr);
  const found=new Set([...git.stdout.split("\0").filter(path=>path!==""&&!path.startsWith(".🧬semio/")),...extra().filter(path=>path===MANIFEST||path.endsWith("/"+MANIFEST))]);
  for(const[path,text]of over)if(path===MANIFEST||path.endsWith("/"+MANIFEST))if(text===null)found.delete(path);else found.add(path);
  return listed=[...found].sort();
 };
 const text=(path:string):string|undefined=>{
  const own=over.get(path);
  if(own!==undefined)return own??undefined;
  if(!held.has(path))try{held.set(path,readFileSync(join(root,path),"utf8"));}catch{held.set(path,undefined);}
  return held.get(path);
 };
 return {
  text,manifests,
  entries(directory){
   const found=new Map<string,boolean>();
   try{for(const entry of readdirSync(join(root,directory),{withFileTypes:true}))found.set(entry.name,entry.isDirectory()||entry.isSymbolicLink()&&statSync(join(root,directory,entry.name),{throwIfNoEntry:false})?.isDirectory()===true);}catch{}
   for(const[path,content]of over){
    if(directory!==""&&!path.startsWith(directory+"/"))continue;
    const rest=path.slice(directory===""?0:directory.length+1),at=rest.indexOf("/");
    if(content===null){if(at<0)found.delete(rest);}else found.set(at<0?rest:rest.slice(0,at),at>=0);
   }
   return [...found].map(([name,folder])=>({name,directory:folder}));
  },
  async prepare(){
   const paths=manifests().filter(path=>!over.has(path)&&!held.has(path));
   for(let at=0;at<paths.length;at+=64)await Promise.all(paths.slice(at,at+64).map(async path=>{held.set(path,await readFile(join(root,path),"utf8").catch(()=>undefined));}));
  },
 };
}

/** 🗂️ The crates of a tree as far as they are asked for, each manifest parsed once. */
export function gateCratesV1(tree:GateTreeV1){
 const parsed=new Map<string,GateManifestV1|undefined>();
 const manifest=(directory:string):GateManifestV1|undefined=>{
  if(!parsed.has(directory)){const text=tree.text(under(directory,MANIFEST));parsed.set(directory,text===undefined?undefined:gateManifestV1(text));}
  return parsed.get(directory);
 };
 const workspaceOf=(directory:string):string=>{
  const pointer=manifest(directory)?.pointer;
  if(pointer!==undefined)return gatePathV1(directory,pointer);
  for(let at=directory;;at=up(at)){
   if(manifest(at)?.workspace)return at;
   if(at==="")return directory;
  }
 };
 const expand=(base:string,pattern:string):string[]=>pattern.split("/").filter(part=>part&&part!==".").reduce((found,segment)=>found.flatMap(directory=>{
  if(!/[*?]/u.test(segment))return [gatePathV1(directory,segment)];
  const wanted=new RegExp("^"+segment.replace(/[.+^${}()|[\]\\]/gu,"\\$&").replace(/\*/gu,"[^/]*").replace(/\?/gu,"[^/]")+"$","u");
  return tree.entries(directory).filter(entry=>entry.directory&&wanted.test(entry.name)).map(entry=>under(directory,entry.name));
 }),[base]);
 const declaredMembers=(workspace:string):readonly string[]=>{
  const declared=manifest(workspace)?.workspace;
  if(!declared)return manifest(workspace)?.name===undefined?[]:[workspace];
  const excluded=new Set(declared.exclude.flatMap(pattern=>expand(workspace,pattern))),found=new Set(declared.members.flatMap(pattern=>expand(workspace,pattern)).filter(directory=>!excluded.has(directory)&&manifest(directory)!==undefined));
  if(manifest(workspace)!.name!==undefined)found.add(workspace);
  return [...found].sort();
 };
 const needs=(directory:string):readonly Readonly<{name:string;directory?:string;optional:boolean;dev:boolean}>[]=>{
  const own=manifest(directory);
  if(!own)return [];
  const home=workspaceOf(directory),shared=manifest(home)?.workspace?.dependencies;
  return own.dependencies.map(row=>{
   const inherited=row.inherited?shared?.get(row.key):undefined,path=row.path!==undefined?gatePathV1(directory,row.path):inherited?.path!==undefined?gatePathV1(home,inherited.path):undefined;
   const name=(path===undefined?undefined:manifest(path)?.name)??row.package??inherited?.package??row.key;
   return {name,...path===undefined?{}:{directory:path},optional:row.optional,dev:row.dev};
  });
 };
 const members=(workspace:string):readonly string[]=>{
  const found=new Set(declaredMembers(workspace)),todo=[...found];
  while(todo.length)for(const row of needs(todo.pop()!))if(row.directory!==undefined&&!found.has(row.directory)&&(workspace===""||row.directory.startsWith(workspace+"/"))&&manifest(row.directory)?.name!==undefined&&workspaceOf(row.directory)===workspace){found.add(row.directory);todo.push(row.directory);}
  return [...found].sort();
 };
 const targets=(directory:string):readonly string[]=>{
  const own=manifest(directory);
  if(!own)return [];
  return [...new Set([...own.targets,...own.library===undefined?["src/lib.rs"]:[],"src/main.rs","build.rs"].map(path=>gatePathV1(directory,path)))].filter(path=>tree.text(path)!==undefined);
 };
 return {manifest,workspaceOf,members,needs,targets};
}

const mounts=(tree:GateTreeV1,sources:readonly string[]):ReadonlySet<string>=>{
 const seen=new Set(sources),queue=[...sources],found=new Set<string>();
 while(queue.length&&seen.size<=4096){
  const file=queue.pop()!,text=tree.text(file);
  if(text===undefined)continue;
  for(const match of text.matchAll(/#\s*\[\s*path\s*=\s*"([^"]+\.rs)"\s*\]|\binclude!\s*\(\s*"([^"]+\.rs)"/gu)){
   const target=gatePathV1(up(file),match[1]??match[2]!);
   if(!seen.has(target)){seen.add(target);queue.push(target);found.add(up(target));}
  }
 }
 return found;
};

/** 🧭️ The part of the Rust graph a set needs: the crates that own `paths` and their direct dependents, found through the manifests alone. A file belongs to the nearest directory that holds a manifest with a package, a source root of one or a directory its sources mount. A dependent names its crate by the package name or by the key of a renaming workspace dependency. */
export function gateNeighbourhoodV1(paths:readonly string[],tree:GateTreeV1):RustGraphV1{
 const crates=gateCratesV1(tree),all=tree.manifests().map(up),known=new Set(all);
 const owner=(path:string):string|undefined=>{
  for(let at=up(path);;at=up(at)){
   if(known.has(at)&&crates.manifest(at)?.name!==undefined)return at;
   const below=all.filter(directory=>(at===""||directory.startsWith(at+"/"))&&directory!==at);
   if(below.length<=256){
    const named=below.filter(directory=>crates.manifest(directory)?.name!==undefined);
    const found=named.find(directory=>crates.targets(directory).some(target=>up(target)===at))??named.find(directory=>mounts(tree,crates.targets(directory)).has(at));
    if(found!==undefined)return found;
   }
   if(at==="")return undefined;
  }
 };
 const byDirectory=new Map<string,string>(),workspaces=new Map<string,string>(),owners=new Map<string,string>(),dependencies=new Map<string,string[]>(),touched=new Set<string>();
 const note=(directory:string):string=>{
  const name=crates.manifest(directory)!.name!;
  byDirectory.set(directory,name);owners.set(directory,name);
  workspaces.set(name,under(crates.workspaceOf(directory),MANIFEST));
  return name;
 };
 for(const path of paths){
  const found=owner(path);
  if(found===undefined)continue;
  const name=note(found);
  touched.add(name);
  if(up(path)!==found&&!path.startsWith(found+"/"))owners.set(up(path),name);
 }
 const words=new Set(touched),wanted=():string[]=>all.filter(directory=>{const text=tree.text(under(directory,MANIFEST));return text!==undefined&&[...words].some(word=>text.includes(word));});
 for(const directory of wanted())for(const[key,row]of crates.manifest(directory)?.workspace?.dependencies??[])if(row.package!==undefined&&touched.has(row.package))words.add(key);
 for(const directory of wanted()){
  if(crates.manifest(directory)?.name===undefined)continue;
  const uses=crates.needs(directory).map(row=>row.name).filter(name=>touched.has(name));
  if(!uses.length)continue;
  const name=note(directory);
  dependencies.set(name,[...new Set(uses)]);
 }
 for(const directory of byDirectory.keys())for(const root of crates.targets(directory).map(up))if(!owners.has(root))owners.set(root,byDirectory.get(directory)!);
 return rustGraphOfIndexV1({byDirectory,dependencies,workspaces,owners});
}

/** 🔐️ What the lock of a workspace lacks for `--locked`: a crate reachable from its members that has no entry, or whose entry lacks a declared dependency. An optional dependency is in a lock only when a feature asks for it, so neither its line nor a crate reached only through it counts as lacking; versions, sources and lines too many are not judged; a test-only dependency counts for members alone. */
export function gateLockGapsV1(workspace:string,tree:GateTreeV1):readonly GateLockGapV1[]{
 const crates=gateCratesV1(tree),home=up(workspace),lock=under(home,LOCK),text=tree.text(lock),members=new Set(crates.members(home));
 if(text===undefined)return [{manifest:workspace,lock,crate:""}];
 const entries=new Map<string,Set<string>>();
 for(const row of (table(runtimeParseTomlV1(text)).package??[]) as Record<string,any>[])if(row.source===undefined)entries.set(row.name,new Set([...entries.get(row.name)??[],...list(row.dependencies).map(reference=>reference.split(" ")[0]!)]));
 const gaps:GateLockGapV1[]=[],seen=new Set<string>(),todo=[...members].map(directory=>({directory,certain:true}));
 while(todo.length){
  const{directory,certain}=todo.pop()!,name=crates.manifest(directory)?.name,key=JSON.stringify([directory,certain]);
  if(seen.has(key)||name===undefined)continue;
  seen.add(key);
  const needs=crates.needs(directory).filter(row=>!row.dev||members.has(directory)),held=entries.get(name),manifest=under(directory,MANIFEST);
  if(!held){if(certain)gaps.push({manifest,lock,crate:name});}
  else for(const row of needs)if(!row.optional&&!held.has(row.name)&&!(row.dev&&row.name===name))gaps.push({manifest,lock,crate:name,dependency:row.name});
  todo.push(...needs.flatMap(row=>row.directory===undefined?[]:[{directory:row.directory,certain:certain&&!row.optional}]));
 }
 return [...new Map(gaps.map(gap=>[JSON.stringify(gap),gap])).values()].sort((a,b)=>JSON.stringify(a)<JSON.stringify(b)?-1:1);
}

/** ✍️ The missing line of a gap in words a reader can act on. */
export const gateLockLineV1=(gap:GateLockGapV1):string=>gap.crate===""?gap.lock:gap.dependency===undefined?`[[package]] name = "${gap.crate}"`:`"${gap.dependency}" in the dependencies of ${gap.crate}`;
