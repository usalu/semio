import {gcBoundV1,measureGcV1,planGcV1,applyGcV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts";
const root=process.argv[2],apply=process.argv[3]==="apply",now=Date.now();
const input=measureGcV1(root,0,now);const volume=input.volumeBytes;
const measured={...input,capacityBytes:volume};
const plan=planGcV1(measured);
console.log(JSON.stringify({volume,free:input.freeBytes,bound:gcBoundV1(volume),lanes:input.lanes.map(l=>({id:l.id,gib:+(l.bytes/2**30).toFixed(2),live:l.live,held:l.held,retained:l.retained,idleMin:Math.round((now-l.lastUsedMs)/60000)})),plan}));
if(apply)console.log(JSON.stringify(applyGcV1(root,plan,now)));
