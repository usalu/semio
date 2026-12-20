/** 🔢️ One entry of a slot as the version rule sees it: the slot it belongs to, when it was stored (server clock), when it was last read, whether it is current against the synchronized tree (verdict `live` or `grace` of the staleness judge), and the blobs it references. */
export type RemoteCacheVersionRowV1=Readonly<{slot:string;storedAt:number;accessed:number;current:boolean;refs:readonly number[]}>;

/** 🔢️ What the rule `versionsPerSlot` would do, counted and not done: slots seen, slots that hold more than one entry, entries kept and superseded, the blobs only superseded entries reference (with their bytes where measured, `unmeasuredBlobs` where not), the superseded entries read again after the entry that displaced them was stored and within `recentMilliseconds`, and the slots where the entry written last is not the one kept first (a worker behind the tree wrote after the current one). */
export type RemoteCacheVersionsV1=Readonly<{versionsPerSlot:number;atMs:number;slots:number;withHistory:number;kept:number;superseded:number;supersededBlobs:number;supersededBytes:number;unmeasuredBlobs:number;requestedAgain:number;laggingWrites:number}>;

/** 🔢️ Ranks the entries of every slot, the entries that are current against the tree first and then the latest stored, keeps the first `versionsPerSlot` of each and counts the rest: a worker that lags behind the tree writes an old version last, and the time of writing alone would let it push out the current entry. Pure and deterministic; the independent Python oracle judges the same rows.
 * @see ./🧪️tests/🐍️.py */
export function judgeRemoteCacheVersionsV1(rows:Iterable<RemoteCacheVersionRowV1>,input:Readonly<{versionsPerSlot:number;now:number;recentMilliseconds:number;sizeOf(ref:number):number}>):RemoteCacheVersionsV1{
 const slots=new Map<string,RemoteCacheVersionRowV1[]>();
 for(const row of rows){const list=slots.get(row.slot);if(list===undefined)slots.set(row.slot,[row]);else list.push(row);}
 const keep=Math.max(1,Math.floor(input.versionsPerSlot)),kept=new Set<number>(),superseded:RemoteCacheVersionRowV1[][]=[];
 let withHistory=0,keptCount=0,supersededCount=0,requestedAgain=0,laggingWrites=0;
 for(const list of slots.values()){
  if(list.length>1)withHistory++;
  const ranked=[...list].sort((left,right)=>Number(right.current)-Number(left.current)||right.storedAt-left.storedAt);
  const newest=list.reduce((best,row)=>row.storedAt>best.storedAt?row:best,list[0]!);
  if(list.length>1&&ranked[0]!==newest&&newest.storedAt>ranked[0]!.storedAt)laggingWrites++;
  const top=ranked.slice(0,keep),rest=ranked.slice(keep),displaced=top[top.length-1]!.storedAt;
  keptCount+=top.length;supersededCount+=rest.length;
  for(const row of top)for(const ref of row.refs)kept.add(ref);
  for(const row of rest)if(row.accessed>Math.max(row.storedAt,displaced)&&row.accessed>input.now-input.recentMilliseconds)requestedAgain++;
  if(rest.length>0)superseded.push(rest);
 }
 const only=new Set<number>();let bytes=0,unmeasured=0;
 for(const rest of superseded)for(const row of rest)for(const ref of row.refs){if(kept.has(ref)||only.has(ref))continue;only.add(ref);const size=input.sizeOf(ref);if(size<0)unmeasured++;else bytes+=size;}
 return Object.freeze({versionsPerSlot:keep,atMs:input.now,slots:slots.size,withHistory,kept:keptCount,superseded:supersededCount,supersededBlobs:only.size,supersededBytes:bytes,unmeasuredBlobs:unmeasured,requestedAgain,laggingWrites});
}
