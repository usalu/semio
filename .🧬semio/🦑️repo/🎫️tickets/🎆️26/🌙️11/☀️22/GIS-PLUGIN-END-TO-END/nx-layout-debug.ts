import {pinHostFreeBytesForSizingV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";pinHostFreeBytesForSizingV1(200*1073741824);
import * as owner from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🟦️.ts";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🔣️.json";
const api=(owner as any).readNxGraphCurrentArtifactObservationV1;
const only=process.argv[2];
for(const [i,row] of (fixture as any).currentArtifactObservations.entries()){
 if(only!==undefined&&String(i)!==only)continue;
 try{api(row.root,row.intent,structuredClone(row.observation));console.log(i,row.name,"ok accepted=",row.accepted);}catch(e){console.log(i,row.name,"THROW accepted=",row.accepted,String((e as Error).message).slice(0,200));}
}
const row=(fixture as any).currentArtifactObservations[1];
const plan=(owner as any).readNxGraphCurrentMaintenanceIntentV1(row.root,row.intent);
const h=row.observation.host;
console.log("plan.hostDirectory",plan.hostDirectory,"obs host dir",h.directory,"root",h.root);
console.log("policy",JSON.stringify(h.policy));
console.log("backing",JSON.stringify(h.backing),"jb",JSON.stringify(h.journal.backing));
console.log("targets",plan.targets.map((t:any)=>t.role+" "+t.directory));
const g=plan.targets.find((t:any)=>t.role==="graph");
console.log("plan graph",JSON.stringify(g.ledger.policy),g.directory,g.root,g.maximumPhysicalBytes,g.filesystemBytes);
const im=row.observation.images[0];
console.log("obs img",im.directory,im.root,JSON.stringify(im.policy),JSON.stringify(im.backing),JSON.stringify(im.journal.backing));
console.log("obs dir",row.observation.directory, "operation",row.observation.operation);
