import {createHash,randomUUID} from "node:crypto";
import {copyFile,mkdir,readdir,readFile,rename,rm,stat,utimes,writeFile} from "node:fs/promises";
import {dirname,join,relative,resolve,sep} from "node:path";
import {validateJsonSchemaSubset} from "../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type InputProductV1=Readonly<{kind:string;owner:string;mode:"prototype"|"release";name:string}>;
/** 🧾️ Everything that shapes the bytes of one product: its input files relative to the source root and the named facts of its builder. */
export type InputManifestV1=Readonly<{version:1;product:InputProductV1;files:readonly Readonly<{path:string;sha256:string}>[];facts:readonly Readonly<{name:string;value:string}>[]}>;
/** 📬️ A stored product whose bytes were re-read and match, or why there is none: never built (`unknown`), an input differs (`changed`), or a stored file is not what was stored (`damaged`). */
export type InputLookupV1=Readonly<{hit:true;key:string;files:ReadonlyMap<string,string>;meta:Readonly<Record<string,unknown>>}|{hit:false;key:string;reason:"unknown"|"changed"|"damaged";name?:string}>;
type Entry=Readonly<{version:1;manifest:InputManifestV1;outputs:readonly Readonly<{name:string;sha256:string;bytes:number}>[];meta:Record<string,unknown>}>;

const KEPT=3,RECEIPT="receipt.json",OUTPUTS="files";
const AMBIENT=["rust-toolchain","rust-toolchain.toml",".cargo/config",".cargo/config.toml"];
const sha=(bytes:Uint8Array|string):string=>createHash("sha256").update(bytes).digest("hex");
const order=(left:string,right:string):number=>left<right?-1:left>right?1:0;
const read=async(path:string):Promise<Buffer|null>=>{try{return await readFile(path);}catch(error){if(["ENOENT","ENOTDIR","EISDIR"].includes((error as NodeJS.ErrnoException).code??""))return null;throw error;}};
const inside=(root:string,path:string):string|undefined=>{const local=relative(root,resolve(path)).split(sep).join("/");return local===""||local===".."||local.startsWith("../")||resolve(root,local)!==resolve(path)||local.startsWith(".cache/")?undefined:local;};

/** 🗄️ The store every cut and the live tree of one checkout share. */
export const inputStoreV1=(repositoryRoot:string):string=>join(repositoryRoot,".cache","f","inputs");

/** 🧾️ Builds the manifest of one build: the admitted sources below `root`, every `Cargo.toml` above them with the lock beside it, the toolchain and Cargo configuration files of the root, the `extra` files and the facts with the root written as `.`. */
export async function inputManifestV1(input:Readonly<{root:string;product:InputProductV1;sources:Iterable<Readonly<{path:string;digest:string}>>;extra?:readonly string[];locks?:readonly string[];facts:Readonly<Record<string,string>>}>):Promise<InputManifestV1>{
 const root=resolve(input.root),files=new Map<string,string>(),folders=new Set<string>([""]);
 for(const source of input.sources){
  const local=inside(root,source.path);
  if(local===undefined)continue;
  files.set(local,source.digest);
  for(let folder=dirname(local);folder!=="."&&!folders.has(folder);folder=dirname(folder))folders.add(folder);
 }
 const beside=[...[...folders].flatMap(folder=>(input.locks===undefined?["Cargo.toml","Cargo.lock"]:["Cargo.toml"]).map(name=>folder===""?name:`${folder}/${name}`)),...input.locks??[]];
 for(const local of [...beside,...AMBIENT,...(input.extra??[]).flatMap(path=>inside(root,path)??[])]){
  const bytes=await read(join(root,local));
  if(bytes!==null)files.set(local,sha(bytes));
 }
 const portable=(value:string):string=>value.split(root).join(".");
 return Object.freeze({version:1,product:input.product,files:[...files].sort(([a],[b])=>order(a,b)).map(([path,sha256])=>({path,sha256})),facts:Object.entries(input.facts).sort(([a],[b])=>order(a,b)).map(([name,value])=>({name,value:portable(value)}))});
}

/** 🔑️ The digest of a manifest. */
export function inputKeyV1(manifest:InputManifestV1):string{
 const errors=validateJsonSchemaSubset(schema.definitions.Manifest,manifest,schema);
 if(errors.length)throw Error("Closed input manifest required: "+errors.join("; "));
 const {kind,owner,mode,name}=manifest.product;
 return sha(JSON.stringify([manifest.version,kind,owner,mode,name,manifest.files.map(file=>[file.path,file.sha256]),manifest.facts.map(fact=>[fact.name,fact.value])]));
}

const shelf=(product:InputProductV1):string=>sha(JSON.stringify([product.kind,product.owner,product.mode,product.name])).slice(0,32);
const folderOf=(store:string,product:InputProductV1,key:string):string=>join(store,`${shelf(product)}-${key}`);
const used=(folder:string):Promise<void>=>utimes(folder,new Date(),new Date()).catch(()=>undefined);

