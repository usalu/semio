/** 👷️ The short-lived process that reads workspace after workspace and leaves when its memory has grown past its limit, so that the memory goes back. It says one JSON line per workspace with every path the answer came from.
 * @see ../🔌️adapters/🟦️.ts */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {gateDiskTreeV1,type GateTreeV1} from "../../🧩️change-group/🚦️gate/🦀️crates/🟦️.ts";
import {lockReadingV1} from "../📖️reading/🟦️.ts";
import type {LockReadV1} from "../🟦️.ts";

export type LockJobV1=Readonly<{folders:readonly string[]}>;

/** 🧵️ A tree that keeps the manifests and notes every path asked for; lock files are read anew, so they do not pile up in memory. */
export function lockTracedTreeV1(root:string):GateTreeV1&Readonly<{reach:Set<string>}>{
 const disk=gateDiskTreeV1(root),held=new Map<string,string|undefined>(),reach=new Set<string>();
 return {
  reach,
  manifests:()=>disk.manifests(),
  entries(directory){reach.add(directory+"/");return disk.entries(directory);},
  text(path){
   if(path!=="Cargo.toml"&&!path.endsWith("/Cargo.toml")&&path!=="Cargo.lock"&&!path.endsWith("/Cargo.lock"))return disk.text(path);
   reach.add(path);
   if(held.has(path))return held.get(path);
   let text:string|undefined;
   try{text=readFileSync(join(root,path),"utf8");}catch{}
   if(path.endsWith("Cargo.toml"))held.set(path,text);
   return text;
  },
 };
}

/** ⚙️ Reads until the job is done or the process holds more than `recycleMiB`. */
export function lockWorkV1(root:string,job:LockJobV1,recycleMiB:number,say:(folder:string,answer:LockReadV1)=>void):void{
 const tree=lockTracedTreeV1(root);
 for(const folder of job.folders){
  tree.reach.clear();
  say(folder,{reading:lockReadingV1(tree,folder),reach:[...tree.reach]});
  if(process.memoryUsage.rss()>recycleMiB*1048576)return;
 }
}
