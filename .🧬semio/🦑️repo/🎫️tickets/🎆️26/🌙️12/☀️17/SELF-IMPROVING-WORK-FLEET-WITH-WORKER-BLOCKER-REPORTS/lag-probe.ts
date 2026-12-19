/** 🔎️ Reads the live store of the fleet and prints, per attested origin, the distance to the heads, the verdict of the snapshot-on-lag rules and what the newest snapshot saves it. Input script of the ticket: `bun lag-probe.ts [storeRoot]`. */
import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {lagJoinersV1,LAG_SNAPSHOT_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗜️compaction/🧲️lag-snapshot/🟦️.ts";
import {listSnapshotsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗜️compaction/🟦️.ts";
import {listOriginsV1,readHeadV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const store=process.argv[2]??"/Users/Shared/semio-store",now=Date.now(),heads=new Map<string,Awaited<ReturnType<typeof readHeadV1>>>();
for(const origin of await listOriginsV1(store))heads.set(origin,await readHeadV1(store,origin));
const attestations:Record<string,{wallMs:number;cursors:Record<string,{segment:number;bytes:number}>;queue:{incoming:number}}>={};
for(const origin of readdirSync(join(store,"v1","origins"))){try{const row=JSON.parse(readFileSync(join(store,"v1","origins",origin,"attest.json"),"utf8"));attestations[origin]={wallMs:row.wallMs,cursors:row.cursors,queue:{incoming:row.queue?.incoming??0}};}catch{}}
const newest=(await listSnapshotsV1(store))[0];
const rows=lagJoinersV1({self:"probe",nowMs:now,attestations,heads:heads as never,newest,samples:new Map()},{...LAG_SNAPSHOT_POLICY_V1,attestFreshMilliseconds:7*86_400_000});
console.log(JSON.stringify({policy:{lagEvents:LAG_SNAPSHOT_POLICY_V1.lagEvents,catchUpMinutes:LAG_SNAPSHOT_POLICY_V1.catchUpMinutes},newest:newest===undefined?null:{file:newest.file,ageMinutes:Math.round((now-newest.mtimeMs)/60000)},rows:rows.filter(row=>row.behindEvents>1000).map(row=>({origin:row.origin,behind:row.behindEvents,saves:row.newestSavesEvents,verdict:row.verdict}))},null,1));
