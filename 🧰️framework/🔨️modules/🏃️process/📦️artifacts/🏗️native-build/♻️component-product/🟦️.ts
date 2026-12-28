import {createHash} from "node:crypto";
import {lstat,readdir,readFile,stat} from "node:fs/promises";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {inputManifestV1,inputManifestsV1,keepInputProductV1,lookupInputProductV1,type InputManifestV1,type InputProductV1} from "../../♻️input-store/🟦️.ts";
import {cargoProvenanceMerkleRootV1,cargoProvenanceRowsDigestV1} from "../🧾️receipt/🟦️.ts";
import type {ComponentProvenanceV1} from "../🧩️component-pass/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const COMPONENT_PRODUCT_POLICY_V1=schema.definitions.Policy.const;
/** 🧩️ One linked component of one Cargo selection, described by everything known before compiling it: `units` are the identities of its unit graph closure, so another selection shares the component exactly when it resolves the same units and features. */
export type ComponentBuildV1=Readonly<{package:string;manifest:string;target:string;profile:string;mode:"prototype"|"release";toolchain:string;units:readonly string[];environment:Readonly<Record<string,string|undefined>>}>;
/** 📜️ One build script run of a package inside the checkout: the package folder and the output directory Cargo gave the script. */
export type ComponentScriptV1=Readonly<{package:string;directory:string;outDirectory:string}>;
/** 📂️ What the build scripts of a component scan: whole folders, single files and missing paths, or the packages of which nothing can be told. */
export type ComponentScansV1=Readonly<{folders:readonly string[];files:readonly string[];absent:readonly string[];undetermined:readonly string[]}>;
/** 📬️ A finished component with the provenance of the compilation that produced it, or the first input that rules every stored one out. */
export type ComponentProductLookupV1=Readonly<{hit:true;key:string;wasm:string;provenance:ComponentProvenanceV1}|{hit:false;reason:"unknown"|"changed"|"damaged";name?:string}>;
export type ComponentProductKeptV1=Readonly<{kept:true;key:string}|{kept:false;reason:"unscanned"|"moved";name:string}>;

const {listing,tree,absent}=COMPONENT_PRODUCT_POLICY_V1.facts;
const sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const order=(left:string,right:string):number=>left<right?-1:left>right?1:0;
const missing=(error:unknown):boolean=>["ENOENT","ENOTDIR","EISDIR"].includes((error as NodeJS.ErrnoException).code??"");
const digestOf=async(path:string):Promise<string|null>=>{try{return sha(await readFile(path));}catch(error){if(missing(error))return null;throw error;}};
const exists=async(path:string):Promise<boolean>=>{try{await lstat(path);return true;}catch(error){if(missing(error))return false;throw error;}};
const decoded=(value:string):string=>value.replace(/(?:%[0-9A-Fa-f]{2})+/gu,part=>{try{return decodeURIComponent(part);}catch{return part;}});
const local=(root:string,path:string):string|undefined=>{const part=relative(root,path).split(sep).join("/");return part===".."||part.startsWith("../")||isAbsolute(part)?undefined:part;};
const counted=(name:string):boolean=>!COMPONENT_PRODUCT_POLICY_V1.ignored.includes(name);

async function names(folder:string):Promise<string[]|null>{
 try{return (await readdir(folder,{withFileTypes:true})).filter(entry=>counted(entry.name)).map(entry=>entry.isDirectory()?entry.name+"/":entry.name).sort(order);}catch(error){if(missing(error))return null;throw error;}
}

async function walk(folder:string,prefix=""):Promise<string[]>{
 const found:string[]=[];
 for(const name of await names(join(folder,prefix))??[])if(name.endsWith("/"))found.push(prefix+name,...await walk(folder,prefix+name));else found.push(prefix+name);
 return found.sort(order);
}

const productOf=(build:ComponentBuildV1):InputProductV1=>({kind:COMPONENT_PRODUCT_POLICY_V1.kind,owner:build.package,mode:build.mode,name:`${build.target}/${build.profile}/${build.package}`});

