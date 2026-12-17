import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readSchedulerJournalV1,schedulerJournalSupersededV1,writeSchedulerJournalV1} from "../📓️journal/🟦️.ts";

test("the old scheduler of a hand-over stops writing the journal once a living successor wrote it, and a dead or older writer is no claim",()=>{
 const directory=mkdtempSync(join(tmpdir(),"journal-handover-")),path=join(directory,"j.json");
 try{
  const self={pid:111,startedMs:1000};
  expect(schedulerJournalSupersededV1(path,self)).toBe(false);
  writeSchedulerJournalV1(path,[],900,222);
  expect(schedulerJournalSupersededV1(path,self,()=>true),"written before this process started").toBe(false);
  writeSchedulerJournalV1(path,[],2000,222);
  expect(schedulerJournalSupersededV1(path,self,()=>true),"a living successor owns it").toBe(true);
  expect(schedulerJournalSupersededV1(path,self,()=>false),"its writer died").toBe(false);
  writeSchedulerJournalV1(path,[],2000,111);
  expect(schedulerJournalSupersededV1(path,self,()=>true),"own writes never supersede").toBe(false);
  expect(readSchedulerJournalV1(path,2500,5000)).toEqual([]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
