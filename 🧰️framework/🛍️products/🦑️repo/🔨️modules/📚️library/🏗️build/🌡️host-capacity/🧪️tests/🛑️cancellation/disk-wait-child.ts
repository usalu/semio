import {writeFileSync} from "node:fs";
import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
const directory=process.env.SEMIO_DISK_WAIT_FIXTURE!,mode=process.env.SEMIO_DISK_WAIT_MODE!;
const waitForDisk=(signal:AbortSignal):Promise<void>=>{
 if(mode==="error")return Promise.reject(Object.assign(new Error("fixture disk I/O"),{code:"EIO"}));
 return new Promise((_resolve,reject)=>{signal.addEventListener("abort",()=>reject(new Error("cancelled disk wait")),{once:true});writeFileSync(directory+"/ready","ready");});
};
try{const result=await runCapacityCommandV1(["run","--memory=64","--",process.execPath,"--version"],{directory,environment:process.env,write:()=>undefined,waitForDisk,onChildStart:()=>writeFileSync(directory+"/started","started")});console.log(JSON.stringify({result}));}
catch(error){console.log(JSON.stringify({result:(error as NodeJS.ErrnoException).code}));}
