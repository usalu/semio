/** 🛟️ Finds the latest put of this origin for each given path in the fleet journal and prints its blob, so a peer's overwrite can be taken back. Usage: bun recover-own-puts.ts <storeRoot> <origin> <segmentsBack> <path>... */
import {blobPathV1,readEventSpansV1,readHeadV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const [storeRoot,origin,back,...paths]=process.argv.slice(2) as [string,string,string,...string[]];
const head=(await readHeadV1(storeRoot,origin))!,wanted=new Set(paths),latest=new Map<string,{hlc:string;sha256?:string;operation:string}>();
let cursor={segment:Math.max(0,head.segment-Number(back)),bytes:0};
for(;;){
 const read=await readEventSpansV1(storeRoot,origin,cursor,1,head);
 for(const event of read.events)if(wanted.has(event.path))latest.set(event.path,{hlc:event.hlc,operation:event.operation,...event.sha256===undefined?{}:{sha256:event.sha256}});
 if(read.events.length===0&&read.cursor.segment===cursor.segment&&read.cursor.bytes===cursor.bytes)break;
 cursor=read.cursor;
 if(cursor.segment>head.segment||(cursor.segment===head.segment&&cursor.bytes>=head.bytes))break;
}
for(const path of paths){const hit=latest.get(path);console.log(JSON.stringify({path,...hit,blob:hit?.sha256===undefined?null:blobPathV1(storeRoot,hit.sha256)}));}
