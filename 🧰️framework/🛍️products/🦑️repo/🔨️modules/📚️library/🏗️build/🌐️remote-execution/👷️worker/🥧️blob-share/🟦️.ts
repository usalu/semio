import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🥧️ How many bytes of inputs a worker may keep by the free room of its disks: a share of what would be free without them on the fuller one, never less than the minimum; a disk that cannot be measured does not bound it. Pure.
 * @see ./🧪️tests/🟦️.ts, ./🧪️tests/🐍️.py */
export function remoteExecutionBlobShareBytesV1(input:Readonly<{cacheBytes:number;freeBytes:readonly (number|undefined)[]}>):number{
 const free=Math.min(...input.freeBytes.filter(bytes=>bytes!==undefined));
 return Math.max(schema.policy.minimumBytes,Math.floor((free+input.cacheBytes)*schema.policy.shareBasisPoints/10000));
}

