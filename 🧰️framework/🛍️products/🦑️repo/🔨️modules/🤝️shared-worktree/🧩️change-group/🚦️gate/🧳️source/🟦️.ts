/** 🧳️ The smallest folder in which the crates of one Cargo workspace can be checked elsewhere: the workspace's manifest, lock and toolchain, the manifest and target roots of every member (Cargo resolves them all), and for the asked crates and their path dependencies every source they mount or include, their own folders, the small tables beside their sources and what the macros of this repository read by name.
 * The selection reads through `GateTreeV1`; laying copies the selected files (block sharing where the file system can) and writes the author's bytes over them. A file that stayed as it was keeps its identity, so sending it again costs no hashing.
 * @see ../../../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/📤️send/🟦️.ts */
import {constants,existsSync,statSync} from "node:fs";
import {copyFile,mkdir,readdir,rm,stat,utimes,writeFile} from "node:fs/promises";
import {dirname,join,relative,resolve,sep} from "node:path";
import {reachedFilesV1} from "../../../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🗺️paths/🟦️.ts";
import {gateCratesV1,gatePathV1,type GateTreeV1} from "../🦀️crates/🟦️.ts";

/** 📦️ The files of a source and what a source names that the tree does not have. */
export type GateSourceV1=Readonly<{files:readonly string[];missing:readonly string[]}>;

const DSL="🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/",AUTHORITY=DSL+"🔣️mutation-authority.json",INDEX=DSL+"🗂️schema-document-index/";
const TESTS=["🧫️fixtures","🧪️fixtures","🧪️tests"],SKIPPED=["target",".cache","node_modules"],TABLES=/\.(?:json|toml|csv|txt)$/u;
const DERIVES=/^\s*#\[(?:cfg_attr\([^\n]*)?derive\([^)]*\b(?:MutationLeaf|Mutations)\b/mu,LEAF=/^\s*#\[(?:cfg_attr\([^\n]*)?derive\([^)]*\bMutationLeaf\b/mu;
const LITERAL=/"([^"\n\\]{1,300}\.(?:json|jsonl|csv|tsv|txt|toml|md|svg|gltf|glb|bin|graphql|proto|wit|wgsl))"/gu;
const up=(path:string):string=>path.includes("/")?path.slice(0,path.lastIndexOf("/")):"";
const under=(directory:string,name:string):string=>directory===""?name:`${directory}/${name}`;

const walk=(tree:GateTreeV1,directory:string,skip:readonly string[]):string[]=>tree.entries(directory).flatMap(entry=>skip.includes(entry.name)?[]:entry.directory?walk(tree,under(directory,entry.name),skip):[under(directory,entry.name)]);

const shardOf=(path:string):string|undefined=>{
 const parts=path.split("/");
 for(const kind of ["🔌️plugins","🔨️modules"]){const at=parts.slice(0,-2).lastIndexOf(kind);if(at>=0)return INDEX+parts.slice(0,at+2).join("/")+".json";}
 return undefined;
};

const references=(value:unknown,found:Set<string>,names:Set<string>):void=>{
 if(Array.isArray(value))for(const row of value)references(row,found,names);
 else if(typeof value==="object"&&value!==null)for(const[key,row]of Object.entries(value)){if(key==="$ref"&&typeof row==="string"){if(!row.startsWith("#"))found.add(row.split("#")[0]!);}else references(row,found,names);}
 else if(typeof value==="string"&&value.endsWith(".json"))names.add(value);
};

