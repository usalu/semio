import {concurrentEditErrorOfV1,concurrentEditV1,retryOnConcurrentEditV1,type ChurnOptionsV1,type ConcurrentEditErrorV1} from "../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const hosts=new WeakMap<ConcurrentEditErrorV1,string>();

/** 🧾️ Issues a retryable refusal only for the required host's observed stale verdict. */
export function hostStaleActivationV1(verdict:Readonly<{pluginId:string;kind:string;detail?:string}>,host:string,path:string):ConcurrentEditErrorV1|undefined{
  if(verdict.pluginId!==host||!schema.eligibleVerdicts.includes(verdict.kind))return undefined;
  const error=concurrentEditV1("input",path,`Host component ${host} is ${verdict.kind}${verdict.detail?` — ${verdict.detail}`:""}`,"build");
  hosts.set(error,host);
  return error;
}

/** 📣️ Reports a stale existing host directly when this command has no publication producer. */
export function serveExistingHostActivationErrorV1(error:unknown):unknown{
  const observed=concurrentEditErrorOfV1(error);
  return observed&&hosts.has(observed)?new Error(observed.detail??observed.message):error;
}

/** 🔁️ Refreshes only the original stale host under the existing bounded build retry policy. */
export function retryHostActivationV1<T>(host:string,activate:()=>Promise<T>,refresh:()=>Promise<void>,options:Omit<ChurnOptionsV1,"retryable"|"converge">={}):Promise<T>{
  let refreshing=false;
  return retryOnConcurrentEditV1("build",async attempt=>{
    if(attempt>1){refreshing=true;await refresh();refreshing=false;}
    return activate();
  },{...options,retryable:error=>!refreshing&&error instanceof Error&&hosts.get(error as ConcurrentEditErrorV1)===host});
}

const requiredErrors=new WeakMap<ConcurrentEditErrorV1,ReadonlySet<string>>();
type RequiredVerdictV1=Readonly<{pluginId:string;kind:string;detail?:string}>;

/** 🧮️ Classifies the exact required identities independently of optional session rows. */
export function requiredBootDecisionV1(required:ReadonlySet<string>,verdicts:readonly RequiredVerdictV1[]):Readonly<{action:"ready"|"retry"|"refuse";stale:string[]}>{
 const rows=new Map(verdicts.map(row=>[row.pluginId,row])),stale:string[]=[];let invalid=false;
 for(const id of required){const matches=verdicts.filter(row=>row.pluginId===id),kind=rows.get(id)?.kind;if(matches.length!==1)invalid=true;else if(schema.eligibleVerdicts.includes(kind!))stale.push(id);else if(kind!=="prepared")invalid=true;}
 return {action:invalid?"refuse":stale.length?"retry":"ready",stale};
}

/** 🧾️ Issues an authenticated retry only for a stale member of this invocation's required set. */
export function requiredStaleActivationV1(required:ReadonlySet<string>,verdict:RequiredVerdictV1,path:string):ConcurrentEditErrorV1|undefined{
 if(!required.has(verdict.pluginId)||!schema.eligibleVerdicts.includes(verdict.kind))return undefined;
 const error=concurrentEditV1("input",path,`Required component ${verdict.pluginId} is ${verdict.kind}${verdict.detail?` — ${verdict.detail}`:""}`,"build");
 requiredErrors.set(error,required);return error;
}

/** 🛡️ Refuses missing or invalid required rows and authenticates a stale observation. */
export function requireBootVerdictsV1(required:ReadonlySet<string>,verdicts:readonly RequiredVerdictV1[],pathFor:(id:string)=>string):void{
 const decision=requiredBootDecisionV1(required,verdicts);
 if(decision.action==="refuse"){const rows=new Map(verdicts.map(row=>[row.pluginId,row]));const invalid=[...required].filter(id=>{const kind=rows.get(id)?.kind;return verdicts.filter(row=>row.pluginId===id).length!==1||(kind!=="prepared"&&!schema.eligibleVerdicts.includes(kind!));});throw Error(`Required boot components unavailable: ${invalid.map(id=>`${id} (${rows.get(id)?.kind??"missing"})`).join(", ")}`);}
 if(decision.action==="retry"){const id=decision.stale[0]!;throw requiredStaleActivationV1(required,verdicts.find(row=>row.pluginId===id)!,pathFor(id));}
}

/** 🔁️ Retries only errors issued for this exact required set, within the build churn budget. */
export function retryRequiredActivationV1<T>(required:ReadonlySet<string>,activate:()=>Promise<T>,refresh:()=>Promise<void>,options:Omit<ChurnOptionsV1,"retryable"|"converge">={}):Promise<T>{
 let refreshing=false;
 return retryOnConcurrentEditV1("build",async attempt=>{if(attempt>1){refreshing=true;await refresh();refreshing=false;}return activate();},{...options,retryable:error=>!refreshing&&error instanceof Error&&requiredErrors.get(error as ConcurrentEditErrorV1)===required});
}
