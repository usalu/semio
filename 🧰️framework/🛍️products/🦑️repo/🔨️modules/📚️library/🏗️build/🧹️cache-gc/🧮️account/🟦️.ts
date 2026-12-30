/** 🧮️ The account a clean-up writes at its end: one machine-readable line with the bytes it removed per part, so that nobody adds them up from the lines meant for people.
 * @see ./🧪️tests/🟦️.ts */
export const CACHE_GC_ACCOUNT_PREFIX_V1="semio-cache-gc-account ";
/** 🧾️ Bytes removed per part: `ledger` (entries of the declared areas), `content-store` and `bound:<id>` (one per machine bound). */
export type CacheGcPartsV1=Readonly<Record<string,number>>;
export type CacheGcAccountV1=Readonly<{version:1;dryRun:boolean;parts:CacheGcPartsV1}>;
const PART=/^(?:ledger|content-store|bound:[A-Za-z0-9._-]{1,60})$/u,counted=(bytes:unknown):bytes is number=>Number.isSafeInteger(bytes)&&(bytes as number)>0;

/** 🧺️ The parts of one collection; a part that removed nothing is left out. */
export function cacheGcPartsV1(input:Readonly<{ledger?:number;contentStore?:number;bounds?:Readonly<Record<string,number>>}>):CacheGcPartsV1{
 const rows:(readonly[string,number|undefined])[]=[["ledger",input.ledger],["content-store",input.contentStore],...Object.entries(input.bounds??{}).map(([id,bytes])=>[`bound:${id}`,bytes] as const)];
 return Object.fromEntries(rows.filter((row):row is readonly[string,number]=>PART.test(row[0])&&counted(row[1])));
}

/** 🖨️ The line of an account. */
export const cacheGcAccountLineV1=(dryRun:boolean,parts:CacheGcPartsV1):string=>CACHE_GC_ACCOUNT_PREFIX_V1+JSON.stringify({version:1,dryRun,parts} satisfies CacheGcAccountV1);

/** 🔎️ The last account written in `output`; `undefined` when there is none (an older clean-up) or it is damaged. */
export function cacheGcAccountOfV1(output:string):CacheGcAccountV1|undefined{
 const line=output.split("\n").map(row=>row.trim()).filter(row=>row.startsWith(CACHE_GC_ACCOUNT_PREFIX_V1)).at(-1);
 if(line===undefined)return;
 try{
  const value=JSON.parse(line.slice(CACHE_GC_ACCOUNT_PREFIX_V1.length)) as Partial<CacheGcAccountV1>;
  if(value.version!==1||typeof value.dryRun!=="boolean"||typeof value.parts!=="object"||value.parts===null||!Object.entries(value.parts).every(([part,bytes])=>PART.test(part)&&counted(bytes)))return;
  return {version:1,dryRun:value.dryRun,parts:value.parts};
 }catch{return;}
}