/** 🧪️ What the macro libraries of this repository and literal file names make the compiler read beside `sources`: the table of a mutation, the authority projection, the mutation tree it lies in, the index shard of its plugin or module, the documents its schemas refer to and every data file a source names from its own or its package's folder. */
export function gateMacroInputsV1(sources:readonly string[],tree:GateTreeV1,packageOf:(path:string)=>string|undefined):GateSourceV1{
 const found=new Set<string>(),missing=new Set<string>(),trees=new Set<string>(),has=(path:string):boolean=>tree.text(path)!==undefined,want=(path:string):void=>{(has(path)?found:missing).add(path);};
 let derived=false;
 for(const source of sources){
  const text=tree.text(source);
  if(text===undefined)continue;
  const home=packageOf(source),parts=source.split("/");
  for(const match of text.matchAll(LITERAL))for(const base of [up(source),home])if(base!==undefined&&!match[1]!.startsWith("/")&&has(gatePathV1(base,match[1]!)))found.add(gatePathV1(base,match[1]!));
  if(!DERIVES.test(text.replace(/^\s*\/\/.*$/gmu,""))||TESTS.some(name=>parts.includes(name))||source.startsWith(DSL))continue;
  want(AUTHORITY);want("📋️build-owners.json");want("📋️project.json");
  const mutations=parts.lastIndexOf("🧬️mutations");
  if(mutations>=0)trees.add(parts.slice(0,mutations+1).join("/"));
  if(LEAF.test(text))want(under(parts.at(-2)==="🦠️mutation"&&mutations>=0?up(up(source)):up(source),"🔣️.json"));
  const shard=shardOf(source);
  if(shard)want(shard);
  derived=true;
 }
 if(derived)for(const path of walk(tree,INDEX.slice(0,-1),[]))found.add(path);
 const documents=[...trees].flatMap(base=>walk(tree,base,TESTS).map(path=>{found.add(path);return path;}).filter(path=>path.endsWith(".json"))),seen=new Set<string>();
 while(documents.length){
  const document=documents.pop()!;
  if(seen.has(document))continue;
  seen.add(document);
  let value:unknown;
  try{value=JSON.parse(tree.text(document)??"");}catch{continue;}
  const refs=new Set<string>(),names=new Set<string>(),shard=shardOf(document),ids=shard&&has(shard)?JSON.parse(tree.text(shard)!).documents as Record<string,string>:{};
  references(value,refs,names);
  for(const reference of refs){
   const target=ids[reference]??(/^\w+:/u.test(reference)?undefined:gatePathV1(up(document),reference));
   if(target===undefined)continue;
   want(target);
   if(has(target))documents.push(target);
  }
  for(const name of names){const target=gatePathV1(up(document),name);if(has(target)){found.add(target);documents.push(target);}}
 }
 return {files:[...found],missing:[...missing]};
}

