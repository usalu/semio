import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧽️ When the creator of a blob offers it back and how much it follows (single source: the sibling schema document, definition `Orphans`). */
export type RemoteCacheOrphanPolicyV1=Readonly<{version:1;graceMs:number;throttleMs:number;batch:number;maximumTracked:number}>;
/** 🧽️ The declared orphan policy of the schema. */
export const REMOTE_CACHE_ORPHANS_V1:RemoteCacheOrphanPolicyV1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Orphans.const)) as RemoteCacheOrphanPolicyV1);

/** 🧽️ The blobs that no entry claimed within `graceMs` of their creation, oldest first and at most `batch`; pure, so a store and an independent oracle agree on the same table.
 * @see https://developers.google.com/remote-apis/reference */
export function remoteCacheOrphansDueV1(created:ReadonlyMap<string,number>,nowMs:number,policy:RemoteCacheOrphanPolicyV1=REMOTE_CACHE_ORPHANS_V1):readonly string[]{
 const due:(readonly [string,number])[]=[];
 for(const row of created)if(nowMs-row[1]>=policy.graceMs)due.push(row);
 return due.sort((left,right)=>left[1]-right[1]||(left[0]<right[0]?-1:1)).slice(0,policy.batch).map(row=>row[0]);
}

/** 🧽️ Whether a new blob is still followed: a store tracks at most `maximumTracked` unclaimed blobs. */
export const remoteCacheOrphanTrackedV1=(tracked:number,policy:RemoteCacheOrphanPolicyV1=REMOTE_CACHE_ORPHANS_V1):boolean=>tracked<policy.maximumTracked;
