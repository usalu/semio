import {join} from "node:path";
import {pathToFileURL} from "node:url";

const fetcher=globalThis.fetch;
const trace=(event:string,...fields:unknown[])=>{console.log(Date.now(),event,...fields);};
const wrapped=Object.assign(async(input:RequestInfo|URL,init?:RequestInit)=>{
 const watch=init?.method==="PUT"&&String(input).includes("/ac/");
 if(watch)trace("cache request");
 try{const response=await fetcher(input,init);if(watch)trace("cache response",response.status);return response;}
 catch(error){if(watch)trace("cache error",String(error));throw error;}
},{preconnect:fetcher.preconnect});
globalThis.fetch=wrapped;

try{
 const module=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🧰️cluster/🟦️.ts");
 const {startClusterV1}=await import(pathToFileURL(module).href);
 for(let turn=0;turn<5;turn++){
  const cluster=await startClusterV1({workers:1,worker:{sandbox:"isolated-root"}});
  const scheduler=cluster.server.scheduler;
  const shutdown=scheduler.shutdown.bind(scheduler);
  scheduler.shutdown=async()=>{
   trace("shutdown",Reflect.get(scheduler,"publishing").size);
   await shutdown();
   trace("drained",Reflect.get(scheduler,"publishing").size);
  };
  try{
   const action=await cluster.action({arguments:[process.execPath,"-e","process.exit(0)"]});
   const result=await cluster.execute(action);
   trace("client result",result.response.status.code);
  }finally{await cluster.stop();trace("cluster stopped");}
 }
}finally{
 globalThis.fetch=fetcher;
}
