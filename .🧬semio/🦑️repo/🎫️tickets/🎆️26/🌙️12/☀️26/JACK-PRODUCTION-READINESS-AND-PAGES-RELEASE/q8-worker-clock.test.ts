import {expect,test} from "bun:test";
import {Script,runInNewContext} from "node:vm";
import {Database} from "bun:sqlite";
import {shardWorkerSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import {classicShardWorkerSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/✂️worker-vm-source/🟦️.ts";
import fixture from "./q8-worker-clock-cases.json";

test("classic VM worker fixes the actual current clock and refuses shape drift",()=>{
 const original=shardWorkerSource(),source=classicShardWorkerSource(original);expect(original.split(fixture.declaration)).toHaveLength(2);expect(source).not.toContain(fixture.declaration);expect(()=>new Script(source)).not.toThrow();
 const line=source.split("\n").find(value=>value.startsWith("const operationClockUs ="));expect(line).toBeDefined();const measured=runInNewContext(line+" operationClockUs()") as bigint,db=new Database(":memory:");try{const oracle=db.query("select cast(? as integer)/1000 as micros").get("5000000") as {micros:number};expect(measured.toString()).toBe(fixture.expectedMicroseconds);expect(Number(measured)).toBe(oracle.micros)}finally{db.close()}
 expect(()=>classicShardWorkerSource(original.replace(fixture.declaration,""))).toThrow();expect(()=>classicShardWorkerSource(original+"\n"+fixture.declaration)).toThrow();
});
