import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {SEALED_FALLBACK_ENV_V1,sealedFallbackWireV1} from "../../../🏛️sealed/🥀️fallback/🟦️.ts";
import {PassThrough} from "node:stream";
import {snapshotStaleHoldV1,snapshotStaleJudgedV1,snapshotStaleLinesV1,snapshotStaleOfV1} from "../🟦️.ts";

const ajv=new Ajv({strict:false}),document=ajv.compile({...schema,$ref:"#/definitions/Document",$schema:undefined} as never);
const environment=(on:boolean)=>on?{[SEALED_FALLBACK_ENV_V1]:sealedFallbackWireV1(fixture.fallback.digest,fixture.fallback.promotedAtMs,fixture.fallback.rows)}:{};

for(const row of fixture.cases)test("stale verdict: "+row.name,()=>{
 const stale=snapshotStaleOfV1({operation:row.operation,verdict:row.verdict as never,digest:"sha256:eb6a201c486e",environment:environment(row.fallback),nowMs:fixture.nowMs});
 expect(stale===undefined?null:JSON.parse(JSON.stringify(stale))).toEqual(row.stale as never);
 if(stale===undefined)return;
 expect(document(stale),JSON.stringify(document.errors)).toBe(true);
 for(const language of ["en","de"] as const){
  const text=snapshotStaleLinesV1(language,stale).join("\n");
  expect(text).toContain("78");
  expect(text.toLowerCase()).not.toMatch(/\bpassed\b|\bbestanden\b/u);
  for(const blocker of stale.implementation?.blockers??[])expect(text).toContain(blocker.path);
 }
});

test("a malformed fallback is no fallback",()=>{
 const stale=snapshotStaleOfV1({operation:["test-file"],verdict:{kind:"void",used:1,changed:["a"]},digest:"d",environment:{[SEALED_FALLBACK_ENV_V1]:"{"},nowMs:1});
 expect(stale?.implementation).toBeUndefined();
});

test("the child's verdict lines are held back and the rest is forwarded at once",async()=>{
 const source=new PassThrough(),sink=new PassThrough(),held:string[]=[],seen:string[]=[];
 sink.on("data",chunk=>seen.push(String(chunk)));
 snapshotStaleHoldV1(source,sink,held);
 source.write("bun test\npassed  a.ts (1 s)\n 4 pass\n 0 fail\nRan 4 te");source.end("sts\ntest-file: 1 passed, 0 failed\n");
 await new Promise(done=>setImmediate(done));
 expect(seen.join("")).toBe("bun test\n 0 fail\nRan 4 tests\n");
 expect(held.join("")).toBe("passed  a.ts (1 s)\n 4 pass\ntest-file: 1 passed, 0 failed\n");
 expect(snapshotStaleJudgedV1(["test-file"])).toBe(true);expect(snapshotStaleJudgedV1(["run"])).toBe(false);
});
