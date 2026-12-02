import {concurrentEditV1,retryOnConcurrentEditV1,type ChurnOptionsV1,type ConcurrentEditErrorV1} from "../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const hosts=new WeakMap<ConcurrentEditErrorV1,string>();

/** 🧾️ Issues a retryable refusal only for the required host's observed stale verdict. */
export function hostStaleActivationV1(verdict:Readonly<{pluginId:string;kind:string;detail?:string}>,host:string,path:string):ConcurrentEditErrorV1|undefined{
  if(verdict.pluginId!==host||verdict.kind!==schema.eligibleVerdict)return undefined;
  const error=concurrentEditV1("input",path,`Host component ${host} is stale${verdict.detail?` — ${verdict.detail}`:""}`,"build");
  hosts.set(error,host);
  return error;
}

/** 🔁️ Refreshes only the original stale host under the existing bounded build retry policy. */
export function retryHostActivationV1<T>(host:string,activate:()=>Promise<T>,refresh:()=>Promise<void>,options:Omit<ChurnOptionsV1,"retryable"|"converge">={}):Promise<T>{
  let refreshing=false;
  return retryOnConcurrentEditV1("build",async attempt=>{
    if(attempt>1){refreshing=true;await refresh();refreshing=false;}
    return activate();
  },{...options,retryable:error=>!refreshing&&error instanceof Error&&hosts.get(error as ConcurrentEditErrorV1)===host});
}
