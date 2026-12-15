/** 💽️ Contract: what a running lane still owes and the host disk of a warden publication equal the native vectors written by the independent Python oracle of the host room.
 * @see ../../🟦️.ts `laneOwedBytesV1`, `laneHostDiskV1` */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import{requireTestToolV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import{laneHostDiskV1,laneOwedBytesV1}from"../../🟦️.ts";

const native=join(import.meta.dir,"../../../../../../../../🏃️process/🦀️cargo/🛤️native/🛤️lanes");
const vectors=JSON.parse(readFileSync(join(native,"🧪️tests/🧫️fixtures/💽️host-room.json"),"utf8")) as {owed:{name:string;expected:number;recorded:number|null;written:number|null;expect:number}[];host:{name:string;now:number;publication:Parameters<typeof laneHostDiskV1>[0];expect:{freeBytes:number;floorBytes:number}|null}[]};
const stale=(JSON.parse(readFileSync(join(native,"🧬️schema/🔣️.json"),"utf8")) as {definitions:{UnitCache:{const:{pool:{room:{publicationStaleMilliseconds:number}}}}}}).definitions.UnitCache.const.pool.room.publicationStaleMilliseconds;

test("what a running lane owes equals the native vectors and is never negative",()=>{
 for(const row of vectors.owed)expect(laneOwedBytesV1({expectedBytes:row.expected,...row.recorded===null?{}:{recordedBytes:row.recorded},...row.written===null?{}:{writtenBytes:row.written}}),row.name).toBe(row.expect);
});

test("the host disk of a publication equals the native vectors",()=>{
 for(const row of vectors.host)expect(laneHostDiskV1(row.publication,row.now,stale)??null,row.name).toEqual(row.expect);
});

test("the vectors equal the independent Python oracle",()=>{
 const run=spawnSync(requireTestToolV1("python"),[join(native,"🧪️tests/🚦️host-room/🐍️.py"),"check"],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
});
