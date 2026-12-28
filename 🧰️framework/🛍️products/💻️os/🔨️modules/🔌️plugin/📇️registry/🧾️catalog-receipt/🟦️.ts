import {createHash} from "node:crypto";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import type {RegistryCatalogInputView} from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import {withCatalogFileStagingV1,writeCatalogFileV1} from "../📦️catalog-file/🟦️.ts";

/** 🧾️ The file the generated catalog carries beside its projections: what the render read and which generator rendered it. */
export const CATALOG_RECEIPT_FILE="🧾️receipt.json";

/** 🔭️ One fact the render observed of the declared inputs: the operation, the workspace path and what it answered (a content digest, a kind, or the digest of the raw directory listing: names and node types). */
export type CatalogObservationV1=readonly ["kind"|"dir"|"text"|"bytes",string,string];

/** 🧾️ The content-keyed receipt of one generated catalog; it holds while every observed input still answers the same and the generator and the outputs are the ones that were hashed. */
export type CatalogReceiptV1=Readonly<{version:1;generator:string;outputs:string;inputs:readonly CatalogObservationV1[]}>;

/** 🧬️ The directories whose sources and data are the generator (the registry itself and the discovery it renders through) and the one taxonomy file it reads. */
export const CATALOG_GENERATOR_SOURCES_V1:readonly string[]=["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"];
/** 🪜️ Directories this shallow are always part of the receipt, so a new plugin or composition changes a recorded listing even where no manifest was read yet. */
const SHALLOW_DIRECTORY_DEPTH=4;
const SKIPPED=new Set(["🤖️generated","🧪️tests","node_modules",".🧾️store"]);
const digest=(bytes:Uint8Array|string):string=>createHash("sha256").update(bytes).digest("hex");

/** 📂️ The digest of the raw listing of one directory (every name with its node type, no filtering), `absent` when it does not exist; a readdir only, so replaying it costs no stat per entry. */
function directoryFact(absolute:string):string{
 try{return digest(readdirSync(absolute,{withFileTypes:true}).map(entry=>entry.name+"\0"+(entry.isDirectory()?"d":entry.isSymbolicLink()?"l":entry.isFile()?"f":"o")).sort().join("\n"));}catch{return "absent";}
}

/** 🔭️ Wraps an input view so that every answer it gives is recorded as an observation (first occurrence order, one row per operation and path): contents as digests, every listed directory as its raw listing digest, the listings of the directories that lead to a read file and of the shallow tree (a path added below an unread, deep directory is only seen by a full render), and the kind of a path only while no recorded listing covers its parent. */
export function recordingCatalogViewV1(inner:RegistryCatalogInputView,root:string):{view:RegistryCatalogInputView;observations:()=>readonly CatalogObservationV1[]}{
 const seen=new Map<string,CatalogObservationV1>();
 const note=(op:CatalogObservationV1[0],path:string,fact:string)=>{const key=op+"\0"+path;if(!seen.has(key))seen.set(key,[op,path,fact]);};
 const view:RegistryCatalogInputView={
  kind(path){const value=inner.kind(path);note("kind",path,String(value));return value;},
  entries(path){const value=inner.entries(path);note("dir",path,directoryFact(join(root,path)));return value;},
  readText(path){const value=inner.readText(path);note("text",path,digest(value));return value;},
  readBytes(path){const value=inner.readBytes(path);note("bytes",path,digest(value));return value;},
 };
 return {view,observations:()=>{
  const rows=[...seen.values()],contents=rows.filter(row=>row[0]==="text"||row[0]==="bytes").map(row=>row[1]),ancestors=new Set<string>([""]);
  for(const path of contents){const parts=path.split("/");for(let length=1;length<parts.length;length+=1)ancestors.add(parts.slice(0,length).join("/"));}
  const listed=new Set(rows.filter(row=>row[0]==="dir"&&(ancestors.has(row[1])||row[1].split("/").length<=SHALLOW_DIRECTORY_DEPTH)).map(row=>row[1]));
  return rows.filter(row=>row[0]==="dir"?listed.has(row[1]):row[0]==="kind"?!listed.has(row[1].includes("/")?row[1].slice(0,row[1].lastIndexOf("/")):""):true);
 }};
}

/** 🔎️ The current answer to one recorded observation, `unreadable` when the view cannot answer it. */
function observationAnswer(op:CatalogObservationV1[0],path:string,view:RegistryCatalogInputView,root:string):string{
 try{return op==="dir"?directoryFact(join(root,path)):op==="kind"?String(view.kind(path)):op==="text"?digest(view.readText(path)):digest(view.readBytes(path));}catch{return "unreadable";}
}

/** ✅️ Whether every observation of the receipt still has the same answer under `root`, contents and kinds read through `view`. */
export function catalogReceiptHoldsV1(receipt:CatalogReceiptV1,view:RegistryCatalogInputView,root:string):boolean{
 return receipt.inputs.every(([op,path,fact])=>{const actual=observationAnswer(op,path,view,root);return actual!=="unreadable"&&actual===fact;});
}

