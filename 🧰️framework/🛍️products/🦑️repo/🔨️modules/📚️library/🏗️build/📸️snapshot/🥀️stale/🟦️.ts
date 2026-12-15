import {appendFileSync,mkdirSync,readFileSync,renameSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {isAbsolute} from "node:path";
import type {SnapshotPolicyV1} from "../🪨️lane-store/🟦️.ts";

const suffix=".stale.jsonl";
const clean=(path:unknown):path is string=>typeof path==="string"&&!isAbsolute(path)&&!/[\\:\0]/u.test(path)&&path.split("/").every(part=>part!==""&&part!=="."&&part!=="..");

/** 🥀️ Where the base keeps the paths a command verdict declared stale: one JSON line per verdict, `{"paths":[...]}`. */
export const snapshotStalePathV1=(base:string,limits:Pick<SnapshotPolicyV1,"incremental">):string=>join(base,limits.incremental.lane+suffix);

/** ✍️ Records the paths a `void` verdict found different from the held snapshot, so the very next acquire verifies them against the live tree whatever the journal says. Appends one line, so concurrent verdicts never lose each other. */
export function snapshotStaleRecordV1(base:string,changed:readonly string[],limits:Pick<SnapshotPolicyV1,"incremental">):void{
 const paths=changed.filter(clean);
 if(!paths.length)return;
 const file=snapshotStalePathV1(base,limits);
 mkdirSync(dirname(file),{recursive:true});
 appendFileSync(file,JSON.stringify({paths})+"\n");
}

/** 📖️ Reads the recorded stale paths without consuming them: the lines (to settle exactly them later) and the clean paths. */
export function snapshotStaleReadV1(base:string,limits:Pick<SnapshotPolicyV1,"incremental">):Readonly<{lines:readonly string[];paths:ReadonlySet<string>}>{
 let text:string;
 try{text=readFileSync(snapshotStalePathV1(base,limits),"utf8");}catch{return {lines:[],paths:new Set()};}
 const lines:string[]=[],paths=new Set<string>();
 for(const line of text.split("\n")){
  if(line==="")continue;
  lines.push(line);
  try{const row=JSON.parse(line) as {paths?:unknown};if(Array.isArray(row.paths))for(const path of row.paths)if(clean(path))paths.add(path);}catch{}
 }
 return {lines,paths};
}

/** ✅️ Drops exactly the lines an advance verified. The file is renamed away first and the lines it did not take are appended back, so a verdict recorded meanwhile lands in a new file and is kept. */
export function snapshotStaleSettleV1(base:string,limits:Pick<SnapshotPolicyV1,"incremental">,taken:readonly string[]):void{
 if(!taken.length)return;
 const file=snapshotStalePathV1(base,limits),away=`${file}.${process.pid}.settling`;
 try{renameSync(file,away);}catch{return;}
 try{
  const held=new Set(taken),rest=readFileSync(away,"utf8").split("\n").filter(line=>line!==""&&!held.has(line));
  if(rest.length)appendFileSync(file,rest.join("\n")+"\n");
 }finally{rmSync(away,{force:true});}
}
