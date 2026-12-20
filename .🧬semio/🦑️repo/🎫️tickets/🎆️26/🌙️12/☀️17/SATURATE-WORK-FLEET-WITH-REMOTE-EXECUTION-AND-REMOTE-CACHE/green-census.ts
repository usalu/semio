import {greenReceiptsV1,greenTripleV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {greenContractsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
const store=process.env.SEMIO_FLEET_STORE_ROOT!,triple=greenTripleV1()!,need=greenContractsV1(process.cwd())!;
console.log("triple",triple);console.log("need",JSON.stringify(need,null,1));
for(const r of greenReceiptsV1(store,triple)){
 const diff=Object.keys(need).filter(k=>r.contracts[k]!==need[k]);
 console.log(new Date(r.publishedAtMs).toISOString(),r.signature.origin,r.binary.sha256.slice(0,8),"smoke",r.smoke.help&&r.smoke.toolDispatch,"differs",diff.length?diff.join(","):"NONE");
}
