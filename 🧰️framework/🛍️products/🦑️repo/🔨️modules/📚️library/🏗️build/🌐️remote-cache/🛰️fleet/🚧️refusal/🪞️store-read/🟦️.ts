import {spawn} from "node:child_process";
import {existsSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};

/** 📐️ How long a compile waits for the store and how long the store then counts as closed. */
export const STORE_READ_POLICY_V1=policy;

const READER=`const {readFileSync,writeFileSync,renameSync}=require("node:fs");const {out,paths}=JSON.parse(process.env.SEMIO_STORE_READ);writeFileSync(out+".part",JSON.stringify(paths.map(path=>{try{return readFileSync(path,"utf8");}catch{return null;}})));renameSync(out+".part",out);`;

let sequence=0;

/** 🪞️ Reads files of the shared store from a process of its own: this process never opens one, so a volume that stops answering can hold neither it nor its end. A missing file is `null`. `undefined` means the store did not answer in time or counts as closed since it did not: the caller goes on with what this machine knows.
 * @see ./🧪️tests/🟦️.ts */
export function readStoreFilesV1(root:string,paths:readonly string[],limits:typeof policy=policy,now:()=>number=Date.now):readonly (string|null)[]|undefined{
 const closed=machinePathV1(root,".cache","f","remote-cache-client","store-closed.json");
 try{const at=(JSON.parse(readFileSync(closed,"utf8")) as {atMs?:unknown}).atMs;if(typeof at==="number"&&at<=now()&&now()-at<limits.closedMilliseconds)return undefined;}catch{}
 const out=`${closed}.${process.pid}.${sequence++}`;
 try{
  mkdirSync(dirname(closed),{recursive:true});
  const child=spawn(process.execPath,["-e",READER],{detached:true,stdio:"ignore",windowsHide:true,env:{...process.env,SEMIO_STORE_READ:JSON.stringify({out,paths})}});
  child.on("error",()=>undefined);
  child.unref();
  const started=Date.now(),sleeper=new Int32Array(new SharedArrayBuffer(4));
  while(!existsSync(out)){
   if(Date.now()-started>=limits.deadlineMilliseconds){child.kill("SIGKILL");writeFileSync(closed,JSON.stringify({atMs:now()}));return undefined;}
   Atomics.wait(sleeper,0,0,2);
  }
  const texts=JSON.parse(readFileSync(out,"utf8")) as (string|null)[];
  rmSync(out,{force:true});
  return texts;
 }catch{return undefined;}
}
