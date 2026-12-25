/** 🛜️ A mounted store whose server does not answer must never be touched: every file access then hangs in the kernel. The server is read from the mount table, never from the store, and probed with a time limit.
 * @see ./🧬️schema/🔣️.json
 * @see ./🦀️.rs */
import {execFileSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {connect} from "node:net";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const STORE_REACH_POLICY_V1=schema.definitions.Policy.const;

/** 🔎️ The server behind the network mount that holds `store`, from mount table lines of macOS (`mount`) or Linux (`/proc/mounts`). */
export function mountedStoreServerV1(store:string,table:string):Readonly<{host:string;port:number}>|undefined{
 let best:Readonly<{point:string;source:string;kind:string}>|undefined;
 for(const line of table.split("\n")){
  const found=/^(.+?) on (.+?) \(([^,)]+)/u.exec(line)??/^(\S+) (\S+) (\S+) /u.exec(line);
  if(found&&(store===found[2]||store.startsWith(`${found[2]!.replace(/\/$/u,"")}/`))&&found[2]!.length>=(best?.point.length??0))best={source:found[1]!,point:found[2]!,kind:found[3]!};
 }
 const port=best&&(STORE_REACH_POLICY_V1.ports as Readonly<Record<string,number>>)[best.kind];
 if(best===undefined||port===undefined)return undefined;
 const source=best.source.startsWith("//")?/^\/\/(?:[^@/]*@)?([^/]+)\//u.exec(best.source):/^(?:\[([^\]]+)\]|([^:]+)):/u.exec(best.source),host=source?.[1]??source?.[2];
 return host===undefined?undefined:{host,port};
}

/** ⏱️ Whether a TCP connection to the server opens within the limit. */
export const storeServerAnswersV1=(server:Readonly<{host:string;port:number}>,milliseconds:number=STORE_REACH_POLICY_V1.connectMilliseconds):Promise<boolean>=>new Promise(done=>{
 const socket=connect({host:server.host,port:server.port}),end=(answer:boolean)=>{clearTimeout(timer);socket.destroy();done(answer);},timer=setTimeout(()=>end(false),milliseconds);
 socket.once("connect",()=>end(true));socket.once("error",()=>end(false));
});

const table=():string=>{try{return process.platform==="darwin"?execFileSync("/sbin/mount",{encoding:"utf8",timeout:2000}):process.platform==="linux"?readFileSync("/proc/mounts","utf8"):"";}catch{return "";}};
const asked=new Map<string,Promise<boolean>>();

/** 🛜️ Whether `store` may be touched, asked once per process; a store that is no network mount always may. */
export function storeReachableV1(store:string):Promise<boolean>{
 let answer=asked.get(store);
 if(answer===undefined){const server=mountedStoreServerV1(store,table());asked.set(store,answer=server===undefined?Promise.resolve(true):storeServerAnswersV1(server));}
 return answer;
}
