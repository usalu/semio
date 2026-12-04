import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;

/** 📌️ Where a pinned blob came from: put and not yet pinned (`fresh`), a graph entry (`graph`), a live entry (`live`), a superseded graph blob still in its grace (`superseded`) or a blob adopted from a predecessor of a hand-over (`adopted`). */
export type RemoteCachePinSourceV1="fresh"|"graph"|"live"|"superseded"|"adopted";

/** 📌️ What one pin pass pins: the digests in the order they were admitted, their bytes, how many blobs each source lost to the ceiling, how many were skipped because the host store does not hold them, and the digests the previous pass pinned that this one does not (the host store may take them once nothing else holds them). */
export type RemoteCachePinPlanV1<R=string>=Readonly<{pinned:readonly R[];bytes:number;dropped:Readonly<Record<RemoteCachePinSourceV1,number>>;absent:number;released:readonly R[]}>;

/** 📌️ Admits the blobs of every source, in the order of the policy, while the bytes of everything admitted (each blob once) stay within `ceiling` (absent: no budget declared); a blob of size 0 is a blob the host store does not hold and is kept only for the sources of `keepAbsent`; a blob that does not fit is dropped and the pass goes on with the smaller ones. A blob is named by its hex digest or by the digest id of one index. Pure and deterministic; the independent Python oracle judges the same cases.
 * @see ./🧬️schema/🔣️.json */
export function planRemoteCachePinsV1<R=string>(sources:Readonly<Partial<Record<RemoteCachePinSourceV1,Iterable<R>>>>,sizeOf:(hash:R)=>number,ceiling:number|undefined,previous:Iterable<R>=[]):RemoteCachePinPlanV1<R>{
 const seen=new Set<R>(),pinned:R[]=[],dropped={fresh:0,graph:0,live:0,superseded:0,adopted:0};let bytes=0,absent=0;
 for(const source of policy.order as readonly RemoteCachePinSourceV1[])for(const hash of sources[source]??[]){
  if(seen.has(hash))continue;seen.add(hash);
  const size=sizeOf(hash);
  if(size===0&&!(policy.keepAbsent as readonly string[]).includes(source)){absent++;continue;}
  if(ceiling!==undefined&&bytes+size>ceiling){dropped[source]++;continue;}
  bytes+=size;pinned.push(hash);
 }
 const kept=new Set(pinned);
 return Object.freeze({pinned,bytes,dropped,absent,released:[...previous].filter(hash=>!kept.has(hash)).sort()});
}

/** 📐️ What the blob bound of the entries is made of: the cap in force of the host store, the declared share, the bytes a collection asked for, and (when the census is fresh) what the store holds for others. */
export type RemoteCacheBoundFactsV1=Readonly<{capBytes:number;sharePercent:number;needBytes:number;room?:Readonly<{headroomPercent:number;floorPercent:number}>;census?:Readonly<{pinnedBytes:number;ownPinnedBytes:number;heldBytes:number;leasedBytes:number;linkedBytes:number;transientBytes?:number}>;pressureBytes?:number}>;

/** 📐️ The one budget: `sharePercent` of the cap (at least the bytes asked for, at most the cap) and, with a fresh census, never more than the cap minus the headroom minus what the store holds for others (pins of other holders, unit-cache entries, leased and linked objects), never less than the floor. The headroom is the larger of its percentage and the transient bytes the census saw (young and unreferenced or expired objects: the uploads in flight that no pin holds yet), so a fleet that uploads more than the percentage covers shrinks the pins of the server instead of filling the store to a 507. Under pressure (`pressureBytes`: the bytes the store holds above its cap in force or the partition lacks to its hard reserve, whichever is larger) the floor no longer holds: the bound is at most what the server pins now (its own pins in the census, else the bound itself) minus the pressure, never below zero, so a shrinking cap sheds the pins of the server by the deficit instead of leaving the store above the cap until a 507 refuses a verification. The pins of the server itself are not held for others: they are what this bound limits, so counting them would lower the bound as the server pins and keep the store full. The pin ceiling of the server is this bound.
 * @see ./🧬️schema/🔣️.json */
