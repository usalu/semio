/** 🪦️ Why a lookup of an action result found nothing, the closed list: `new` (the server never held the key, or no longer remembers that it did), `evicted` (the retention dropped the key and the server still remembers it) and `stale` (the entry was there but a blob of it had left the store). Every id is a metric `cache.remote.ac.miss.<reason>` of the metrics catalogue.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/📇️catalogue/🔣️.json */
export type RemoteCacheMissReasonV1="new"|"evicted"|"stale";
export const REMOTE_CACHE_MISS_REASONS_V1:readonly RemoteCacheMissReasonV1[]=Object.freeze(["new","evicted","stale"] as const);

/** 🏷️ The header of a `404` that names the reason, so a client counts it without asking again. */
export const REMOTE_CACHE_MISS_HEADER_V1="x-semio-miss";

/** 🔎️ Names why a lookup missed: `stale` when an entry was there but lost a blob, `evicted` when the key was dropped by the retention, else `new`. */
export function classifyRemoteCacheMissV1(input:Readonly<{present:boolean;blobGone:boolean;dropped:boolean}>):RemoteCacheMissReasonV1{
 if(input.present&&input.blobGone)return "stale";
 return input.dropped?"evicted":"new";
}

const TEXTS:Readonly<Record<RemoteCacheMissReasonV1,Readonly<{en:string;de:string}>>>=Object.freeze({
 new:{en:"No machine has stored this key (or the server no longer remembers that it did): the unit was never built with this key, or its key differs from every key stored.",de:"Keine Maschine hat diesen Schluessel gespeichert (oder der Server weiss nicht mehr, dass er es hat): die Einheit wurde nie mit diesem Schluessel gebaut, oder ihr Schluessel weicht von jedem gespeicherten ab."},
 evicted:{en:"The key was stored and the retention dropped it before this lookup: the cache is too small for the put volume of the fleet.",de:"Der Schluessel war gespeichert und die Aufbewahrung hat ihn vor dieser Suche verworfen: der Cache ist fuer das Schreibvolumen der Flotte zu klein."},
 stale:{en:"The entry was stored but a blob of it has left the store: the entry is removed and the unit is built again.",de:"Der Eintrag war gespeichert, aber ein Blob davon hat den Speicher verlassen: der Eintrag wird entfernt und die Einheit neu gebaut."}
});

/** 📖️ The text of a reason in both languages. */
export const remoteCacheMissTextV1=(reason:RemoteCacheMissReasonV1):Readonly<{en:string;de:string}>=>TEXTS[reason];

/** 🪦️ The most recent keys the retention dropped, newest last: a bounded memory (a key dropped again moves to the end, the oldest leaves first) that lets the server tell an evicted miss from a new one. */
export class RemoteCacheDroppedKeysV1{
 private readonly keys=new Set<string>();
 private readonly limit:number;
 constructor(limit:number){this.limit=limit;}
 get size():number{return this.keys.size;}
 add(key:string):void{
  this.keys.delete(key);this.keys.add(key);
  while(this.keys.size>this.limit){const oldest=this.keys.values().next().value;if(oldest===undefined)break;this.keys.delete(oldest);}
 }
 has(key:string):boolean{return this.keys.has(key);}
 snapshot():readonly string[]{return[...this.keys];}
 restore(value:unknown):void{if(Array.isArray(value))for(const key of value)if(typeof key==="string")this.add(key);}
}
