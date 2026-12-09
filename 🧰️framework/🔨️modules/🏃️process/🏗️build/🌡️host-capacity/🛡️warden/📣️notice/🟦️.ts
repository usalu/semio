import {appendFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {RUN_RECORD_POLICY_V1,readRunRecordV1} from "../../../📜️run-record/🟦️.ts";

const idPattern=new RegExp(RUN_RECORD_POLICY_V1.idPattern,"u");

/** 📣️ Writes the end of a victim into the output of its own run: every run folder of `directories` (the runs folders of the workspaces) whose record is still running and names one of `pids` as its process gets the lines of the verdict in every language appended to its output log, so a run the warden ended, the door itself included, never ends without a message (the parent that tells the death of a child cannot tell the death of the door). Answers the run folders written to; never throws.
 * @see ../🔁️loop/🟦️.ts
 * @see ../🧪️tests/📣️notice/🟦️.test.ts */
export function noticeWardenEndInRunsV1(directories:readonly string[],pids:readonly number[],lines:readonly string[]):readonly string[]{
 const wanted=new Set(pids),written:string[]=[];
 for(const directory of directories){
  let names:string[]=[];
  try{names=readdirSync(directory);}catch{continue;}
  for(const name of names){
   const match=idPattern.exec(name);
   if(match===null||!wanted.has(Number(match[1])))continue;
   const folder=join(directory,name),record=readRunRecordV1(folder);
   if(record===null||record.state!=="running"||!wanted.has(record.pid))continue;
   try{appendFileSync(join(folder,RUN_RECORD_POLICY_V1.outputFile),`\n${lines.join("\n")}\n`);written.push(folder);}catch{}
  }
 }
 return written;
}
