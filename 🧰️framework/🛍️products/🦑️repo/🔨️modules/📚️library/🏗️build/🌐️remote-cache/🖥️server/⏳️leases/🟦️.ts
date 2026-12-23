import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The path, the bounds and the read parallelism of a lease request. @see ./🧬️schema/🔣️.json */
export const REMOTE_CACHE_LEASE_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

/** 📨️ One request that takes (`end` false) or ends (`end` true) the lease of one action on many blobs. */
export type RemoteCacheLeaseRequestV1=Readonly<{version:1;lease:string;end:boolean;hashes:readonly string[]}>;

const definition=schema.definitions.Request.properties,LEASE=new RegExp(definition.lease.pattern,"u"),DIGEST=new RegExp(schema.definitions.Digest.pattern,"u"),INSTANCE=/^[a-z0-9][a-z0-9._-]{0,63}$/u;
const exactly=(value:unknown,names:readonly string[]):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&!Array.isArray(value)&&Object.keys(value).length===names.length&&names.every(name=>Object.hasOwn(value,name));

/** 🛤️ Resolves `/<instance>/v1/leases` (or `/v1/leases`) to its namespace, or `undefined` for every other path. */
export function parseRemoteCacheLeasesPathV1(pathname:string,defaultInstance:string):string|undefined{
 const segments=pathname.split("/").slice(1),[version,name]=REMOTE_CACHE_LEASE_POLICY_V1.segments;
 const namespace=segments.length===3?segments.shift()!:defaultInstance;
 return segments.length===2&&segments[0]===version&&segments[1]===name&&INSTANCE.test(namespace)?namespace:undefined;
}

/** 🔎️ Reads a lease request, or `undefined` when it does not follow the schema. */
export function parseRemoteCacheLeaseRequestV1(bytes:Uint8Array):RemoteCacheLeaseRequestV1|undefined{
 let value:unknown;try{value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));}catch{return undefined;}
 if(!exactly(value,["version","lease","end","hashes"]))return undefined;
 const {version,lease,end,hashes}=value;
 return version===1&&typeof lease==="string"&&LEASE.test(lease)&&typeof end==="boolean"&&Array.isArray(hashes)&&hashes.length>0&&hashes.length<=REMOTE_CACHE_LEASE_POLICY_V1.maximumHashes&&hashes.every(hash=>typeof hash==="string"&&DIGEST.test(hash))?value as RemoteCacheLeaseRequestV1:undefined;
}

/** 🧾️ Reads the answer to a lease request: the blobs the store lacks, or `undefined` when it does not follow the schema. */
export function parseRemoteCacheLeaseAnswerV1(value:unknown):readonly string[]|undefined{
 return exactly(value,["version","missing"])&&value.version===1&&Array.isArray(value.missing)&&value.missing.every(hash=>typeof hash==="string"&&DIGEST.test(hash))?value.missing as string[]:undefined;
}

/** 🕳️ The blobs of `hashes` that `present` denies, each asked once and in the order given, a bounded number at a time. */
export async function absentHashesV1(hashes:readonly string[],present:(hash:string)=>Promise<boolean>):Promise<readonly string[]>{
 const unique=[...new Set(hashes)],found:boolean[]=new Array(unique.length);let next=0;
 await Promise.all(Array.from({length:Math.min(REMOTE_CACHE_LEASE_POLICY_V1.parallelReads,unique.length)},async()=>{while(next<unique.length){const index=next++;found[index]=await present(unique[index]!);}}));
 return unique.filter((_,index)=>!found[index]);
}
