import {mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {REMOTE_OPERATION_POLICY_V1 as policy,remoteOperationProblemV1,type RemoteProgressV1,type RemoteRunningV1} from "../📐️policy/🟦️.ts";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

/** 📋️ The folder of the requester-side records of running remote operations (`<machine state>/f/remote-operations/requests`). */
export const remoteRunningDirectoryV1=(root:string):string=>machinePathV1(root,".cache",...policy.registry.directory.split("/"),"requests");

/** 🏁️ Records one running remote operation for `repo fleet status` and updates its progress; `end` removes it. Atomic writes; a failing disk never fails the operation. */
export function openRemoteRunningV1(input:Readonly<{directory:string;nonce:string;operation:string;worker:string;pid?:number;now?:()=>number}>):Readonly<{progress(value:RemoteProgressV1):void;worker(name:string):void;end():void}>{
 const file=join(input.directory,`${input.nonce}.json`),started=(input.now??Date.now)();
 let record:RemoteRunningV1={version:1,nonce:input.nonce,operation:input.operation,worker:input.worker,startedAtMilliseconds:started,requesterPid:input.pid??process.pid,progress:null};
 const write=():void=>{try{mkdirSync(input.directory,{recursive:true});writeFileSync(file+".tmp",JSON.stringify(record));renameSync(file+".tmp",file);}catch{}};
 write();
 return Object.freeze({progress(value){record={...record,progress:value};write();},worker(name){record={...record,worker:name};write();},end(){try{rmSync(file,{force:true});}catch{}}});
}

/** 👀️ The running remote operations of this machine: valid records whose requester process is alive and younger than the policy age; the others are skipped (and their files removed when `prune`). */
export function readRemoteRunningV1(directory:string,options:Readonly<{now?:number;alive?:(pid:number)=>boolean;prune?:boolean}>={}):readonly RemoteRunningV1[]{
 const now=options.now??Date.now(),alive=options.alive??(pid=>{try{process.kill(pid,0);return true;}catch(error){return(error as NodeJS.ErrnoException).code==="EPERM";}}),rows:RemoteRunningV1[]=[];
 let names:string[]=[];
 try{names=readdirSync(directory).filter(name=>name.endsWith(".json"));}catch{return rows;}
 for(const name of names){
  let value:unknown;
  try{value=JSON.parse(readFileSync(join(directory,name),"utf8"));}catch{continue;}
  const good=remoteOperationProblemV1("Running",value)===undefined&&alive((value as RemoteRunningV1).requesterPid)&&now-(value as RemoteRunningV1).startedAtMilliseconds<policy.registry.maximumAgeSeconds*1000;
  if(good)rows.push(value as RemoteRunningV1);else if(options.prune===true)try{rmSync(join(directory,name),{force:true});}catch{}
 }
 return rows.sort((left,right)=>left.startedAtMilliseconds-right.startedAtMilliseconds);
}

/** 💬️ One line of `repo fleet status` for a running remote operation: worker, operation, age, progress. */
export function remoteRunningLineV1(language:"en"|"de",row:RemoteRunningV1,now:number):string{
 const minutes=Math.max(0,Math.round((now-row.startedAtMilliseconds)/60000)),progress=row.progress===null?"":` ${row.progress.done}${row.progress.total===null?"":"/"+row.progress.total}${row.progress.etaSeconds===null?"":(language==="en"?", eta ":", Rest ")+Math.ceil(row.progress.etaSeconds/60)+" min"}`;
 return `${row.worker}  ${row.operation}  ${minutes} min${progress}`;
}