function factsOf(root:string,build:ComponentBuildV1):Record<string,string>{
 const shaping=Object.entries(build.environment).filter((row):row is [string,string]=>row[1]!==undefined&&COMPONENT_PRODUCT_POLICY_V1.environment.some(pattern=>new RegExp(pattern,"u").test(row[0]))).sort(([a],[b])=>order(a,b));
 return {schema:String(COMPONENT_PRODUCT_POLICY_V1.version),manifest:resolve(root,build.manifest),target:build.target,profile:build.profile,toolchain:build.toolchain,units:sha(Buffer.from(build.units.map(unit=>decoded(unit).split(root).join(".")).sort(order).join("\n"))),environment:JSON.stringify(shaping)};
}

/** 🔒️ The one lock file a build of `manifest` reads: that of its workspace, named by the package or found as the nearest `[workspace]` at or above it. */
async function workspaceLockOf(root:string,manifest:string):Promise<string>{
 const path=resolve(root,manifest),read=async(file:string):Promise<string>=>{try{return await readFile(file,"utf8");}catch(error){if(missing(error))return "";throw error;}},named=(await read(path)).match(/^workspace\s*=\s*"([^"]*)"/mu)?.[1];
 let folder=named===undefined?dirname(path):resolve(dirname(path),named);
 while(named===undefined&&!/^\[workspace[\].]/mu.test(await read(join(folder,"Cargo.toml")))&&folder!==resolve(root)&&dirname(folder)!==folder)folder=dirname(folder);
 return local(root,join(folder,"Cargo.lock"))??"Cargo.lock";
}

async function manifestOf(root:string,build:ComponentBuildV1,files:Iterable<string>,folders:Iterable<string>,trees:Iterable<string>,gone:Iterable<string>):Promise<InputManifestV1>{
 const facts=factsOf(root,build),paths=new Set(files),lock=await workspaceLockOf(root,build.manifest);
 for(const folder of folders)facts[listing+folder]=JSON.stringify(await names(join(root,folder)));
 for(const folder of trees){const rows=await walk(join(root,folder));facts[tree+folder]=JSON.stringify(rows);for(const row of rows)if(!row.endsWith("/"))paths.add(folder===""?row:`${folder}/${row}`);}
 for(const path of gone)facts[absent+path]=String(await exists(join(root,path)));
 const sources:{path:string;digest:string}[]=[];
 for(const part of paths){const path=join(root,part),digest=await digestOf(path);if(digest!==null)sources.push({path,digest});}
 return inputManifestV1({root,product:productOf(build),sources,facts,locks:[lock]});
}

const factNames=(manifest:InputManifestV1,prefix:string):string[]=>manifest.facts.filter(fact=>fact.name.startsWith(prefix)).map(fact=>fact.name.slice(prefix.length));

/** 📂️ Reads what each build script told Cargo to watch. A script that names nothing is watched by its whole package folder; one whose record or package folder cannot be read is undetermined.
 * @see https://doc.rust-lang.org/cargo/reference/build-scripts.html#rerun-if-changed */
export async function componentScansV1(root:string,scripts:readonly ComponentScriptV1[]):Promise<ComponentScansV1>{
 const folders=new Set<string>(),files=new Set<string>(),gone=new Set<string>(),undetermined=new Set<string>();
 for(const script of scripts){
  const directory=local(root,script.directory);
  if(directory===undefined)continue;
  let output:string|undefined;
  for(const record of COMPONENT_PRODUCT_POLICY_V1.scriptOutputs)try{output=await readFile(join(dirname(script.outDirectory),record),"utf8");break;}catch(error){if(!missing(error))throw error;}
  if(output===undefined){undetermined.add(script.package);continue;}
  const watched=[...output.matchAll(/^cargo::?rerun-if-changed=(.+?)\r?$/gmu)].map(match=>resolve(script.directory,match[1]!));
  for(const path of watched.length?watched:[script.directory]){
   const part=local(root,path);
   if(part===undefined)continue;
   try{(await stat(path)).isDirectory()?folders.add(part):files.add(part);}catch(error){if(!missing(error))throw error;if(watched.length)gone.add(part);else undetermined.add(script.package);}
  }
 }
 const sorted=(set:Set<string>):string[]=>[...set].sort(order);
 return {folders:sorted(folders),files:sorted(files),absent:sorted(gone),undetermined:sorted(undetermined)};
}