export function remoteCacheBoundV1(facts:RemoteCacheBoundFactsV1):number{
 const share=Math.min(facts.capBytes,Math.max(Math.floor(facts.capBytes*facts.sharePercent/100),facts.needBytes));
 const pressure=Math.max(0,facts.pressureBytes??0),relieved=(bound:number,own:number):number=>pressure===0?bound:Math.max(0,Math.min(bound,own-pressure));
 if(facts.room===undefined||facts.census===undefined)return relieved(share,share);
 const census=facts.census,fixed=census.pinnedBytes-Math.min(census.ownPinnedBytes,census.pinnedBytes)+census.heldBytes+census.leasedBytes+census.linkedBytes;
 const headroom=Math.max(Math.floor(facts.capBytes*facts.room.headroomPercent/100),census.transientBytes??0);
 const bound=Math.min(share,Math.max(Math.floor(facts.capBytes*facts.room.floorPercent/100),facts.capBytes-fixed-headroom));
 return relieved(bound,Math.min(census.ownPinnedBytes,census.pinnedBytes));
}

/** 🧾️ The refused upload bytes included in each applicable capacity limit. */
export type RemoteCacheUploadDemandV1=Readonly<{capBytes:number;reserveBytes:number}>;

/** 🌡️ The bytes the host store has to shed: what it holds above its cap in force or what its partition lacks to the hard free-space reserve, whichever is larger. A refused upload contributes its declared bytes to each limit that applies to it.
 * @see ./🧬️schema/🔣️.json */
export const remoteCachePressureBytesV1=(facts:Readonly<{usedBytes?:number;capBytes:number;freeBytes?:number;reserveBytes?:number;upload?:RemoteCacheUploadDemandV1}>):number=>Math.max(
 0,
 facts.usedBytes===undefined?0:facts.usedBytes+(facts.upload?.capBytes??0)-facts.capBytes,
 facts.freeBytes===undefined||facts.reserveBytes===undefined?0:facts.reserveBytes+(facts.upload?.reserveBytes??0)-facts.freeBytes,
);

/** 🏷️ Whether a pin holder is a cache server's (its bytes are what the bound limits). */
export const remoteCacheOwnHolderV1=(holder:string):boolean=>holder.startsWith(policy.ownHolderPrefix);

/** 🔏️ How long the unchanged pins of one cache server stay unwritten: the pin lives one hour, so a rewrite every ten minutes renews it six times over while the steady minutes between two collections allocate nothing per blob. */
export const REMOTE_CACHE_PIN_RENEW_MILLISECONDS_V1=600000;

/** 🔏️ Folds numbers (non-negative integers below 2^53) into a 32-bit fingerprint, allocation free, order dependent (FNV-1a over the low and the high word); the Python oracle folds the same rows to the same value.
 * @see ./🧪️tests/🔏️fingerprint.py */
export function foldPinFingerprintV1(state:number,...values:readonly number[]):number{
 let hash=state>>>0;
 for(const value of values){hash=Math.imul(hash^(value>>>0),16777619)>>>0;hash=Math.imul(hash^(Math.floor(value/4294967296)>>>0),16777619)>>>0;}
 return hash;
}
export const REMOTE_CACHE_PIN_FINGERPRINT_SEED_V1=2166136261;

/** 🔏️ Whether the pins of one pass must be planned and written again: when what they are made of changed (the fingerprint of the rows) or the renewal is due; otherwise the pass answers with the pins it holds. */
export function remoteCachePinPassDueV1(previous:Readonly<{fingerprint:number;writtenAt:number}>|undefined,fingerprint:number,now:number,renewMilliseconds:number=REMOTE_CACHE_PIN_RENEW_MILLISECONDS_V1):boolean{
 return previous===undefined||previous.fingerprint!==fingerprint||now-previous.writtenAt>=renewMilliseconds||now<previous.writtenAt;
}
