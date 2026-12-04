/** 🧪 Exercise retained-lane refusal and release against shared fixture cases. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { evidence,exactLane } from "./rerun-retained-firefox.ts";
const root=resolve(import.meta.dir,"../../../../../../.."), base="/fixture", lane="original", digest="sha256:d0bfa4313d4622d42e923e24167cdc79b2b633abcceb982faf16bed2ba31866f";
const cases=JSON.parse(readFileSync(new URL("./retained-firefox-cases.json",import.meta.url),"utf8"));
for(const row of cases){
 let released=0, accepted=false;
 const receipt={version:1,mode:"root",consistent:true,liveRoot:root,snapshotRoot:`${base}/${lane}`,digest,files:row.manifest==="count"?2:1};
 const manifest={version:1,open:row.manifest==="open",entries:{a:["fingerprint","hash"]}};
 const laneReceipt=row.manifest==="receipt"?Buffer.from(JSON.stringify({...receipt,digest:"wrong"})):undefined;
 try { await exactLane(async()=>({lane:row.lane,busy:row.busy,release:()=>released++}),lane,async()=>evidence(Buffer.from(JSON.stringify(receipt)),Buffer.from(JSON.stringify(manifest)),base,lane,()=>row.manifest==="wrong"?"wrong":digest,laneReceipt)); accepted=true; } catch {}
 if(accepted!==row.accept || released!==1)throw Error(`Failed ${row.name}: accepted=${accepted} releases=${released}`);
}
if (!/^[A-Za-z0-9][A-Za-z0-9._-]{0,40}$/.test("full-d1204-firefox-v9-reactivation-b")) throw Error("Invalid browser tag");
console.log(`${cases.length} retained source cases passed`);
