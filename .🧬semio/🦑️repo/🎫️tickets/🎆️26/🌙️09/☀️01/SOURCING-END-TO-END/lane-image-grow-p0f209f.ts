import{join}from"node:path";
import{ensureLaneImageV1,laneImagePortsV1,reclaimIdleLaneImageCommitmentV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
import{laneAffinityV1,readLaneV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import{tryClaimV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
const root="/Users/ueli/Documents/semio/.cache/b/r/m/u",id="p0f209f",record=readLaneV1(root,id);
const affinity=laneAffinityV1(record?.workspace,record?.crateKey);
const ports=await laneImagePortsV1(root,undefined,undefined,affinity);
if(ports===undefined)throw Error("[lane-grow] no image ports");
const claim=tryClaimV1(join(root,UNIT_CACHE_POLICY_V1.layout.locks),"lane-"+id);
if(!claim)throw Error("[lane-grow] lane claimed by another process");
try{
 const layoutHolders=await ports.holders?.({mountPoint:join(root,"l",id)} as never);
 console.log("[lane-grow] holders",layoutHolders);
 if(layoutHolders!==undefined&&layoutHolders>0)throw Error("[lane-grow] held");
 const first=await ensureLaneImageV1(root,id,ports);console.log("[lane-grow] first",JSON.stringify(first));
 if(first.detail?.includes("budget"))console.log("[lane-grow] reclaimed",JSON.stringify(await reclaimIdleLaneImageCommitmentV1(root,ports,Date.now())));
 console.log("[lane-grow] outcome",JSON.stringify(await ensureLaneImageV1(root,id,ports)));
}finally{claim.release();}
