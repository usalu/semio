import { createHash } from "node:crypto";
import { lstat } from "node:fs/promises";
import { isAbsolute,join,resolve } from "node:path";
import { MODULE_EXTENSION_ROUTE,MODULE_PLUGIN_ROUTE } from "../../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { browserCoreName,gzipCoreSuffix,isCompressedBrowserCore } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts";
import { visitArtifactBytesV1 } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import type { LocalSiteBrowserCoreV1 } from "../../../../🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts";
import { measurePackedCore } from "../../🏷️release/🟦️.ts";

export type NativeCoreObservationV1=LocalSiteBrowserCoreV1;
type CoreContent=Readonly<{path:string;bytes:number;sha256:string}>;
type HeldViteCores=Readonly<{root:string;files:readonly string[];fileBytes:Readonly<Record<string,number>>;fileDigests:Readonly<Record<string,string>>}>;
const routes={plugin:MODULE_PLUGIN_ROUTE.slice(1),extension:MODULE_EXTENSION_ROUTE.slice(1)};
const segment=(value:string)=>value.length>0&&value===value.normalize("NFC")&&!/[/\\\u0000-\u001f\u007f:]/u.test(value)&&value!=="."&&value!=="..";
const sha256=(value:string)=>/^[a-f0-9]{64}$/u.test(value);

async function parentIdentity(root:string,path:string){
 const ids:string[]=[];
 let directory=root;
 for(const member of ["",...path.split("/").slice(0,-1)]){
  directory=join(directory,member);
  const info=await lstat(directory,{bigint:true});
  if(!info.isDirectory()||info.isSymbolicLink())throw Error("Invalid Vite core directory: "+path);
  ids.push(`${info.dev}:${info.ino}`);
 }
 return ids.join("/");
}

/** 🧬️ Binds each held component core to one physical Vite output and returns its decoded evidence for release staging. */
export async function verifyNativeViteCoresV1(vite:HeldViteCores,cores:readonly NativeCoreObservationV1[],signal?:AbortSignal):Promise<readonly CoreContent[]>{
 signal?.throwIfAborted();
 if(!isAbsolute(vite.root)||resolve(vite.root)!==vite.root)throw Error("Canonical Vite output required");
 const files=new Set(vite.files);
 if(files.size!==vite.files.length)throw Error("Duplicate Vite file");
 const owners=new Map<string,string>(),prefixes=new Set<string>(),expected=new Map<string,NativeCoreObservationV1>();
 for(const core of cores){
  if((core.role!=="plugin"&&core.role!=="extension")||!segment(core.pluginId)||!segment(core.directory)||!segment(core.file)||!browserCoreName.test(core.file)||!Number.isSafeInteger(core.bytes)||core.bytes<8||!sha256(core.sha256))throw Error("Invalid held Vite core");
  const owner=core.role+"/"+core.pluginId, previous=owners.get(core.directory);
  if(previous!==undefined&&previous!==owner)throw Error("Ambiguous Vite core owner: "+core.directory);
  owners.set(core.directory,owner);
  for(const route of Object.values(routes))prefixes.add(route+"/"+core.directory+"/");
  const raw=routes[core.role]+"/"+core.directory+"/"+core.file;
  const candidates=[raw,raw+gzipCoreSuffix].filter(path=>files.has(path));
  const path=candidates[0];
  if(candidates.length!==1||path===undefined||expected.has(path))throw Error("Vite core coverage differs: "+core.file);
  expected.set(path,core);
 }
 for(const path of files){
  if((browserCoreName.test(path)||isCompressedBrowserCore(path))&&!expected.has(path)&&prefixes.has(path.slice(0,path.lastIndexOf("/")+1)))throw Error("Unexpected Vite core: "+path);
 }
 const content:CoreContent[]=[];
 for(const path of [...expected.keys()].sort()){
  const core=expected.get(path)!;
  const bytes=vite.fileBytes[path],digest=vite.fileDigests[path],absolute=join(vite.root,...path.split("/"));
  if(!Object.hasOwn(vite.fileBytes,path)||!Object.hasOwn(vite.fileDigests,path)||typeof bytes!=="number"||!Number.isSafeInteger(bytes)||bytes<1||typeof digest!=="string"||!sha256(digest))throw Error("Vite core receipt is incomplete: "+path);
  const parent=await parentIdentity(vite.root,path);
  if(isCompressedBrowserCore(path)){
   const packed=await measurePackedCore(absolute,signal,core);
   if(packed.file.bytes!==bytes||packed.file.sha256!==digest)throw Error("Vite compressed core differs from its receipt: "+path);
  }else{
   if(bytes!==core.bytes||digest!==core.sha256)throw Error("Vite core receipt differs from the held core: "+path);
   const hash=createHash("sha256");
   await visitArtifactBytesV1(absolute,size=>{if(size!==bytes)throw Error("Vite core length differs: "+path);},chunk=>{hash.update(chunk);},signal);
   if(hash.digest("hex")!==digest)throw Error("Vite core bytes differ: "+path);
  }
  if(await parentIdentity(vite.root,path)!==parent)throw Error("Vite core directory changed: "+path);
  content.push(Object.freeze({path,bytes:core.bytes,sha256:core.sha256}));
 }
 return Object.freeze(content);
}
