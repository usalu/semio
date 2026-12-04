import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,readFileSync,readdirSync,readlinkSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {canonicalKeyV1} from "../../🕸️graph/🕰️generations/🧮️fact-codec/🟨️.mjs";
import {compareUtf8V1 as bytes} from "../../🧂️text-bytes/🟨️.mjs";
import {snapshotLinkFingerprintV1} from "../🧮️digest/📁️files/🔗️link/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};

const rules=policy;
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const place=(root:string,path:string):string=>join(root,...path.split("/"));
function hashOf(root:string,path:string):string|null{
 const file=place(root,path);
 try{
  const status=lstatSync(file);
  if(status.isSymbolicLink())return snapshotLinkFingerprintV1(root,readlinkSync(file));
  return status.isFile()?createHash("sha256").update(readFileSync(file)).digest("hex"):null;
 }catch{return null;}
}

/** 📜️ The immutable input manifest of one build: the digest of the cut it started from, the hash of every file it may read (`null` = absent), the lock files, the toolchain identity and the effective flags. It is captured once at start and never changes; its key is the SHA-256 of its canonical text. */
export type InputManifestV1=Readonly<{version:1;sources:string;files:Readonly<Record<string,string|null>>;lockfiles:Readonly<Record<string,string|null>>;generated:string;toolchain:string;flags:string}>;

/** 🔑️ Where a finished result belongs: `current` when the manifest still applies to the live tree, `keep` when it must stay under its manifest key. */
export type ManifestPublishV1=Readonly<{publish:"current"|"keep";key:string;changed:readonly string[]}>;
export type ManifestSelectionV1=(path:string)=>boolean;
export interface ManifestMembershipV1{readonly source:string;readonly paths:Iterable<string>}

/** 🔑️ Canonical text of a manifest: keys in UTF-8 byte order at every level. */
export function manifestTextV1(manifest:InputManifestV1):string{
 return canonicalKeyV1(manifest,Infinity);
}

/** 🔑️ The content address of a manifest. */
export const manifestKeyV1=(manifest:InputManifestV1):string=>sha(manifestTextV1(manifest));

/** 📸️ Captures a manifest from the hashes of the cut (path to hash), the paths the build may read (all of the cut when none), the generated-inputs digest, the toolchain identity and the flags. Lock files are taken from the cut by name. */
export function manifestCaptureV1(request:Readonly<{sources:string;cut:ReadonlyMap<string,string|null>;used?:readonly string[];generated?:string;toolchain:string;flags:readonly string[]}>,limits=rules):InputManifestV1{
 const paths=request.used!==undefined&&request.used.length?new Set(request.used):request.cut.keys(),files:Record<string,string|null>=Object.create(null),lockfiles:Record<string,string|null>=Object.create(null);
 for(const path of paths)files[path]=request.cut.get(path)??null;
 for(const [path,hash] of request.cut)if(limits.lockfiles.includes(path.split("/").pop()!))lockfiles[path]=hash;
 return {version:1,sources:request.sources,files,lockfiles,generated:request.generated??"",toolchain:request.toolchain,flags:request.flags.join("\u0000")};
}

/** ⚖️ Whether a manifest still applies: every file it names (and every lock file) has the same hash on the live tree now; `changed` lists the paths that moved. A path the build itself wrote back (adopted) counts as unchanged while live holds that content. */
export function manifestAppliesV1(manifest:InputManifestV1,live:(path:string)=>string|null,adopted:ReadonlyMap<string,string>=new Map()):ManifestPublishV1{
 return evaluate(manifest,live,adopted,manifestKeyV1(manifest));
}

function evaluate(manifest:InputManifestV1,live:(path:string)=>string|null,adopted:ReadonlyMap<string,string>,key:string,selection?:ManifestSelectionV1,check:()=>void=()=>{},membership?:ManifestMembershipV1):ManifestPublishV1{
 const changed:string[]=[];
 const same=(path:string,hash:string|null)=>{check();const now=live(path);return now===hash||adopted.get(path)===now&&now!==null;};
 for(const [path,hash] of Object.entries(manifest.files))if((selection===undefined||selection(path)||Object.hasOwn(manifest.lockfiles,path))&&!same(path,hash))changed.push(path);
 for(const [path,hash] of Object.entries(manifest.lockfiles))if(!Object.hasOwn(manifest.files,path)&&!same(path,hash))changed.push(path);
 if(membership){
  if(membership.source!==manifest.sources)throw Error("Original input manifest membership required");
  for(const path of membership.paths){check();if((selection===undefined||selection(path))&&!Object.hasOwn(manifest.files,path)&&!Object.hasOwn(manifest.lockfiles,path))changed.push(path);}
 }
 check();
 changed.sort(bytes);
 return {publish:changed.length?"keep":"current",key,changed};
}

