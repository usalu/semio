/** 🥀️ The environment variable through which the trampoline tells the door that the implementation could not be promoted and a sealed snapshot runs instead. */
export const SEALED_FALLBACK_ENV_V1="SEMIO_SEALED_FALLBACK";

/** 🧱️ One file that blocks the promotion. */
export type SealedFallbackRowV1=Readonly<{path:string;line:number;column:number;message:string}>;
/** 🥀️ The sealed snapshot that runs in place of the live tree: its digest, when it was promoted and what blocks the next promotion. */
export type SealedFallbackV1=Readonly<{version:1;digest:string;promotedAtMs:number;rows:readonly SealedFallbackRowV1[]}>;

/** 📤️ The wire form of a fallback, at most `limit` rows.
 * @see ./🧪️tests/🟦️.ts */
export const sealedFallbackWireV1=(digest:string,promotedAtMs:number,rows:readonly SealedFallbackRowV1[],limit=8):string=>JSON.stringify({version:1,digest,promotedAtMs,rows:rows.slice(0,limit).map(({path,line,column,message})=>({path,line,column,message:message.slice(0,300)}))});

/** 📥️ Reads the fallback of an environment; anything that is not exactly the wire form is no fallback. */
export function sealedFallbackOfV1(environment:Readonly<Record<string,string|undefined>>):SealedFallbackV1|undefined{
 const wire=environment[SEALED_FALLBACK_ENV_V1];if(!wire)return undefined;
 try{
  const value=JSON.parse(wire) as Partial<SealedFallbackV1>;
  if(value.version!==1||typeof value.digest!=="string"||!Number.isFinite(value.promotedAtMs)||!Array.isArray(value.rows))return undefined;
  const rows=value.rows.filter(row=>typeof row?.path==="string"&&Number.isFinite(row.line)&&Number.isFinite(row.column)&&typeof row.message==="string");
  return Object.freeze({version:1,digest:value.digest,promotedAtMs:value.promotedAtMs as number,rows});
 }catch{return undefined;}
}
