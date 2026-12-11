import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const {isHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,evaluateHostCapacityV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts"));
const root=resolve(process.env.HOME!,"Library/Caches/semio/host-capacity/grants");
const snapshot=JSON.parse(readFileSync(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/capacity-audit.json"),"utf8"));
const proofs=new Map<string,any>();
for(const id of ["e85TIXbq1-wpxjVqlSzACQ","jX7190IrdMt0Kc5Jw_GrSA","vCUAgz3QUOm7AW7xTLD5Zw","Nfo1UxJu807RGTsbSuaZOg","urHoMr2dLs5MipPYTNhoHg","8Iq7itsdB4i6bwvyrdIm5w"]){
 const row=JSON.parse(readFileSync(resolve(root,id+".json"),"utf8")),stats=JSON.parse(readFileSync(resolve(root,id+".stats"),"utf8")),proof=stats.observedTree;
 console.log(JSON.stringify({id,valid:isHostCapacityV1("GrantStats",stats),owner:[row.pid,row.startMs,row.bootAtMs],proof,fields:Object.keys(stats)}));
 if(isHostCapacityV1("GrantStats",stats)&&proof&&["pid","startMs","bootAtMs"].every(key=>row[key]===proof[key]))proofs.set(id,proof);
}
const policy=readHostCapacityPolicyV1(JSON.parse(readFileSync(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),"utf8")).hostCapacity);
for(const reconstruct of [false,true]){const rows=snapshot.grants.map((row:any)=>{const proof=proofs.get(row.id);return reconstruct&&proof?{...row,observedTree:{...proof,megabytes:row.observedMegabytes}}:row;});const host=withUnmanagedHostV1(snapshot.host,rows);console.log(JSON.stringify({reconstruct,host,decision:evaluateHostCapacityV1(policy,host,rows,snapshot.waiters,snapshot.host.atMs)}));}
