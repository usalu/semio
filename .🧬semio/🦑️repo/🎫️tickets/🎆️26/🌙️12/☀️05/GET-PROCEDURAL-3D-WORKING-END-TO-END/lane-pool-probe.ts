import {readPoolV1,planSpaceEvictionV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
const root=process.env.HOME+"/.l/3f08/x/p-16c1dec9/m/u",now=Date.now(),pool=readPoolV1(root,now);
console.log(JSON.stringify(pool.map(l=>({id:l.id,product:l.product,claimed:l.claimed,held:l.held,retained:l.retained,recent:l.recent,bytes:l.bytes,idleMin:Math.round((now-l.lastUsedMs)/60000)})),null,1));
console.log(planSpaceEvictionV1(pool));
