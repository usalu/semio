import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const trace=(event:string,...fields:unknown[])=>{console.log(Date.now(),event,...fields);};
const fetcher=globalThis.fetch;
globalThis.fetch=Object.assign(async(input:RequestInfo|URL,init?:RequestInit)=>{
 const watch=init?.method==="PUT"&&String(input).includes("/ac/");
 if(watch)trace("cache request",new URL(String(input)).port);
 try{const response=await fetcher(input,init);if(watch)trace("cache response",response.status);return response;}
 catch(error){if(watch)trace("cache error",String(error));throw error;}
},{preconnect:fetcher.preconnect});
const {RemoteExecutionSchedulerV1}=await import(pathToFileURL(join(root,"🌐️remote-execution/🗓️scheduler/🟦️.ts")).href);
const shutdown=RemoteExecutionSchedulerV1.prototype.shutdown,close=RemoteExecutionSchedulerV1.prototype.close;
RemoteExecutionSchedulerV1.prototype.shutdown=async function(){
 trace("shutdown",Reflect.get(this,"publishing").size);
 await shutdown.call(this);
 trace("drained",Reflect.get(this,"publishing").size);
};
RemoteExecutionSchedulerV1.prototype.close=function(){
 trace("close",Reflect.get(this,"publishing").size);
 close.call(this);
};