async function entry(folder:string):Promise<Entry|undefined>{
 const bytes=await read(join(folder,RECEIPT));
 if(bytes===null)return undefined;
 try{const value=JSON.parse(bytes.toString()) as Entry;return validateJsonSchemaSubset(schema.definitions.Entry,value,schema).length?undefined:value;}catch{return undefined;}
}

async function newest(store:string,product:InputProductV1):Promise<readonly string[]>{
 const prefix=shelf(product)+"-";
 let names:string[];
 try{names=await readdir(store);}catch{return [];}
 const rows=await Promise.all(names.filter(name=>name.startsWith(prefix)&&/^[a-f0-9]{64}$/u.test(name.slice(prefix.length))).map(async name=>({key:name.slice(prefix.length),at:(await stat(join(store,name,RECEIPT)).catch(()=>undefined))?.mtimeMs??0})));
 return rows.sort((a,b)=>b.at-a.at).map(row=>row.key);
}

/** 📚️ The stored manifests of one product, newest first: a builder that learns its sources only by compiling re-reads these paths in its own root before it looks up. */
export async function inputManifestsV1(store:string,product:InputProductV1):Promise<readonly InputManifestV1[]>{
 const held=await Promise.all((await newest(store,product)).map(key=>entry(folderOf(store,product,key))));
 return held.flatMap(one=>one===undefined?[]:[one.manifest]);
}

/** 🔎️ The first input, in name order, that two manifests of one product do not share. */
export function inputDifferenceV1(before:InputManifestV1,after:InputManifestV1):string|undefined{
 const rows=(manifest:InputManifestV1):Map<string,string>=>new Map([...manifest.facts.map(fact=>["fact "+fact.name,fact.value] as const),...manifest.files.map(file=>[file.path,file.sha256] as const)]);
 const left=rows(before),right=rows(after);
 return [...new Set([...left.keys(),...right.keys()])].sort(order).find(name=>left.get(name)!==right.get(name));
}

/** 🔎️ Looks a product up by the digest of its inputs and re-reads every stored byte before calling it a hit. */
export async function lookupInputProductV1(store:string,manifest:InputManifestV1):Promise<InputLookupV1>{
 const key=inputKeyV1(manifest),names=await newest(store,manifest.product);
 if(!names.includes(key)){
  for(const name of names){const older=await entry(folderOf(store,manifest.product,name)),changed=older===undefined?undefined:inputDifferenceV1(older.manifest,manifest);if(changed!==undefined)return {hit:false,key,reason:"changed",name:changed};}
  return {hit:false,key,reason:"unknown"};
 }
 const folder=folderOf(store,manifest.product,key),held=await entry(folder);
 if(held===undefined||inputKeyV1(held.manifest)!==key)return {hit:false,key,reason:"damaged",name:RECEIPT};
 const files=new Map<string,string>();
 for(const output of held.outputs){
  const path=join(folder,OUTPUTS,output.name),bytes=inside(join(folder,OUTPUTS),path)===undefined?null:await read(path);
  if(bytes===null||bytes.length!==output.bytes||sha(bytes)!==output.sha256)return {hit:false,key,reason:"damaged",name:output.name};
  files.set(output.name,path);
 }
 await used(folder);
 return {hit:true,key,files,meta:held.meta};
}

/** 📤️ Stores a finished product under the digest of its inputs, whole or not at all, and keeps the newest three of the same product. */
export async function keepInputProductV1(store:string,manifest:InputManifestV1,files:ReadonlyMap<string,string>,meta:Readonly<Record<string,unknown>>):Promise<string>{
 const key=inputKeyV1(manifest),folder=folderOf(store,manifest.product,key),staging=join(store,"."+randomUUID());
 try{
  const outputs:{name:string;sha256:string;bytes:number}[]=[];
  for(const [name,source] of [...files].sort(([a],[b])=>order(a,b))){
   const target=join(staging,OUTPUTS,name);
   if(inside(join(staging,OUTPUTS),target)===undefined)throw Error("Product file name must stay inside the product: "+name);
   await mkdir(dirname(target),{recursive:true});await copyFile(source,target);
   const bytes=await readFile(target);
   outputs.push({name,sha256:sha(bytes),bytes:bytes.length});
  }
  const value:Entry={version:1,manifest,outputs,meta:{...meta}};
  const errors=validateJsonSchemaSubset(schema.definitions.Entry,value,schema);
  if(errors.length)throw Error("Closed input store entry required: "+errors.join("; "));
  await writeFile(join(staging,RECEIPT),JSON.stringify(value));
  await rm(folder,{recursive:true,force:true});
  await rename(staging,folder).catch(async error=>{if(await entry(folder)===undefined)throw error;});
 }finally{await rm(staging,{recursive:true,force:true});}
 for(const old of (await newest(store,manifest.product)).slice(KEPT))await rm(folderOf(store,manifest.product,old),{recursive:true,force:true});
 return key;
}
