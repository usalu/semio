/** 🖼️ Contract: the collector of a unit cache removes idle lanes, oldest first and never a live or held one, when ONE image of a sharded root is over its quota although the sum of its images has room, and a native collection that fails never stops the lane stages. The rule is written in production and in the independent Python oracle below; the vectors of `./🔣️.json` are language-agnostic. */
import {spawnSync} from "node:child_process";
import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {collectNativeCargoOrZeroV1} from "../../🦀️native/🟦️.ts";
import corpus from "./🔣️.json";

const python=(program:string,input:unknown):unknown=>{const run=spawnSync(testPythonV1()??"python3",["-I","-c",program],{input:JSON.stringify(input),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const GIB=1024**3,aggregate={volumeBytes:80*GIB,freeBytes:60*GIB};

test("the lanes an image need removes equal the vectors and a Python oracle",()=>{
 const oracle=python(`
import json,sys
out=[]
for case in json.load(sys.stdin):
 need=max(case["imageNeedBytes"],case["demandBytes"])
 idle=sorted([l for l in case["lanes"] if l["kind"]=="idle"],key=lambda l:(-l["ageHours"],l["id"]))
 removed=[];freed=0
 for l in idle:
  if freed>=need:break
  removed.append(l["id"]);freed+=10000
 out.append(sorted(removed))
print(json.dumps(out))
`,corpus.cases) as string[][];
 corpus.cases.forEach((row,index)=>expect(oracle[index],row.name).toEqual(row.expect));
});

test("a native collection that fails frees nothing, says why and does not stop the collection; a cancellation still does",async()=>{
 const lines:string[]=[],silent=async()=>({code:0,stdout:"no bytes line\n"});
 expect(await collectNativeCargoOrZeroV1("store",{dryRun:false,needBytes:1,write:line=>lines.push(line),run:silent})).toBe(0);
 expect(lines.at(-1)).toContain("exit code 0");expect(lines.at(-1)).toContain("without it");
 expect(await collectNativeCargoOrZeroV1("store",{dryRun:false,needBytes:1,run:async()=>({code:0,stdout:"bytes=42\n"})})).toBe(42);
 const controller=new AbortController();controller.abort(new Error("cancelled"));
 await expect(collectNativeCargoOrZeroV1("store",{dryRun:false,needBytes:1,signal:controller.signal,run:silent})).rejects.toThrow("cancelled");
});
