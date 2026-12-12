import {readdirSync,statSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {noteFormerRootV1} from "../../👁️observation/🏚️relocation/🟨️.mjs";

/** 🛤️ The roots a fact recorded for one snapshot lane may have been recorded under: every other lane folder beside `laneRoot` (the folders of its base that are neither hidden nor locks) and the live checkout when it is named. */
export function snapshotLaneRootsV1(laneRoot:string,liveRoot?:string):readonly string[]{
 const lane=resolve(laneRoot),base=dirname(lane),roots:string[]=[];
 try{
  for(const name of readdirSync(base).sort()){
   if(name.startsWith(".")||name.endsWith(".lock"))continue;
   const path=join(base,name);
   if(path!==lane&&statSync(path).isDirectory())roots.push(path);
  }
 }catch{}
 if(liveRoot!==undefined&&resolve(liveRoot)!==lane)roots.push(resolve(liveRoot));
 return roots;
}

/** 🚚️ Teaches this process that the facts recorded under any other lane (or the live checkout) are about the tree of `laneRoot`, so the owner records, checkpoints and memo rows of one lane are checked by content under any other lane instead of being read as foreign paths. A root the relocation table cannot tell apart by text is refused there and stays foreign. Answers how many roots were accepted.
 * @see ../../👁️observation/🏚️relocation/🟨️.mjs `noteFormerRootV1` */
export function teachSnapshotLaneRootsV1(laneRoot:string,liveRoot?:string):number{
 let accepted=0;
 for(const former of snapshotLaneRootsV1(laneRoot,liveRoot))if(noteFormerRootV1(former,resolve(laneRoot)))accepted++;
 return accepted;
}
