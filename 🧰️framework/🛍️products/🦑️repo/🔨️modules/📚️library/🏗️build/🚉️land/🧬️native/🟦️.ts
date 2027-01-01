/** 🧬️ Which files of a landing are built into the native `repo` program: the module folders of the closure manifest and its path dependencies (as the reinstall flight reads them), the declared extra folders, and what the Rust sources of those crates include.
 * @see ../../⌨️command/🛂️admission/🔁️reinstall/✈️flight/🦀️.rs `closure` @see ../🧾️unlisted/🟦️.ts `landRustReadsV1` */
import {readdirSync} from "node:fs";
import {join,posix} from "node:path";
import {bindCatalogV1,textV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import reinstall from "../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
import {landRustReadsV1} from "../🧾️unlisted/🟦️.ts";
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** 📜️ The lists of the reinstall policy this reads. */
export type LandNativeRulesV1=Readonly<{closureManifest:string;closureExtra:readonly string[];closureMaximumManifestBytes:number}>;

const PACKAGES="📦️packages",MANIFEST="Cargo.toml",UNBUILT=new Set(["target","node_modules",".cache","🗑️generated","🧪️tests"]);
const CATALOG=bindCatalogV1("land-native",texts);
const below=(path:string,folder:string):boolean=>path===folder||path.startsWith(folder+"/");

/** 🧩️ The crates of the closure: the manifest folder of each and the module folder above its `📦️packages`, found by following every `path = "…"` line that names a folder with a manifest. */
export function landNativeCratesV1(read:(path:string)=>string|undefined,rules:LandNativeRulesV1=reinstall):readonly Readonly<{crate:string;scope:string}>[]{
 const found:{crate:string;scope:string}[]=[],seen=new Set<string>(),pending=[posix.dirname(rules.closureManifest)],cache=new Map<string,string|undefined>();
 const manifest=(path:string):string|undefined=>{if(!cache.has(path))cache.set(path,read(path));return cache.get(path);};
 while(pending.length>0){
  const crate=pending.pop()!;
  if(seen.has(crate))continue;
  seen.add(crate);
  const body=manifest(posix.join(crate,MANIFEST));
  if(body===undefined||Buffer.byteLength(body,"utf8")>rules.closureMaximumManifestBytes)continue;
  const parts=crate.split("/"),at=parts.indexOf(PACKAGES);
  found.push({crate,scope:at<0?crate:parts.slice(0,at).join("/")});
  for(const line of body.split("\n")){
   const path=/path = "([^"]*)"/u.exec(line)?.[1];
   if(path!==undefined&&manifest(posix.join(crate,path,MANIFEST))!==undefined)pending.push(posix.join(crate,path));
  }
 }
 return found;
}

/** 🌳️ Visits each closure directory once while retaining explicitly selected ignored roots. */
export function landNativeWalkSourcesV1(scopes:readonly string[],list:(folder:string)=>readonly Readonly<{name:string;directory:boolean}>[]):ReadonlySet<string>{
 const seen=new Set<string>(),sources=new Set<string>();const walk=(folder:string):void=>{if(seen.has(folder))return;seen.add(folder);let rows;try{rows=list(folder);}catch{return;}for(const row of rows)if(row.directory){if(!UNBUILT.has(row.name))walk(folder+"/"+row.name);}else if(row.name.endsWith(".rs"))sources.add(folder+"/"+row.name);};for(const scope of scopes)walk(scope);return sources;
}

/** 🏗️ The paths among `changed` that are built into the native program, sorted. `read` answers a path as it will be after the landing; test folders are never built. */
export function landNativeBuiltV1(root:string,changed:readonly string[],read:(path:string)=>string|undefined,rules:LandNativeRulesV1=reinstall):readonly string[]{
 const candidates=changed.filter(path=>!path.split("/").includes("🧪️tests"));
 if(candidates.length===0)return [];
 const crates=landNativeCratesV1(read,rules),built=new Set<string>();
 const owner=(path:string)=>crates.filter(row=>below(path,row.scope)).sort((left,right)=>right.scope.length-left.scope.length)[0];
 for(const path of candidates)if(owner(path)!==undefined&&(path.endsWith(".rs")||posix.basename(path)===MANIFEST)||rules.closureExtra.some(folder=>below(path,folder))&&!path.endsWith(".md"))built.add(path);
 const open=candidates.filter(path=>!built.has(path));
 if(open.length>0){
  const sources=new Set<string>(candidates.filter(path=>path.endsWith(".rs")&&owner(path)!==undefined));
  for(const path of landNativeWalkSourcesV1(crates.map(row=>row.scope),folder=>readdirSync(join(root,folder),{withFileTypes:true}).map(row=>({name:row.name,directory:row.isDirectory()}))))sources.add(path);
  for(const file of sources){
   const text=read(file);
   if(text===undefined)continue;
   for(const input of landRustReadsV1(root,file,text,owner(file)!.crate).inputs)for(const path of open)if(input.endsWith("/**")?below(path,input.slice(0,-3)):path===input)built.add(path);
  }
 }
 return Object.freeze([...built].sort());
}

/** 🗣️ Reports the native source scan boundaries. */
export const landNativePhaseV1=(language:"en"|"de",phase:"scan-start"|"scan-done",stage:string):string=>textV1(CATALOG.catalog,phase,language,{stage});

/** 🗣️ The warning of a landing that outdates the installed `repo`, or nothing. */
export function landNativeNoticeV1(language:"en"|"de",built:readonly string[],shown=5):string|undefined{
 return built.length===0?undefined:textV1(CATALOG.catalog,"stale",language,{count:built.length,files:built.slice(0,shown).join(", ")+(built.length>shown?" +"+(built.length-shown):"")});
}

/** 🌳️ A path as it will be: the bytes the landing writes, nothing for a path it deletes, else the live file. */
export const landNativeViewV1=(root:string,entries:readonly Readonly<{path:string;op:"write"|"delete"}>[],bytes:ReadonlyMap<string,Uint8Array>):((path:string)=>string|undefined)=>{
 const staged=new Map(entries.map(entry=>[entry.path,entry.op]));
 return path=>{
  if(staged.get(path)==="delete")return undefined;
  const written=bytes.get(path);
  if(written!==undefined)return Buffer.from(written).toString("utf8");
  try{return landLiveTextV1(join(root,path));}catch{return undefined;}
 };
};
