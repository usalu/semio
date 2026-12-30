import {readFileSync,lstatSync,mkdirSync,readdirSync,rmSync,statSync} from "node:fs";
import {join} from "node:path";
import type {CheckoutTestOverlayPortV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landOverlayBaseV1} from "../🏠️overlay-base/🟦️.ts";
import {snapshotRetireBaseV1} from "../../📸️snapshot/🪨️lane-store/🟦️.ts";
import {landBuildOverlayV1,landOverlayRootV1} from "../🪟️overlay/🟦️.ts";
import {cleanRemoteRootsV1,remoteOverlayClaimV1,remoteOverlayMarkV1,remoteOverlayUnmarkV1} from "../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {stagedDiskDigestV1,stagedTextDriftV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧾️text/🟦️.ts";

/** 👷️ The overlay port of a worker: builds the overlay of the delta on this checkout (`landBuildOverlayV1`, the same one a local check builds) below the overlay base, one folder per request, and sweeps the folders of earlier requests older than an hour. The policy is read per request, so one the schema refuses fails that request and not the start of the worker. */
export function landWorkerOverlayV1(root:string,environment:NodeJS.ProcessEnv,policy:()=>LandPolicyV1=readLandPolicyV1,now:()=>number=Date.now):CheckoutTestOverlayPortV1{
 return async request=>{
  const limits=policy();
  const base=landOverlayBaseV1(root,environment);
  mkdirSync(base,{recursive:true});
  const aged:string[]=[];for(const name of readdirSync(base))if(name.startsWith("w-"))try{if(now()-statSync(join(base,name)).mtimeMs>3600000)aged.push(name);}catch{}
  await cleanRemoteRootsV1({base,checkout:root,stores:[],names:aged});
  const bytes=new Map<string,Uint8Array>();
  for(const row of request.entries)if(row.op==="write"){if(row.after===undefined)throw refuseBuildV1("failed","land.write-without-digest",{path:String(row.path)});bytes.set(row.path,await request.read(row.after));}
  const changeset:LandChangesetV1={stage:{version:1,id:"remote",lane:"remote",title:"",bases:Object.fromEntries(request.entries.map(row=>[row.path,row.base??null])),deletes:request.entries.filter(row=>row.op==="delete").map(row=>row.path)},entries:request.entries.map(row=>({path:row.path,op:row.op,base:row.base??null,after:row.after??null,area:"remote"})),bytes};
  const directory=landOverlayRootV1(base,"w-"+request.nonce.slice(0,12));
  const name=directory.slice(base.length+1),release=await remoteOverlayClaimV1(base,name);if(release===undefined)throw Error("remote-overlay-busy: "+name);
  if(lstatSync(directory,{throwIfNoEntry:false})!==undefined){release();throw Error("remote-overlay-exists: "+name);}
  let marked=false;
  try{
   remoteOverlayMarkV1(directory);marked=true;
   await landBuildOverlayV1(root,directory,changeset,{},limits);
   const onDisk=(path:string):Uint8Array|undefined=>{try{return readFileSync(join(directory,path));}catch{return undefined;}},drift=stagedTextDriftV1(request.entries,onDisk);
   if(drift!==undefined)throw Error("staged-text-differs: "+drift);
   let disposed=false;
   return {directory,text:()=>stagedDiskDigestV1(request.entries,onDisk),dispose:()=>{if(disposed)return;disposed=true;try{rmSync(directory,{recursive:true,force:true});}catch(error){release();throw error;}void snapshotRetireBaseV1(directory,environment).then(retired=>{if(retired)remoteOverlayUnmarkV1(directory);}).catch(()=>{}).finally(release);}};
  }catch(error){try{if(marked){rmSync(directory,{recursive:true,force:true});remoteOverlayUnmarkV1(directory);}}finally{release();}throw error;}
 };
}