/** 🔏️ The digest of everything one render of the catalog depends on: the generator, the publication sources (`sources`, workspace paths) and the current answer to every observed input. Changing any one of them changes the digest, so it is the cache input of the generating target. */
export function catalogInputsDigestV1(root:string,observations:readonly CatalogObservationV1[],view:RegistryCatalogInputView,sources:readonly string[]):string{
 const hash=createHash("sha256").update(catalogGeneratorDigestV1(root)+"\0");
 for(const path of [...sources].sort()){let bytes:Uint8Array|string="absent";try{bytes=readFileSync(join(root,path));}catch{}hash.update("source\0"+path+"\0"+digest(bytes)+"\0");}
 for(const [op,path] of observations)hash.update(op+"\0"+path+"\0"+observationAnswer(op,path,view,root)+"\0");
 return hash.digest("hex");
}

/** 📖️ The receipt of the catalog at `outDir` when it was written by the present generator, `undefined` otherwise. */
export function readCatalogReceiptV1(root:string,outDir:string):CatalogReceiptV1|undefined{
 try{const receipt=JSON.parse(readFileSync(join(outDir,CATALOG_RECEIPT_FILE),"utf8")) as CatalogReceiptV1;return receipt.version===1&&Array.isArray(receipt.inputs)&&receipt.generator===catalogGeneratorDigestV1(root)?receipt:undefined;}catch{return undefined;}
}

/** 🧬️ The digest of the generator: path and content of every source and data file of {@link CATALOG_GENERATOR_SOURCES_V1}, tests and generated trees left out. */
export function catalogGeneratorDigestV1(root:string):string{
 const hash=createHash("sha256");
 const visit=(relative:string):void=>{
  const absolute=join(root,relative);
  let entries:import("node:fs").Dirent[]|undefined;
  try{entries=readdirSync(absolute,{withFileTypes:true});}catch{entries=undefined;}
  if(entries===undefined){if(existsSync(absolute))hash.update(relative+"\0").update(readFileSync(absolute)).update("\0");return;}
  for(const entry of entries.sort((a,b)=>a.name<b.name?-1:1)){
   if(SKIPPED.has(entry.name))continue;
   if(entry.isDirectory())visit(relative+"/"+entry.name);
   else if(/\.(ts|mjs|json)$/u.test(entry.name))hash.update(relative+"/"+entry.name+"\0").update(readFileSync(join(absolute,entry.name))).update("\0");
  }
 };
 for(const source of CATALOG_GENERATOR_SOURCES_V1)visit(source);
 return hash.digest("hex");
}

/** 📦️ The digest of the published outputs (every file but the receipt, by path and content), so a hand-edited or truncated output is never current. */
export function catalogOutputsDigestV1(outDir:string):string{
 const hash=createHash("sha256");
 const visit=(directory:string,prefix:string):void=>{
  for(const entry of readdirSync(directory,{withFileTypes:true}).sort((a,b)=>a.name<b.name?-1:1)){
   const path=prefix+entry.name;
   if(entry.isDirectory())visit(join(directory,entry.name),path+"/");
   else if(path!==CATALOG_RECEIPT_FILE)hash.update(path+"\0").update(readFileSync(join(directory,entry.name))).update("\0");
  }
 };
 if(existsSync(outDir))visit(outDir,"");
 return hash.digest("hex");
}

/** ✍️ Writes the receipt of a freshly published catalog beside its outputs. */
export function writeCatalogReceiptV1(root:string,outDir:string,inputs:readonly CatalogObservationV1[]):void{
 const receipt:CatalogReceiptV1={version:1,generator:catalogGeneratorDigestV1(root),outputs:catalogOutputsDigestV1(outDir),inputs};
 withCatalogFileStagingV1(outDir,staging=>writeCatalogFileV1(join(outDir,CATALOG_RECEIPT_FILE),JSON.stringify(receipt)+"\n",staging,"receipt"));
}

/** 🔁️ Whether the catalog at `outDir` is current: a receipt exists, the generator and the outputs hash as recorded and every observed input still answers the same. A hash comparison and a replay of the observed reads, no render. */
export function catalogReceiptCurrentV1(root:string,outDir:string,view:RegistryCatalogInputView):boolean{
 const receipt=readCatalogReceiptV1(root,outDir);
 return receipt!==undefined&&receipt.outputs===catalogOutputsDigestV1(outDir)&&catalogReceiptHoldsV1(receipt,view,root);
}

/** 📦️ Validates the original receipt against the caller's complete observed output bytes. */
export function catalogObservedReceiptCurrentV1(root:string,text:string,outputs:readonly Readonly<{path:string;bytes:Uint8Array}>[],view:RegistryCatalogInputView):boolean{
 try{
  const receipt=JSON.parse(text) as CatalogReceiptV1;
  if(receipt.version!==1||!Array.isArray(receipt.inputs)||receipt.generator!==catalogGeneratorDigestV1(root))return false;
  const hash=createHash("sha256"),seen=new Set<string>();
  for(const row of outputs){if(!row.path||row.path===CATALOG_RECEIPT_FILE||seen.has(row.path))return false;seen.add(row.path);hash.update(row.path+"\0").update(row.bytes).update("\0");}
  return receipt.outputs===hash.digest("hex")&&catalogReceiptHoldsV1(receipt,view,root);
 }catch{return false;}
}
