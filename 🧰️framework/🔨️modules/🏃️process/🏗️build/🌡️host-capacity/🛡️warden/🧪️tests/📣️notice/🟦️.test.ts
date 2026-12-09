/** 📣️ Law test of the notice of the host warden: the end of a victim is written into the output of its own run, the door itself included, and into no other run.
 * @see ../../📣️notice/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {noticeWardenEndInRunsV1} from "../../📣️notice/🟦️.ts";
import {RUN_RECORD_POLICY_V1,runIdV1} from "../../../../📜️run-record/🟦️.ts";

const policy=RUN_RECORD_POLICY_V1;
const open=(runs:string,pid:number,state:"running"|"finished"):string=>{
 const id=runIdV1(Date.UTC(2026,11,6,17,0,0),pid,"abc123"),folder=join(runs,id);
 mkdirSync(folder,{recursive:true});
 writeFileSync(join(folder,policy.recordFile),JSON.stringify({version:1,id,command:"repo cargo",pid,startedAtMs:1,state}));
 return folder;
};

test("the end of a door is written into the output of its own running run only, in every language",()=>{
 const runs=mkdtempSync(join(tmpdir(),"warden-notice-"));
 try{
  const door=open(runs,4242,"running"),other=open(runs,4343,"running"),done=open(runs,4242+1,"finished");
  const written=noticeWardenEndInRunsV1([runs,join(runs,"missing")],[4242,4244],["en line","de Zeile"]);
  expect(written).toEqual([door]);
  expect(readFileSync(join(door,policy.outputFile),"utf8")).toBe("\nen line\nde Zeile\n");
  expect(existsSync(join(other,policy.outputFile))).toBe(false);
  expect(existsSync(join(done,policy.outputFile))).toBe(false);
 }finally{rmSync(runs,{recursive:true,force:true});}
});
