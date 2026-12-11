/** 🕰️ Lists every journal event of one path across all origins in the last segments, oldest first. Usage: bun path-history.ts <storeRoot> <segmentsBack> <path> */
import {listOriginsV1,readEventSpansV1,readHeadV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const [storeRoot,back,path]=process.argv.slice(2) as [string,string,string],rows:string[]=[];
for(const origin of await listOriginsV1(storeRoot)){
 const head=await readHeadV1(storeRoot,origin);if(!head)continue;
 let cursor={segment:Math.max(0,head.segment-Number(back)),bytes:0};
 for(;;){
  const read=await readEventSpansV1(storeRoot,origin,cursor,1,head).catch(()=>undefined);
  if(read===undefined){cursor={segment:cursor.segment+1,bytes:0};if(cursor.segment>head.segment)break;continue;}
  for(const event of read.events)if(event.path===path)rows.push(`${event.hlc} ${origin} ${event.operation} ${event.sha256??""} ${event.bytes??""}`);
  if(read.cursor.segment===cursor.segment&&read.cursor.bytes===cursor.bytes)break;
  cursor=read.cursor;
  if(cursor.segment>head.segment||(cursor.segment===head.segment&&cursor.bytes>=head.bytes))break;
 }
}
for(const row of rows.sort().slice(-25))console.log(row);
