/** 🧪️ Contract: a new lane that fits the image alone waits for running lanes, one that can never fit is refused, one that fits is placed; equal to the native room vectors and an independent Python oracle.
 * @see ../../🟦️.ts `lanePoolVerdictV1` */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import{requireTestToolV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import{lanePoolVerdictV1}from"../../🟦️.ts";

const fixture=join(import.meta.dir,"../../../../../../../../🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🧫️fixtures/🧱️room.json");
type Row={name:string;wantedBytes:number;keptBytes:number;reclaimableBytes:number;capacityBytes:number;freeBytes:number|null;expect:string};

test("the pool verdict of a new lane equals the native room vectors",()=>{
 const rows=(JSON.parse(readFileSync(fixture,"utf8")) as {verdict:Row[]}).verdict;
 expect(new Set(rows.map(row=>row.expect))).toEqual(new Set(["place","wait","refuse"]));
 for(const row of rows)expect(lanePoolVerdictV1(row),row.name).toBe(row.expect);
});

test("the room vectors equal an independent Python oracle",()=>{
 const oracle=join(import.meta.dir,"🐍️.py");
 const run=spawnSync(requireTestToolV1("python"),[oracle,fixture],{encoding:"utf8"});
 expect(run.status,run.stdout+run.stderr).toBe(0);
});
