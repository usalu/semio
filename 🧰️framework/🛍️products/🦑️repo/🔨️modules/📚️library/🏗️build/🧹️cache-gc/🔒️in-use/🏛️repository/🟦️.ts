import{join}from"node:path";
import{readLeaseReportV1}from"../../../../../../../../🔨️modules/🏃️process/🔒️leases/📋️status/🟦️.ts";
import{CACHE_GC_TOOL_PINS_V1}from"../../🛡️tool-pins/🟦️.ts";
import{createInUseRegistryV1,inUseSymlinkClaimsV1,type InUseClaimV1,type InUseRegistryV1}from"../🟦️.ts";

/** 🔌️ What the repository registry reads: the lease directory, the root of the rust image whose tool pins are live, the roots whose symlinks consume images, and the clock. */
export type RepositoryInUseOptionsV1=Readonly<{leaseDirectory:string;rustRoot:string;consumerRoots:readonly string[];environment:Readonly<Record<string,string|undefined>>;now?:()=>number;violations?:number}>;
/** 🏛️ The lease resources that name a path (`<kind>:<absolute path>`), as claims of the lease holder. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function inUseLeaseClaimsV1(holders:readonly Readonly<{resource:string;pid:number;command?:string}>[]):readonly InUseClaimV1[]{
 return holders.flatMap(holder=>{const target=holder.resource.slice(holder.resource.indexOf(":")+1);return holder.resource.includes(":")&&(target.startsWith("/")||/^[A-Za-z]:[\\/]/u.test(target))?[{kind:"lease" as const,target,holder:"pid "+holder.pid+(holder.command?" "+holder.command:"")}]:[];});
}
/** 🏗️ Builds the registry of one checkout: live pins are the tool pins of the rust image, leases are the holders of the lease directory that name a path, consumers are the symlinks below the consumer roots. */
export function createRepositoryInUseRegistryV1(options:RepositoryInUseOptionsV1):InUseRegistryV1{
 return createInUseRegistryV1({
  livePins:async()=>CACHE_GC_TOOL_PINS_V1.pins.map(pin=>({kind:"live-pin" as const,target:join(options.rustRoot,pin),holder:"tool pin "+pin})),
  leases:async()=>inUseLeaseClaimsV1(readLeaseReportV1(options.leaseDirectory,options.environment,(options.now??Date.now)(),options.violations??0).holders),
  consumers:()=>inUseSymlinkClaimsV1(options.consumerRoots)
 });
}
