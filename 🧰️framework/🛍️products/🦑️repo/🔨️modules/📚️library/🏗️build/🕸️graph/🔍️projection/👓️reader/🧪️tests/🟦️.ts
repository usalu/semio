import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {judgeWorkerResultV1,message,PROJECTION_REFUSALS_V1,projectionRefusalV1} from "../🟦️.ts";

test("every refusal the reader throws is a listed code with an en and de text, and every listed code is thrown",()=>{
  const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");
  const used=new Set([...source.matchAll(/projectionRefusalV1\("([a-z-]+)"/g)].map(match=>match[1]).concat(["worker-status","current-status"]));
  expect([...used].sort()).toEqual(Object.keys(PROJECTION_REFUSALS_V1).sort());
  for(const row of Object.values(PROJECTION_REFUSALS_V1)){expect(row.en.length).toBeGreaterThan(0);expect(row.de.length).toBeGreaterThan(0);}
  expect(source.includes("Error(message")).toBe(false);
});

test("a refusal names its code and both texts and carries the worker error output",()=>{
  const error=projectionRefusalV1("worker-status",{head:"graph: declined"});
  expect(error.message.startsWith(message)).toBe(true);
  expect(error.message).toContain("[worker-status]");
  expect(error.message).toContain("Fehlerstatus");
  expect(error.message).toContain("graph: declined");
  expect(()=>projectionRefusalV1("unlisted")).toThrow();
});

const done=(status:number|null,stdout:string,stderr:string,signal:string|null=null)=>({status,signal,stdout,stderr});

test("a notice on stderr with exit 0 is an answer, not a failure",()=>{
  expect(judgeWorkerResultV1(done(0,"{\"version\":1}","graph: refreshed 3 projects"),75)).toEqual({kind:"answer",stdout:"{\"version\":1}"});
});

test("the agreed decline status with no answer takes the fallback even when the worker printed a notice",()=>{
  expect(judgeWorkerResultV1(done(75,"",""),75)).toEqual({kind:"decline"});
  expect(judgeWorkerResultV1(done(75,"","graph: the store is not ready"),75)).toEqual({kind:"decline"});
});

test("a nonzero exit or a signal fails with the stderr attached, and the decline status with an answer is not a decline",()=>{
  expect(()=>judgeWorkerResultV1(done(1,"","boom: details"),75,"current-status")).toThrow(/\[current-status\].*boom: details/s);
  expect(()=>judgeWorkerResultV1(done(null,"","killed","SIGKILL"),75)).toThrow(/\[worker-status\]/);
  expect(()=>judgeWorkerResultV1(done(75,"{}",""),75)).toThrow(/\[worker-status\]/);
});
