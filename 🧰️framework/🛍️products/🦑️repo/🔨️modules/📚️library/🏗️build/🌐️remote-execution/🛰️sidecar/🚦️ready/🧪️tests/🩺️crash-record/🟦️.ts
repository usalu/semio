/** 🩺️ Laws: a readiness role that crashes before its loop runs keeps its record fresh and honest (backoff, loop-failed, both languages); a missing record is never invented. */
import{expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{publishReadyCrashV1}from"../../💓️beat/📖️watch-status/🟦️.ts";

test("the record of a crashed readiness role is renewed as backoff with the loop-failed refusal; a missing record stays missing",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"ready-crash-")),file=join(directory,"ready.json");
 try{
  expect(await publishReadyCrashV1(file,{atMs:5000,code:1,count:3,seconds:300})).toBe(false);
  writeFileSync(file,JSON.stringify({version:1,origin:"g1-m06",state:"waiting",ready:false,stage:"native",updatedMs:1,refusal:null}));
  expect(await publishReadyCrashV1(file,{atMs:5000,code:1,count:3,seconds:300})).toBe(true);
  const record=JSON.parse(readFileSync(file,"utf8"));
  expect(record).toMatchObject({origin:"g1-m06",stage:"native",state:"backoff",ready:false,updatedMs:5000,nextAttemptMs:305000,refusal:{code:"loop-failed"}});
  expect(record.refusal.en).toContain("status 1");expect(record.refusal.en).toContain("300 seconds");expect(record.refusal.en).toContain("try 3");
  expect(record.refusal.de).toContain("Versuch 3");
  writeFileSync(file,"not json");
  expect(await publishReadyCrashV1(file,{atMs:6000,code:1,count:4,seconds:300})).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
