import {statfsSync} from "node:fs";

/** 💾️ The free and total bytes of the volume that holds a path, as the host answers them. */
export type HostVolumeFreeV1=Readonly<{freeBytes:number;volumeBytes:number}>;

/** 🔌️ The statfs port of the sample, replaceable by tests. */
export type HostStatfsV1=(path:string)=>Readonly<{bavail:number|bigint;blocks:number|bigint;bsize:number|bigint}>;

/**
 * 📡️ Samples the free bytes of the volume of a path with `statfs`, the figure the host floor of the cache budget is held against; `undefined` when the host cannot answer, so no writer is refused on a guess.
 * @see ../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts
 */
export function sampleHostVolumeFreeV1(path:string,statfs:HostStatfsV1=statfsSync as unknown as HostStatfsV1):HostVolumeFreeV1|undefined{
 try{
  const row=statfs(path),size=Number(row.bsize),free=Number(row.bavail)*size,total=Number(row.blocks)*size;
  return Number.isSafeInteger(free)&&Number.isSafeInteger(total)&&total>0&&free>=0?Object.freeze({freeBytes:Math.min(free,total),volumeBytes:total}):undefined;
 }catch{return undefined;}
}