function provenanceOf(meta:Readonly<Record<string,unknown>>,manifest:InputManifestV1):ComponentProvenanceV1|undefined{
 if(validateJsonSchemaSubset(schema.definitions.Meta,meta,schema).length)return undefined;
 const provenance=meta.provenance as ComponentProvenanceV1,files=new Map(manifest.files.map(file=>[file.path,file.sha256]));
 if(provenance.sources.some(([path,digest])=>digest!==null&&files.get(path!)!==digest))return undefined;
 return cargoProvenanceMerkleRootV1(provenance.leaves)===provenance.root&&cargoProvenanceRowsDigestV1(provenance.sources)===provenance.sourceTreeDigest?provenance:undefined;
}

/** 🔎️ Reads in `root` every file and folder an earlier build of this component read, and returns the stored one whose inputs are all still the same.
 * @see ../../♻️input-store/🟦️.ts */
export async function lookupComponentProductV1(store:string,root:string,build:ComponentBuildV1,signal?:AbortSignal):Promise<ComponentProductLookupV1>{
 let miss:ComponentProductLookupV1|undefined;
 for(const earlier of await inputManifestsV1(store,productOf(build))){
  signal?.throwIfAborted();
  const manifest=await manifestOf(root,build,earlier.files.map(file=>file.path),factNames(earlier,listing),factNames(earlier,tree),factNames(earlier,absent)),found=await lookupInputProductV1(store,manifest);
  if(!found.hit){miss??={hit:false,reason:found.reason,...found.name===undefined?{}:{name:found.name}};continue;}
  const provenance=provenanceOf(found.meta,manifest),wasm=found.files.get(COMPONENT_PRODUCT_POLICY_V1.wasm);
  if(provenance===undefined||wasm===undefined){miss??={hit:false,reason:"damaged",name:"provenance"};continue;}
  return {hit:true,key:found.key,wasm,provenance};
 }
 return miss??{hit:false,reason:"unknown"};
}

/** 📤️ Stores a component that passed all its stages, unless a build script cannot be accounted for or a source in `root` no longer is what the compiler read. */
export async function keepComponentProductV1(store:string,root:string,build:ComponentBuildV1,wasm:string,provenance:ComponentProvenanceV1,scans:ComponentScansV1):Promise<ComponentProductKeptV1>{
 if(scans.undetermined.length)return {kept:false,reason:"unscanned",name:scans.undetermined.join(", ")};
 const files=new Set<string>(scans.files),folders=new Set<string>(),gone=new Set<string>(scans.absent);
 for(const [path,digest] of provenance.sources){
  if(digest===null){if(await exists(join(root,path!)))return {kept:false,reason:"moved",name:path!};gone.add(path!);continue;}
  if(await digestOf(join(root,path!))!==digest)return {kept:false,reason:"moved",name:path!};
  files.add(path!);
  const folder=dirname(path!);
  if(folder!=="."&&!COMPONENT_PRODUCT_POLICY_V1.declarations.includes(path!.slice(folder.length+1)))folders.add(folder);
 }
 return {kept:true,key:await keepInputProductV1(store,await manifestOf(root,build,files,folders,scans.folders,gone),new Map([[COMPONENT_PRODUCT_POLICY_V1.wasm,wasm]]),{provenance})};
}

/** 🗣️ One report line for a lookup or a refusal to store. */
export function describeComponentProductV1(language:"en"|"de",component:string,result:ComponentProductLookupV1|ComponentProductKeptV1):string{
 const messages=schema.definitions.Messages.const,message="hit" in result?messages[result.hit?"hit":result.reason]:messages[result.kept?"kept":result.reason];
 const name="key" in result?result.key.slice(0,12):result.name??"";
 return `[component-product] ${component}: ${message[language].replace("{name}",name)}`;
}
