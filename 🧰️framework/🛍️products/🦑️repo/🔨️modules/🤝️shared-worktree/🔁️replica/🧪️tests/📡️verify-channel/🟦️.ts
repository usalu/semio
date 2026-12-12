import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,existsSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {answerVerifyV1,askDaemonVerifyV1,takeVerifyRequestV1,type VerifyReportV1} from "../../🟦️.ts";

const report:VerifyReportV1={version:1,ok:true,checked:3,total:0,truncated:false,drift:[],summary:[],refusedTotal:0,refused:[]};

test("a verify request reaches the daemon once and its report comes back to the asker",async()=>{
 const worktree=mkdtempSync(join(tmpdir(),"verify-channel-"));
 try{
  expect(await takeVerifyRequestV1(worktree)).toBeUndefined();
  const asked=askDaemonVerifyV1(worktree,new AbortController().signal,10_000,20);
  let nonce:string|undefined;
  while((nonce=await takeVerifyRequestV1(worktree))===undefined)await new Promise(resolve=>setTimeout(resolve,10));
  expect(await takeVerifyRequestV1(worktree)).toBeUndefined();
  await answerVerifyV1(worktree,"another-nonce",{report:{...report,ok:false}});
  await answerVerifyV1(worktree,nonce,{report});
  expect(await asked).toEqual(report);
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

test("a failed daemon verify and a silent daemon both surface as errors and leave no request behind",async()=>{
 const worktree=mkdtempSync(join(tmpdir(),"verify-channel-"));
 try{
  const failed=askDaemonVerifyV1(worktree,new AbortController().signal,10_000,20);
  let nonce:string|undefined;
  while((nonce=await takeVerifyRequestV1(worktree))===undefined)await new Promise(resolve=>setTimeout(resolve,10));
  await answerVerifyV1(worktree,nonce,{error:"boom"});
  await expect(failed).rejects.toThrow("boom");
  await expect(askDaemonVerifyV1(worktree,new AbortController().signal,150,20)).rejects.toThrow("timed out");
  expect(existsSync(join(worktree,".cache","f","verify-request.json"))).toBe(false);
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

test("a verify request taken by a daemon that went away is posted again to the daemon that follows it",async()=>{
 const worktree=mkdtempSync(join(tmpdir(),"verify-channel-"));
 const lock=(pid:number)=>writeFileSync(join(worktree,".cache","f","daemon.lock"),JSON.stringify({version:1,pid,startMs:pid}));
 try{
  mkdirSync(join(worktree,".cache","f"),{recursive:true});
  lock(1);
  const asked=askDaemonVerifyV1(worktree,new AbortController().signal,10_000,20);
  let nonce:string|undefined;
  while((nonce=await takeVerifyRequestV1(worktree))===undefined)await new Promise(resolve=>setTimeout(resolve,10));
  lock(2);
  let again:string|undefined;
  while((again=await takeVerifyRequestV1(worktree))===undefined)await new Promise(resolve=>setTimeout(resolve,10));
  expect(again).toBe(nonce);
  await answerVerifyV1(worktree,again,{report});
  expect(await asked).toEqual(report);
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

test("the drift summary counts every row by kind and prefix, git internals below their directory",async()=>{
 const {driftSummaryV1}=await import("../../🧮️operations/🟦️.ts");
 const rows=[
  {path:".git/objects/00/aa",kind:"missing-local"},{path:".git/objects/01/bb",kind:"missing-local"},{path:".git/index",kind:"content"},
  {path:"src/a.ts",kind:"content"},{path:"src/b/c.ts",kind:"content"},{path:"top.txt",kind:"extra-local"},
 ] as const;
 expect(driftSummaryV1(rows)).toEqual([
  {kind:"content",prefix:".git",count:1},{kind:"content",prefix:"src",count:2},
  {kind:"extra-local",prefix:"top.txt",count:1},{kind:"missing-local",prefix:".git/objects",count:2},
 ]);
});
