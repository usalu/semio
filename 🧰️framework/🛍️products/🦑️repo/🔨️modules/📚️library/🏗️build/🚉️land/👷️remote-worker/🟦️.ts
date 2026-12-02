import {mkdirSync,readdirSync,rmSync,statSync} from "node:fs";
import {join} from "node:path";
import type {CheckoutTestOverlayPortV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";
import {landOverlayBaseV1,readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {snapshotRetireBaseV1} from "../../📸️snapshot/🟦️.ts";
import {landBuildOverlayV1,landOverlayRootV1} from "../🪟️overlay/🟦️.ts";

/** 👷️ The overlay port of a worker: builds the overlay of the delta on this checkout (`landBuildOverlayV1`, the same one a local check builds) below the overlay base, one folder per request, and sweeps the folders of earlier requests older than an hour. */
export function landWorkerOverlayV1(root:string,environment:NodeJS.ProcessEnv,limits:LandPolicyV1=readLandPolicyV1(),now:()=>number=Date.now):CheckoutTestOverlayPortV1{
 return async request=>{
  const base=landOverlayBaseV1(root,environment,limits);
  mkdirSync(base,{recursive:true});
  for(const name of readdirSync(base))if(name.startsWith("w-"))try{if(now()-statSync(join(base,name)).mtimeMs>3600000)rmSync(join(base,name),{recursive:true,force:true});}catch{}
  const bytes=new Map<string,Uint8Array>();
  for(const row of request.entries)if(row.op==="write"){if(row.after===undefined)throw Error("write without digest: "+row.path);bytes.set(row.path,await request.read(row.after));}
  const changeset:LandChangesetV1={stage:{version:1,id:"remote",lane:"remote",title:"",bases:Object.fromEntries(request.entries.map(row=>[row.path,row.base??null])),deletes:request.entries.filter(row=>row.op==="delete").map(row=>row.path)},entries:request.entries.map(row=>({path:row.path,op:row.op,base:row.base??null,after:row.after??null,area:"remote"})),bytes};
  const directory=landOverlayRootV1(base,"w-"+request.nonce.slice(0,12));
  await landBuildOverlayV1(root,directory,changeset,{},limits);
  return {directory,dispose:()=>{rmSync(directory,{recursive:true,force:true});void snapshotRetireBaseV1(directory,environment).catch(()=>false);}};
 };
}