/** 🪆️ Where the `#[path]` modules declared inside inline modules may lie: rustc resolves them below the folders of those modules, beside the file or below a folder of its name. */
export function inlinePathsV1(file:string,text:string):readonly string[]{
 const found:string[]=[],open:{name:string;depth:number}[]=[];
 let depth=0;
 for(const match of text.matchAll(/\/\/[^\n]*|"(?:\\.|[^"\\])*"|#\s*\[\s*path\s*=\s*"([^"\n]+)"\s*\]|\bmod\s+(?:r#)?([\p{L}\p{N}_]+)\s*\{|[{}]/gu)){
  if(match[1]!==undefined&&open.length){const folders=open.map(row=>row.name),stem=file.slice(file.lastIndexOf("/")+1,-3);for(const home of [up(file),under(up(file),stem)])found.push(gatePathV1(home,...folders,match[1]));}
  else if(match[2]!==undefined)open.push({name:match[2],depth:depth++});
  else if(match[0]==="{")depth++;
  else if(match[0]==="}"){depth--;if(open.at(-1)?.depth===depth)open.pop();}
 }
 return found;
}

/** 🎯️ Selects the source of a `cargo check` of the crates in `directories`, all of the workspace of `workspace`; `changed` are the paths the author wrote, so that what a new file mounts is followed too. */
export function gateSourceV1(root:string,tree:GateTreeV1,workspace:string,directories:readonly string[],changed:readonly string[]):GateSourceV1{
 const crates=gateCratesV1(tree),home=up(workspace),files=new Set<string>(),missing=new Set<string>(),has=(path:string):boolean=>tree.text(path)!==undefined,add=(path:string):void=>{if(has(path))files.add(path);};
 const closure=(start:readonly string[],tests:ReadonlySet<string>):Set<string>=>{
  const seen=new Set<string>(),todo=[...start];
  while(todo.length){
   const directory=todo.pop()!;
   if(seen.has(directory))continue;
   if(!crates.manifest(directory)){missing.add(under(directory,"Cargo.toml"));continue;}
   seen.add(directory);
   todo.push(...crates.needs(directory).flatMap(row=>row.directory===undefined||row.dev&&!tests.has(directory)?[]:[row.directory]));
  }
  return seen;
 };
 const patches=[home,""].flatMap(base=>(crates.manifest(base)?.patches??[]).map(path=>gatePathV1(base,path))),members=new Set(crates.members(home));
 const whole=closure([...directories,...patches],new Set()),light=closure([...members,...patches],members);
 for(const directory of new Set([...light,...whole])){
  add(under(directory,"Cargo.toml"));
  add(under(crates.workspaceOf(directory),"Cargo.toml"));
  for(const target of crates.targets(directory))add(target);
 }
 const sources=new Set<string>(),read=(path:string)=>tree.text(relative(root,path).split(sep).join("/"));
 const follow=(entry:string,manifest:string):void=>{
  if(!has(entry))return;
  sources.add(entry);
  const reached=reachedFilesV1(join(root,entry),read,100_000,resolve(root,manifest));
  if(reached===undefined){missing.add(entry+" (sources cannot be followed)");return;}
  for(const path of reached)sources.add(relative(root,path).split(sep).join("/"));
 };
 for(const directory of whole){
  for(const path of walk(tree,directory,SKIPPED))files.add(path);
  for(const target of crates.targets(directory))follow(target,directory);
 }
 for(const path of changed)if(path.endsWith(".rs")&&has(path)){
  const owner=[...whole].find(directory=>[...sources].some(source=>source===path)||path.startsWith(directory+"/")||crates.targets(directory).some(target=>path.startsWith(up(target)+"/")));
  if(owner!==undefined)follow(path,owner);
 }
 for(const path of [...sources].filter(found=>found.endsWith(".rs")))for(const nested of inlinePathsV1(path,tree.text(path)??""))if(!sources.has(nested)&&has(nested))follow(nested,whole.values().next().value??"");
 for(const path of sources)add(path);
 for(const directory of new Set([...sources].filter(path=>path.endsWith(".rs")).map(up)))for(const entry of tree.entries(directory))if(!entry.directory&&TABLES.test(entry.name))add(under(directory,entry.name));
 const roots=[...whole].sort((a,b)=>b.length-a.length),macros=gateMacroInputsV1([...sources].filter(path=>path.endsWith(".rs")),tree,path=>roots.find(directory=>path.startsWith(directory+"/")));
 for(const path of macros.files)files.add(path);
 for(const path of macros.missing)missing.add(path);
 for(const base of [home,""])for(const name of ["Cargo.toml","rust-toolchain.toml",".cargo/config.toml"])add(under(base,name));
 add(under(home,"Cargo.lock"));add("📋️build-owners.json");add("📋️project.json");
 return {files:[...files].sort(),missing:[...missing].sort()};
}

const listed=async(at:string,below:string=""):Promise<string[]>=>{
 const found:string[]=[];
 for(const entry of await readdir(join(at,below),{withFileTypes:true}).catch(()=>[])){
  const path=under(below,entry.name);
  if(entry.isDirectory())found.push(...await listed(at,path));else found.push(path);
 }
 return found;
};

/** 🪜️ Lays the selected files of the checkout below `destination`, the author's bytes (`over`, `null`: deleted) over them, and removes what is no longer selected. A copy keeps the times of its file and is left alone while size and time agree. */
export async function gateLaySourceV1(root:string,destination:string,files:readonly string[],over:ReadonlyMap<string,Uint8Array|null>,signal:AbortSignal,progress:(done:number,total:number)=>void=()=>{}):Promise<void>{
 const wanted=new Set(files.filter(path=>over.get(path)!==null));
 for(const[path,bytes]of over)if(bytes!==null)wanted.add(path);
 if(existsSync(destination))for(const path of await listed(destination))if(!wanted.has(path))await rm(join(destination,path),{force:true});
 const paths=[...wanted],folders=new Set(paths.map(path=>dirname(join(destination,path))));
 for(const folder of folders)await mkdir(folder,{recursive:true});
 let done=0;
 for(let at=0;at<paths.length;at+=16){
  signal.throwIfAborted();
  await Promise.all(paths.slice(at,at+16).map(async path=>{
   const target=join(destination,path),bytes=over.get(path);
   if(bytes){await rm(target,{force:true});await writeFile(target,bytes);return;}
   const facts=await stat(join(root,path)),held=statSync(target,{throwIfNoEntry:false});
   if(held&&held.size===facts.size&&Math.abs(held.mtimeMs-facts.mtimeMs)<1)return;
   await rm(target,{force:true});
   await copyFile(join(root,path),target,constants.COPYFILE_FICLONE);
   await utimes(target,facts.atime,facts.mtime);
  }));
  progress(done=Math.min(paths.length,at+16),paths.length);
 }
}

