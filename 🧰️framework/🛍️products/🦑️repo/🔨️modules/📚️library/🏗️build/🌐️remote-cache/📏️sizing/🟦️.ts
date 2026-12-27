import {statfsSync} from "node:fs";
import {homedir} from "node:os";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {repositoryHostFloorBytesV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts";

/** 📏️ The sizing rule of the policy (`remoteCache.server.sizing`): the share of the room kept free as headroom (basis points), and the bounds the derived size never leaves. */
export type RemoteCacheSizingPolicyV1=Readonly<{headroomBasisPoints:number;minimumBytes:number;maximumBytes:number}>;
/** 📏️ What decides the size: the bytes the cache holds, the free bytes of its own volume, the free bytes of the host and the floor of the disk policy. */
export type RemoteCacheSizingFactsV1=Readonly<{usedBytes:number;volumeFreeBytes:number;hostFreeBytes:number;hostFloorBytes:number}>;

/** 📏️ The size the cache may have now: what it holds plus the room above the disk floor (the smaller of the free bytes of its volume and the free bytes of the host above `disk.floorBytes`) less the headroom, kept within the bounds of the policy. The room shrinks when the disk fills, so the next maintenance evicts down to it; pure, so every implementation and an independent oracle answer the same table.
 * @see https://developer.apple.com/documentation/foundation/nsurlresourcekey/1411283-volumeavailablecapacityforimport */
export function remoteCacheDerivedBytesV1(facts:RemoteCacheSizingFactsV1,policy:RemoteCacheSizingPolicyV1):number{
 const room=Math.max(0,Math.min(facts.volumeFreeBytes,facts.hostFreeBytes-facts.hostFloorBytes)),kept=Math.floor(room*(10000-policy.headroomBasisPoints)/10000);
 return Math.min(policy.maximumBytes,Math.max(policy.minimumBytes,facts.usedBytes+kept));
}

/** 🔎️ Reads the facts of a cache directory: the free bytes of its volume, those of the host (`hostPath`, the home directory by default) and the host floor of the repository budget for the host volume. */
export function observeRemoteCacheSizingFactsV1(directory:string,usedBytes:number,hostPath:string=homedir()):RemoteCacheSizingFactsV1{
 const volume=statfsSync(directory),host=statfsSync(hostPath);
 return Object.freeze({usedBytes,volumeFreeBytes:volume.bavail*volume.bsize,hostFreeBytes:host.bavail*host.bsize,hostFloorBytes:repositoryHostFloorBytesV1(host.blocks*host.bsize)});
}

/** 📏️ The size of the cache in `directory` now, from the policy and the disk; before the directory exists it holds nothing. */
export function remoteCacheSizedBytesV1(directory:string,usedBytes:number,policy:RemoteCacheSizingPolicyV1,hostPath?:string):number{
 let probe=directory;
 for(;;){try{statfsSync(probe);break;}catch{const parent=probe.replace(/[\\/][^\\/]*$/u,"");if(parent===probe||parent==="")return policy.minimumBytes;probe=parent;}}
 return remoteCacheDerivedBytesV1(observeRemoteCacheSizingFactsV1(probe,usedBytes,hostPath),policy);
}

/** 🔁️ Keeps a running store at its derived size: once as soon as it has read its index (`indexed`; before that the bytes it holds are unknown, and a bound derived from them would refuse every write the index already exceeds) and then every `intervalMilliseconds`, from the bytes it holds and the disk now; stops with `signal`. Returns what it last set. */
export function startRemoteCacheSizingV1(input:Readonly<{store:Readonly<{usage():Readonly<{bytes:number;maximumEntryBytes:number;maximumBytes?:number}>;retune(maximumBytes:number):void;indexed?():Promise<void>}>;directory:string;policy:RemoteCacheSizingPolicyV1;intervalMilliseconds:number;signal:AbortSignal;hostPath?:string;report?:(bytes:number)=>void}>):Readonly<{tick():number}>{
 let ready=input.store.indexed===undefined;
 const tick=():number=>{
  if(!ready)return input.store.usage().maximumBytes??0;
  const usage=input.store.usage(),bytes=Math.max(remoteCacheSizedBytesV1(input.directory,usage.bytes,input.policy,input.hostPath),usage.maximumEntryBytes*2);
  try{input.store.retune(bytes);input.report?.(bytes);}catch{}
  return bytes;
 };
 if(ready)tick();else void input.store.indexed!().then(()=>{ready=true;if(!input.signal.aborted)tick();},()=>undefined);
 const timer=setInterval(()=>{if(input.signal.aborted)clearInterval(timer);else tick();},input.intervalMilliseconds);timer.unref();
 input.signal.addEventListener("abort",()=>clearInterval(timer),{once:true});
 return Object.freeze({tick});
}

/** 💬️ One progress line of the self-sizing cache in both languages, English then German on one line. */
export function remoteCacheSizingTextV1(key:keyof typeof schema.definitions.Texts.const,values:Readonly<Record<string,string|number>>={}):string{
 const fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(values[name]??""));
 return `${fill(schema.definitions.Texts.const[key].en)} / ${fill(schema.definitions.Texts.const[key].de)}`;
}
