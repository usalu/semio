import {readEventSpansV1,listOriginsV1,readHeadV1,readNewestSnapshotV1,type FleetEventV1,type FleetManifestEntryV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
export const STORE="/Volumes/semio-store";
export type Ev=FleetEventV1&{o:string};
export async function load(){
 const snap=await readNewestSnapshotV1(STORE);
 if(!snap)throw Error("no snapshot");
 const events:Ev[]=[];
 for(const o of await listOriginsV1(STORE)){
  const head=await readHeadV1(STORE,o); if(!head)continue;
  const after=snap.cursors[o]??{segment:0,bytes:0};
  const r=await readEventSpansV1(STORE,o,after,undefined,head);
  for(const e of r.events)events.push({...e,o});
 }
 events.sort((a,b)=>a.hlc<b.hlc?-1:a.hlc>b.hlc?1:0);
 return {snap,events};
}
