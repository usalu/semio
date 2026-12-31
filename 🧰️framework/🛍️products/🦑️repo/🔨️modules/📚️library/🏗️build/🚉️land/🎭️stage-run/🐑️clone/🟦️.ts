import {gitQuietEnvironmentV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🌿️git/🔕️monitor/🟦️.ts";
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {lstatSync,type Stats} from "node:fs";
import {rm} from "node:fs/promises";
import {dirname,join} from "node:path";
import {copyTreeV1,TreeCopyStoppedV1,type TreeCopyOptionsV1} from "../../../../../../../../🔨️modules/📁️filesystem/🐜️tree-copy/🟦️.ts";
import {treeCopyTraceV1} from "../../../🧺️tree-copy-log/🟦️.ts";
import {landLiveBytesV1} from "../../📖️live-read/🟦️.ts";
import {stageBreatheV1,type StageSyncPaceV1} from "../🔁️change-sync/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🐑️ Lays the folder, file or link `source` at the absent path `target` copy-on-write; false when this host cannot, refuses or the run is cancelled, and then nothing is at `target`. */
export type CloneTreeV1=(source:string,target:string,signal?:AbortSignal)=>boolean|Promise<boolean>;

/** 🐑️ The clone port of this host: on macOS every file is a clone of its own, laid in paced portions by {@link copyTreeV1} (a folder is never one `clonefile` call, which holds up every other write of the volume), modification times, modes and links are kept, no link is followed; no clone elsewhere. A cancelled copy leaves its unfinished folder to the next sweep, a failed one removes it.
 * @see ../../../../../../../../🔨️modules/📁️filesystem/🐜️tree-copy/🟦️.ts */
export const cloneTreeV1=async(source:string,target:string,signal?:AbortSignal,options:TreeCopyOptionsV1={trace:treeCopyTraceV1()}):Promise<boolean>=>{
 if(process.platform!=="darwin"||lstatSync(target,{throwIfNoEntry:false})!==undefined)return false;
 try{await copyTreeV1(source,target,{...options,...signal?{signal}:{}});return true;}
 catch(error){
  if(!signal?.aborted&&error instanceof TreeCopyStoppedV1&&error.unfinished!==undefined)await rm(error.unfinished,{recursive:true,force:true}).catch(()=>{});
  return false;
 }
};

/** 🐑️ The declared policy of the clone (`./🧬️schema/🔣️.json`). */
export const STAGE_CLONE_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
/** 📇️ One `git ls-files` listing of a checkout; undefined when git fails or exceeds `listingMilliseconds`. */
export type StageCloneListV1=(root:string,args:readonly string[],signal?:AbortSignal)=>Promise<readonly string[]|undefined>;

const git:StageCloneListV1=(root,args,signal)=>new Promise(done=>{
 const child=spawn("git",["--no-optional-locks","-C",root,"ls-files","-z",...args],{env:gitQuietEnvironmentV1(process.env),stdio:["ignore","pipe","ignore"],windowsHide:true,timeout:STAGE_CLONE_POLICY_V1.listingMilliseconds,...signal?{signal}:{}}),chunks:Buffer[]=[];
 child.stdout.on("data",(chunk:Buffer)=>chunks.push(chunk));
 child.on("error",()=>done(undefined));
 child.on("close",status=>done(status===0?Buffer.concat(chunks).toString("utf8").split("\0").filter(Boolean):undefined));
});

/** 🗺️ What the git index says of the checkout: its tracked paths, below `folders` the places a clone must go around (the ignored folders, the folders named in `names` beside a `package.json` or `Cargo.toml`, and `omitted`), and in `walked` the folders whose ignored ones git did not list in time, which are not cloned at all. Undefined when git cannot list the index. */
export async function stageCloneIndexV1(root:string,folders:readonly string[],names:readonly string[],omitted:readonly string[],signal?:AbortSignal,list:StageCloneListV1=git):Promise<Readonly<{tracked:readonly string[];places:readonly string[];walked:readonly string[]}>|undefined>{
 const present=folders.filter(folder=>lstatSync(join(root,folder),{throwIfNoEntry:false})!==undefined),tracked=await list(root,[],signal);
 if(tracked===undefined)return undefined;
 const places=new Set<string>(omitted),walked:string[]=[];
 for(const folder of present){
  const ignored=await list(root,["--others","--ignored","--exclude-standard","--directory","--",folder],signal);
  if(ignored===undefined)walked.push(folder);
  else for(const path of ignored)if(path.endsWith("/"))places.add(path.slice(0,-1));
 }
 const packages=new Set(tracked.filter(path=>/(^|\/)(package\.json|Cargo\.toml)$/u.test(path)&&present.includes(path.split("/")[0]!)).map(path=>dirname(path)));
 for(const folder of packages)for(const name of names)if(lstatSync(join(root,folder,name),{throwIfNoEntry:false})?.isDirectory())places.add(folder+"/"+name);
 return Object.freeze({tracked,places:Object.freeze([...places]),walked:Object.freeze(walked)});
}

/** 🧳️ The stray folders a clone brought along as copies: beside every folder of a tracked file below `folders`, a real folder of the overlay named in `strays`. */
export async function stageCloneStraysV1(overlay:string,tracked:readonly string[],folders:readonly string[],skipped:(path:string)=>boolean,pace:StageSyncPaceV1,fail:()=>Error,signal?:AbortSignal,strays:readonly string[]=STAGE_CLONE_POLICY_V1.strays):Promise<readonly string[]>{
 const beside=new Set<string>(),found:string[]=[];
 for(const path of tracked){
  const parts=path.split("/");
  if(!folders.includes(parts[0]!))continue;
  for(let index=parts.length-1;index>0;index--){const folder=parts.slice(0,index).join("/");if(beside.has(folder))break;beside.add(folder);}
 }
 for(const folder of beside){
  if(signal?.aborted)throw fail();
  await stageBreatheV1(pace,"folders");
  if(skipped(folder))continue;
  for(const name of strays)if(probe(join(overlay,folder,name))?.isDirectory()&&!skipped(folder+"/"+name))found.push(folder+"/"+name);
 }
 return found.sort();
}

/** 🧭️ Answers whether the folder `relative` holds no place to go around, at it or below it, so it may be cloned whole. */
export function stageCloneWholeV1(places:readonly string[]):(relative:string)=>boolean{
 const blocked=new Set<string>();
 for(const place of places){const parts=place.split("/");for(let index=1;index<=parts.length;index++)blocked.add(parts.slice(0,index).join("/"));}
 return relative=>!blocked.has(relative);
}

const probe=(path:string):Stats|undefined=>{try{return lstatSync(path);}catch{return undefined;}};
const digest=(path:string):string=>createHash("sha256").update(landLiveBytesV1(path)).digest("hex");

/** ⚖️ The proof of a first build: every tracked path the live tree has is in the overlay as a file of the same size, and every `sampleEvery`-th of them and every path in `named` has the same SHA-256; `skipped` paths and paths the live tree changed after `since` are not judged. Returns what differs. */
export async function stageCloneProofV1(root:string,overlay:string,tracked:readonly string[],named:readonly string[],skipped:(path:string)=>boolean,since:number,pace:StageSyncPaceV1,fail:()=>Error,signal?:AbortSignal,sampleEvery:number=STAGE_CLONE_POLICY_V1.sampleEvery):Promise<readonly string[]>{
 const differing:string[]=[],exact=new Set(named);
 let at=0;
 for(const path of new Set([...tracked,...named])){
  if(signal?.aborted)throw fail();
  await stageBreatheV1(pace,"files");
  if(skipped(path))continue;
  const live=probe(join(root,path));
  if(live===undefined||!live.isFile()||live.ctimeMs>=since)continue;
  const held=probe(join(overlay,path));
  if(held===undefined||!held.isFile()||held.size!==live.size||(exact.has(path)||at++%sampleEvery===0)&&digest(join(overlay,path))!==digest(join(root,path)))differing.push(path);
 }
 return differing;
}
