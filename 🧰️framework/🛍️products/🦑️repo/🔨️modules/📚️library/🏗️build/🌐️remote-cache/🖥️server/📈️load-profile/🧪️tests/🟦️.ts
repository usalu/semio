import {expect,test} from "bun:test";
import {join} from "node:path";
import {createRemoteCacheLoadProfileV1,remoteCacheLoadLineV1,remoteCacheLoadPercentileV1,summariseRemoteCacheLoadV1,type RemoteCacheLoadSampleV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

type CaseV1={name:string;samples:RemoteCacheLoadSampleV1[];expected:unknown};
const model=():unknown[]=>JSON.parse(Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"..","🧬️schema","🔣️.json")]).stdout.toString());

/** 📈️ Contract: the summary of a window equals the vectors and the independent Python model, the line says it in both languages, and a window without requests says nothing.
 * @see ../🟦️.ts */
test("the summary of every case equals the vectors and the independent Python model",()=>{
 const oracle=model();
 for(const [index,row] of (vectors.cases as CaseV1[]).entries()){const own=summariseRemoteCacheLoadV1(row.samples);expect({name:row.name,own:JSON.parse(JSON.stringify(own))}).toEqual({name:row.name,own:row.expected});expect(JSON.parse(JSON.stringify(own))).toEqual(oracle[index]);}
});

test("a percentile is the upper edge of its bucket but never above the largest value",()=>{
 expect(remoteCacheLoadPercentileV1([],95)).toBe(0);
 expect(remoteCacheLoadPercentileV1([3],50)).toBe(3);
 expect(remoteCacheLoadPercentileV1([1,2,3,4,6,12,30,60,120,700],95)).toBe(700);
 expect(remoteCacheLoadPercentileV1([40000,45000],50)).toBe(45000);
});

test("one line per window in English and German, nothing for a quiet window, and a failing report never reaches a request",()=>{
 let at=1_000_000;const lines:string[]=[];
 const profile=createRemoteCacheLoadProfileV1({report:line=>lines.push(line),now:()=>at,windowMilliseconds:60000});
 profile.flush();expect(lines).toEqual([]);
 profile.observe({klass:"read",milliseconds:12,waitedMilliseconds:0,status:200,active:3,queued:0});
 profile.observe({klass:"write",milliseconds:900,waitedMilliseconds:300,status:503,active:9,queued:4});
 expect(lines).toEqual([]);
 at+=61000;profile.observe({klass:"health",milliseconds:1,waitedMilliseconds:0,status:200,active:1,queued:0});
 expect(lines.length).toBe(1);expect(lines[0]).toContain("load profile of 61 s: 2 request(s)");expect(lines[0]).toContain("Lastprofil von 61 s: 2 Anfrage(n)");expect(lines[0]).toContain("503:1");
 profile.flush();expect(lines.length).toBe(2);expect(lines[1]).toContain("1 request(s)");
 const broken=createRemoteCacheLoadProfileV1({report:()=>{throw Error("closed");},now:()=>at,windowMilliseconds:1});
 broken.observe({klass:"read",milliseconds:1,waitedMilliseconds:0,status:200,active:1,queued:0});at+=5;
 expect(()=>broken.observe({klass:"read",milliseconds:1,waitedMilliseconds:0,status:200,active:1,queued:0})).not.toThrow();
 expect(remoteCacheLoadLineV1(summariseRemoteCacheLoadV1([]),60)).toContain("0 request(s)");
});
