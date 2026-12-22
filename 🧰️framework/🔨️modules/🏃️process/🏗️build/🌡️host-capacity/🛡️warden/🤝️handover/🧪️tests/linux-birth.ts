import {awaitWardenSuccessorV1} from "../🟦️.ts";

export async function linuxBirthHandoverResult(row:{initial?:string;atArm?:string;sequence:readonly string[]}):Promise<boolean>{
 const code="0123456789abcdef",owner={pid:10,start:"held"},lock={...owner},proof={startMs:150,bootAtMs:100,exiting:false};
 let now=10,index=-1,arming=false;
 const read=(state:string)=>{
  switch(state){
   case "gone":case "unknown":return state;
   case "exiting":return {...proof,exiting:true};
   case "reused":return {...proof,startMs:151};
   case "rebooted":return {...proof,bootAtMs:101};
   default:return proof;
  }
 };
 const observed=()=>index<0?arming?row.atArm??"live":row.initial??"live":row.sequence[index]??"unknown";
 const result=await awaitWardenSuccessorV1(JSON.stringify({parent:owner.pid,start:owner.start,code,deadline:500}),500,{
  pid:20,now:()=>now,parent:()=>owner.pid,startOf:()=>owner.start,source:()=>code,
  birth:()=>read(observed()),lock:()=>observed()==="gone"?undefined:lock,
  waitArm:async ready=>{arming=true;return {...ready,kind:"warden-release-v1"};},
  sendArmed:()=>true,sleep:async()=>{index++;now++;},
 },new AbortController().signal);
 return result===code;
}
