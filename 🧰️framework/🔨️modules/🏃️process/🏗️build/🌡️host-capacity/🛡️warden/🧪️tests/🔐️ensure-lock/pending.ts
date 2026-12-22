import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {ensureHostWardenV1,hostWardenDirectoryV1} from "../../🔁️loop/🟦️.ts";

export function exercisePendingWarden(directory:string,steps:readonly Readonly<{settle?:number;call?:boolean;lock?:boolean;throw?:boolean}>[]){
 const folder=hostWardenDirectoryV1(directory),at=100000;
 mkdirSync(folder,{recursive:true});
 const children:(()=>void)[]=[];
 return steps.map((step,index)=>{
  if(step.settle!==undefined)children[step.settle-1]?.();
  if(step.lock)writeFileSync(join(folder,"lock.json"),JSON.stringify({pid:process.pid,start:""}));
  if(!step.call)return {forks:children.length};
  const {reason}=ensureHostWardenV1({directory,code:"same",nowMs:at+index,spawn:(_program,_args,_log,settled)=>{
   children.push(settled);
   if(step.throw)throw Error("spawn failed");
  }});
  return {reason,forks:children.length};
 });
}
