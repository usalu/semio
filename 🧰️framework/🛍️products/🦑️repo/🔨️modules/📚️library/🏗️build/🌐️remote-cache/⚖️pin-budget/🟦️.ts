import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;

/** 📌️ Where a pinned blob came from: put and not yet pinned (`fresh`), a graph entry (`graph`), a live entry (`live`), a superseded graph blob still in its grace (`superseded`) or a blob adopted from a predecessor of a hand-over (`adopted`). */
export type RemoteCachePinSourceV1="fresh"|"graph"|"live"|"superseded"|"adopted";

/** 📌️ What one pin pass pins: the digests in the order they were admitted, their bytes, how many blobs each source lost to the ceiling, how many were skipped because the host store does not hold them, and the digests the previous pass pinned that this one does not (the host store may take them once nothing else holds them). */
export type RemoteCachePinPlanV1=Readonly<{pinned:readonly string[];bytes:number;dropped:Readonly<Record<RemoteCachePinSourceV1,number>>;absent:number;released:readonly string[]}>;

/** 📌️ Admits the blobs of every source, in the order of the policy, while the bytes of everything admitted (each blob once) stay within `ceiling` (absent: no budget declared); a blob of size 0 is a blob the host store does not hold and is kept only for the sources of `keepAbsent`; a blob that does not fit is dropped and the pass goes on with the smaller ones. Pure and deterministic; the independent Python oracle judges the same cases.
 * @see ./🧬️schema/🔣️.json */
export function planRemoteCachePinsV1(sources:Readonly<Partial<Record<RemoteCachePinSourceV1,Iterable<string>>>>,sizeOf:(hash:string)=>number,ceiling:number|undefined,previous:ReadonlySet<string>=new Set()):RemoteCachePinPlanV1{
 const seen=new Set<string>(),pinned:string[]=[],dropped={fresh:0,graph:0,live:0,superseded:0,adopted:0};let bytes=0,absent=0;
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
export type RemoteCacheBoundFactsV1=Readonly<{capBytes:number;sharePercent:number;needBytes:number;room?:Readonly<{headroomPercent:number;floorPercent:number}>;census?:Readonly<{pinnedBytes:number;ownPinnedBytes:number;heldBytes:number;leasedBytes:number;linkedBytes:number;transientBytes?:number}>}>;

/** 📐️ The one budget: `sharePercent` of the cap (at least the bytes asked for, at most the cap) and, with a fresh census, never more than the cap minus the headroom minus what the store holds for others (pins of other holders, unit-cache entries, leased and linked objects), never less than the floor. The headroom is the larger of its percentage and the transient bytes the census saw (young and unreferenced or expired objects: the uploads in flight that no pin holds yet), so a fleet that uploads more than the percentage covers shrinks the pins of the server instead of filling the store to a 507. The pins of the server itself are not held for others: they are what this bound limits, so counting them would lower the bound as the server pins and keep the store full. The pin ceiling of the server is this bound.
 * @see ./🧬️schema/🔣️.json */
export function remoteCacheBoundV1(facts:RemoteCacheBoundFactsV1):number{
 const share=Math.min(facts.capBytes,Math.max(Math.floor(facts.capBytes*facts.sharePercent/100),facts.needBytes));
 if(facts.room===undefined||facts.census===undefined)return share;
 const census=facts.census,fixed=census.pinnedBytes-Math.min(census.ownPinnedBytes,census.pinnedBytes)+census.heldBytes+census.leasedBytes+census.linkedBytes;
 const headroom=Math.max(Math.floor(facts.capBytes*facts.room.headroomPercent/100),census.transientBytes??0);
 return Math.min(share,Math.max(Math.floor(facts.capBytes*facts.room.floorPercent/100),facts.capBytes-fixed-headroom));
}

/** 🏷️ Whether a pin holder is a cache server's (its bytes are what the bound limits). */
export const remoteCacheOwnHolderV1=(holder:string):boolean=>holder.startsWith(policy.ownHolderPrefix);
