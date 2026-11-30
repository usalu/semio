import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {REMOTE_CACHE_ORPHANS_V1,remoteCacheOrphanTrackedV1,remoteCacheOrphansDueV1} from "../🟦️.ts";

const path=join(import.meta.dir,"🧫️fixtures","🔣️.json"),fixture=JSON.parse(readFileSync(path,"utf8")) as {policy:typeof REMOTE_CACHE_ORPHANS_V1;due:{name:string;now:number;created:[string,number][]}[];tracked:{name:string;tracked:number}[]};
const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}),oracle=JSON.parse(run.stdout) as {due:string[][];tracked:boolean[]};

test("the declared orphan policy of the schema is the fixture policy",()=>{expect(JSON.parse(JSON.stringify(REMOTE_CACHE_ORPHANS_V1))).toEqual(fixture.policy);});

test("the independent oracle ran and answered every vector",()=>{expect(run.status).toBe(0);expect(oracle.due.length).toBe(fixture.due.length);expect(oracle.tracked.length).toBe(fixture.tracked.length);});

test("the due blobs of every vector equal the independent oracle",()=>{
 fixture.due.forEach((row,index)=>expect(remoteCacheOrphansDueV1(new Map(row.created),row.now),row.name).toEqual(oracle.due[index]!));
});

test("a blob is due exactly at its grace and never before, and a pass never exceeds the batch",()=>{
 const grace=fixture.policy.graceMs,hash="a".repeat(64);
 expect(remoteCacheOrphansDueV1(new Map([[hash,0]]),grace-1)).toEqual([]);
 expect(remoteCacheOrphansDueV1(new Map([[hash,0]]),grace)).toEqual([hash]);
 const many=new Map(Array.from({length:fixture.policy.batch+50},(_,index)=>[index.toString(16).padStart(64,"0"),index] as [string,number]));
 expect(remoteCacheOrphansDueV1(many,10*grace).length).toBe(fixture.policy.batch);
});

test("tracking stops at the declared maximum",()=>{
 fixture.tracked.forEach((row,index)=>expect(remoteCacheOrphanTrackedV1(row.tracked),row.name).toBe(oracle.tracked[index]!));
});