/** 💾️ Writes the manifest atomically (a rename of a hidden sibling) and returns its key. */
export function manifestWriteV1(file:string,manifest:InputManifestV1):string{
 mkdirSync(dirname(file),{recursive:true});
 const hidden=join(dirname(file),"."+process.pid+"."+Date.now()+".tmp");
 const text=manifestTextV1(manifest);
 try{writeFileSync(hidden,text);renameSync(hidden,file);}finally{rmSync(hidden,{force:true});}
 return sha(text);
}

/** 📖️ Reads a manifest, nothing when the file is missing or not a version 1 manifest. */
export function manifestReadV1(file:string):InputManifestV1|undefined{
 try{const value=JSON.parse(readFileSync(file,"utf8")) as InputManifestV1;return value.version===1&&typeof value.files==="object"&&typeof value.sources==="string"?value:undefined;}catch{return undefined;}
}

/** 🚪️ The environment a build child carries: where its manifest lives and its key. */
export function manifestEnvironmentV1(file:string,key:string,limits=rules):Readonly<Record<string,string>>{
 return {[limits.environment.file]:file,[limits.environment.key]:key};
}

/** 🛂️ The gate every publish and cache store calls with the environment of the build that made the result: no manifest in the environment (a build outside the snapshot policy) claims nothing and publishes; a manifest that no longer applies keeps the result under its key. Live hashes are read from the live root named by the environment. */
export function manifestGateV1(environment:Readonly<Record<string,string|undefined>>,limits=rules,live?:(path:string)=>string|null):ManifestPublishV1|undefined{
 return retainManifestGateV1(environment,limits,live)?.();
}

/** 🧷️ Retains the exact admitted manifest so one publisher can recheck its sources immediately before commit. */
export function retainManifestGateV1(environment:Readonly<Record<string,string|undefined>>,limits=rules,live?:(path:string)=>string|null):((selection?:ManifestSelectionV1,check?:()=>void,membership?:ManifestMembershipV1)=>ManifestPublishV1)|undefined{
 const file=environment[limits.environment.file],root=environment[limits.environment.liveRoot];
 const expected=environment[limits.environment.key];
 if(file===undefined&&expected===undefined)return undefined;
 const manifest=file===undefined?undefined:manifestReadV1(file);
 if(!manifest||!expected||manifestKeyV1(manifest)!==expected)throw Error("Input manifest does not match the admitted key / Eingabemanifest stimmt nicht mit dem zugelassenen Schlüssel überein");
 const read=live??(root===undefined?undefined:(path:string)=>hashOf(root,path));
 if(!read)throw Error("Live root required to verify input manifest / Arbeitsverzeichnis zur Prüfung des Eingabemanifests erforderlich");
 return (selection,check,membership)=>{
  const linked=selection&&(Object.values(manifest.lockfiles).some(hash=>hash?.startsWith("link:"))||Object.entries(manifest.files).some(([path,hash])=>hash?.startsWith("link:")&&selection(path)));
  const scope=linked?undefined:selection;
  return evaluate(manifest,read,new Map(),expected,scope,check,membership);
 };
}

/** 🗄️ Keeps a result that must not become current under its manifest key: `<base>/manifests/<key>/<name>`; the oldest keys beyond the declared count are dropped. Returns the directory. */
export function manifestKeepV1(base:string,key:string,name:string,body:string,limits=rules):string{
 const directory=join(base,limits.directory,key);
 mkdirSync(directory,{recursive:true});writeFileSync(join(directory,name),body);
 const all=readdirSync(join(base,limits.directory)).map(entry=>({entry,at:statSync(join(base,limits.directory,entry)).mtimeMs})).sort((a,b)=>b.at-a.at);
 for(const row of all.slice(limits.keep))rmSync(join(base,limits.directory,row.entry),{recursive:true,force:true});
 return directory;
}
