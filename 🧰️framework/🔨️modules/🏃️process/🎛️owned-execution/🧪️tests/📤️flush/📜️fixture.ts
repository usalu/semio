import {runOwnedCommand} from "../../🟦️.ts";

const mode=process.argv[2],controller=new AbortController(),write=process.stdout.write;
let entered=false;
process.stdout.write=function(this:typeof process.stdout,chunk:unknown,...args:unknown[]){
 if(chunk===""&&typeof args[0]==="function"&&!entered){
  entered=true;
  if(mode==="cancel"){setTimeout(()=>controller.abort(),0);return true;}
  if(mode==="flush-error"||mode==="child-error"){queueMicrotask(()=>(args[0] as (error:Error)=>void)(new Error("flush-refused")));return true;}
 }
 return Reflect.apply(write,this,[chunk,...args]);
} as typeof process.stdout.write;
let result="completed";
try{await runOwnedCommand(process.execPath,["-e",mode==="child-error"?"process.exit(7)":""],process.cwd(),"flush-fixture",0,{signal:controller.signal,stdout:"ignore"});}
catch(error){result=String(error).includes("cancelled")?"cancelled":String(error).includes("failed (7)")?"child-error":String(error).includes("flush-refused")?"flush-error":String(error);}
finally{process.stdout.write=write;}
console.log(JSON.stringify({entered,result}));
