/** 🚫️ The typed refusal of a graph reader pool (schema `./🧬️schema/🔣️.json`, tests `./🧪️tests/🟦️.ts`): it names the namespace and the reason and, after a failed read, carries that first failure with its message and code as its cause, so a refusal never hides what closed the pool. */
export type NxGraphReaderRefusalReasonV1="closed"|"failed"|"pending-limit";
/** 🧾️ The first failed read: its message and its code when it has one. */
export interface NxGraphReaderFirstFailureV1{readonly message:string;readonly code:string|null}
const texts:Readonly<Record<NxGraphReaderRefusalReasonV1,readonly [string,string]>>=Object.freeze({
 closed:["the reader pool is closed","der Leser-Pool ist geschlossen"],
 failed:["the reader pool stopped after an earlier read failed","der Leser-Pool wurde nach einem frueheren Lesefehler angehalten"],
 "pending-limit":["the pending read limit is reached","die Grenze offener Lesevorgaenge ist erreicht"]
});
const clip=(text:string):string=>text.length>600?text.slice(0,600)+"...":text;
/** 🔎️ Reads the message and code of any thrown value without trusting its shape. */
export function nxGraphReaderFirstFailureV1(error:unknown):NxGraphReaderFirstFailureV1{
 const code=typeof error==="object"&&error!==null&&typeof (error as {code?:unknown}).code==="string"?(error as {code:string}).code.slice(0,256):null;
 return Object.freeze({message:clip(error instanceof Error?error.message:String(error)),code});
}
/** 🚫️ Bounded live graph reader admission required, with the reason, the namespace and the first failure in both languages. */
export class NxGraphReaderRefusedErrorV1 extends Error{
 readonly code="nx-graph-reader-refused" as const;readonly reason:NxGraphReaderRefusalReasonV1;readonly namespace:string;readonly first:NxGraphReaderFirstFailureV1|null;readonly en:string;readonly de:string;
 constructor(reason:NxGraphReaderRefusalReasonV1,namespace:string,failure?:{readonly error:unknown}){
  const first=failure?nxGraphReaderFirstFailureV1(failure.error):null,tail=first?[": first failure: "+first.message+(first.code?" ("+first.code+")":""),": erster Fehler: "+first.message+(first.code?" ("+first.code+")":"")]:["",""],
  en="Bounded live graph reader admission required at "+namespace+" ("+texts[reason][0]+")"+tail[0],de="Begrenzte Zulassung des Graph-Lesers erforderlich bei "+namespace+" ("+texts[reason][1]+")"+tail[1];
  super(en+" | "+de,failure?{cause:failure.error}:undefined);this.name="NxGraphReaderRefusedErrorV1";this.reason=reason;this.namespace=namespace;this.first=first;this.en=en;this.de=de;
 }
 toJSON(){return{version:1 as const,code:this.code,reason:this.reason,namespace:this.namespace,first:this.first,en:this.en,de:this.de};}
}
