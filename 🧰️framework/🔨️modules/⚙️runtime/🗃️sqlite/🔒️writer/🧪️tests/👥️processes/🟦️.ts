import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {isSqliteBusyV1,openSqliteSharedV1,retrySqliteBusyV1,withSqliteWriteV1} from "../../🟦️.ts";

const writes=150;

test("A Bun writer and an independent Python writer contend for one database: every increment lands, no busy error surfaces and the mode is WAL",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"sqlite-writers-")),file=join(directory,"counter.sqlite");
 try{
  const db=openSqliteSharedV1(file);
  db.exec("CREATE TABLE counter(value INTEGER NOT NULL); INSERT INTO counter VALUES(0)");
  expect(db.query<{journal_mode:string},[]>("PRAGMA journal_mode").get()?.journal_mode).toBe("wal");
  const python=Bun.spawn([testPythonV1(),"-I",join(import.meta.dir,"🐍️.py"),file,String(writes),"30"],{stdout:"pipe",stderr:"pipe"});
  const second=openSqliteSharedV1(file);let waits=0;
  for(let index=0;index<writes;index++)withSqliteWriteV1(second,()=>{second.exec("UPDATE counter SET value=value+1");},{onWait:()=>{waits++;}});
  expect(await python.exited,await new Response(python.stderr).text()).toBe(0);
  expect(db.query<{value:number},[]>("SELECT value FROM counter").get()?.value).toBe(writes*2);
  second.close();db.close();
  expect(waits).toBeGreaterThanOrEqual(0);
 }finally{rmSync(directory,{recursive:true,force:true});}
},60_000);

test("A held write lock is retried within the declared bound and then thrown as the typed busy error",()=>{
 const directory=mkdtempSync(join(tmpdir(),"sqlite-bound-")),file=join(directory,"held.sqlite");
 try{
  const holder=openSqliteSharedV1(file),waiter=openSqliteSharedV1(file);
  holder.exec("CREATE TABLE t(x)");holder.exec("BEGIN IMMEDIATE");
  let caught:unknown;const began=Date.now();
  try{withSqliteWriteV1(waiter,()=>{},{deadlineMilliseconds:600});}catch(error){caught=error;}
  expect(isSqliteBusyV1(caught)).toBe(true);expect(Date.now()-began).toBeGreaterThanOrEqual(550);
  holder.exec("COMMIT");expect(()=>withSqliteWriteV1(waiter,()=>{})).not.toThrow();
  expect(retrySqliteBusyV1(()=>7)).toBe(7);
  holder.close();waiter.close();
 }finally{rmSync(directory,{recursive:true,force:true});}
},30_000);
