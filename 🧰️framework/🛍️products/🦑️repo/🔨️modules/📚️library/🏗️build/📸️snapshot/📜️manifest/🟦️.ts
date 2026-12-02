import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import policy from "./🔣️.json" with {type:"json"};

const rules=policy;
const bytes=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const hashOf=(file:string):string|null=>{try{return createHash("sha256").update(readFileSync(file)).digest("hex");}catch{return null;}};
const place=(root:string,path:string):string=>join(root,...path.split("/"));

/** 📜️ The immutable input manifest of one build: the digest of the cut it started from, the hash of every file it may read (`null` = absent), the lock files, the toolchain identity and the effective flags. It is captured once at start and never changes; its key is the SHA-256 of its canonical text. */
export type InputManifestV1=Readonly<{version:1;sources:string;files:Readonly<Record<string,string|null>>;lockfiles:Readonly<Record<string,string>>;generated:string;toolchain:string;flags:string}>;

/** 🔑️ Where a finished result belongs: `current` when the manifest still applies to the live tree, `keep` when it must stay under its manifest key. */
export type ManifestPublishV1=Readonly<{publish:"current"|"keep";key:string;changed:readonly string[]}>;

/** 🔑️ Canonical text of a manifest: keys in UTF-8 byte order at every level. */
export function manifestTextV1(manifest:InputManifestV1):string{
 const sorted=(row:Readonly<Record<string,unknown>>):Record<string,unknown>=>Object.fromEntries(Object.keys(row).sort(bytes).map(key=>[key,row[key]]));
 return JSON.stringify(sorted({...manifest,files:sorted(manifest.files),lockfiles:sorted(manifest.lockfiles)}));
}

/** 🔑️ The content address of a manifest. */
export const manifestKeyV1=(manifest:InputManifestV1):string=>sha(manifestTextV1(manifest));

/** 📸️ Captures a manifest from the hashes of the cut (path to hash), the paths the build may read (all of the cut when none), the generated-inputs digest, the toolchain identity and the flags. Lock files are taken from the cut by name. */
export function manifestCaptureV1(request:Readonly<{sources:string;cut:ReadonlyMap<string,string>;used?:readonly string[];generated?:string;toolchain:string;flags:readonly string[]}>,limits=rules):InputManifestV1{
 const paths=request.used!==undefined&&request.used.length?[...new Set(request.used)]:[...request.cut.keys()],files:Record<string,string|null>={},lockfiles:Record<string,string>={};
 for(const path of paths)files[path]=request.cut.get(path)??null;
 for(const [path,hash] of request.cut)if(limits.lockfiles.includes(path.split("/").pop()!))lockfiles[path]=hash;
 return {version:1,sources:request.sources,files,lockfiles,generated:request.generated??"",toolchain:request.toolchain,flags:request.flags.join("\u0000")};
}

/** ⚖️ Whether a manifest still applies: every file it names (and every lock file) has the same hash on the live tree now; `changed` lists the paths that moved. A path the build itself wrote back (adopted) counts as unchanged while live holds that content. */
export function manifestAppliesV1(manifest:InputManifestV1,live:(path:string)=>string|null,adopted:ReadonlyMap<string,string>=new Map()):ManifestPublishV1{
 const changed:string[]=[];
 const same=(path:string,hash:string|null)=>{const now=live(path);return now===hash||adopted.get(path)===now&&now!==null;};
 for(const [path,hash] of Object.entries(manifest.files))if(!same(path,hash))changed.push(path);
 for(const [path,hash] of Object.entries(manifest.lockfiles))if(!(path in manifest.files)&&!same(path,hash))changed.push(path);
 changed.sort(bytes);
 return {publish:changed.length?"keep":"current",key:manifestKeyV1(manifest),changed};
}

/** 💾️ Writes the manifest atomically (a rename of a hidden sibling) and returns its key. */
export function manifestWriteV1(file:string,manifest:InputManifestV1):string{
 mkdirSync(dirname(file),{recursive:true});
 const hidden=join(dirname(file),"."+process.pid+"."+Date.now()+".tmp");
 writeFileSync(hidden,manifestTextV1(manifest));renameSync(hidden,file);
 return manifestKeyV1(manifest);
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
 const file=environment[limits.environment.file],root=environment[limits.environment.liveRoot];
 if(file===undefined)return undefined;
 const manifest=manifestReadV1(file);
 if(manifest===undefined)return undefined;
 const read=live??(root===undefined?undefined:(path:string)=>hashOf(place(root,path)));
 if(read===undefined)return undefined;
 return manifestAppliesV1(manifest,read);
}

/** 🗄️ Keeps a result that must not become current under its manifest key: `<base>/manifests/<key>/<name>`; the oldest keys beyond the declared count are dropped. Returns the directory. */
export function manifestKeepV1(base:string,key:string,name:string,body:string,limits=rules):string{
 const directory=join(base,limits.directory,key);
 mkdirSync(directory,{recursive:true});writeFileSync(join(directory,name),body);
 const all=readdirSync(join(base,limits.directory)).map(entry=>({entry,at:statSync(join(base,limits.directory,entry)).mtimeMs})).sort((a,b)=>b.at-a.at);
 for(const row of all.slice(limits.keep))rmSync(join(base,limits.directory,row.entry),{recursive:true,force:true});
 return directory;
}
