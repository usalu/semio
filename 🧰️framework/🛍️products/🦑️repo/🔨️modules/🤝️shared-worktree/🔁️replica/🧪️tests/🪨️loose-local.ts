/** 🪨️ Contract: a kept pack that only this machine holds absorbs the queued loose objects it holds, so the apply writes no copy of them and reads no blob; a pack without `.keep`, a pack of the fleet register and a pack the consolidator may retire absorb nothing, and a local pack never drains.
 * @see ../🪨️loose-drain/🟦️.ts
 * @see ./🧫️fixtures/🪨️loose-drain.json */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {absorbLooseV1,absorbQueuedLooseV1,drainLooseStepV1,localWitnessStemsV1} from "../🪨️loose-drain/🟦️.ts";
import {closeReplicaV1,enqueueId,openReplicaV1,seedV1,type ReplicaOptionsV1} from "../🟦️.ts";
import {authorisePacksV1} from "../🧷️packgate/🟦️.ts";

const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),`loose-local-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const oidOf=(text:string):string=>createHash("sha1").update(text).digest("hex");
const loosePath=(oid:string):string=>`.git/objects/${oid.slice(0,2)}/${oid.slice(2)}`;

/** 🧪️ A version 2 pack index that lists `oids` (fan-out, sorted names, CRC and offset tables, two trailer checksums): enough for the reader that decides what a pack holds. */
const indexOf=(oids:readonly string[]):Buffer=>{
 const sorted=[...oids].sort(),fanout=Buffer.alloc(1024);
 for(let first=0;first<256;first++)fanout.writeUInt32BE(sorted.filter(oid=>parseInt(oid.slice(0,2),16)<=first).length,first*4);
 return Buffer.concat([Buffer.from([0xff,0x74,0x4f,0x63,0,0,0,2]),fanout,...sorted.map(oid=>Buffer.from(oid,"hex")),Buffer.alloc(sorted.length*8),Buffer.alloc(40)]);
};
const writePack=(root:string,stem:string,oids:readonly string[],files:readonly("pack"|"idx"|"keep")[]=["pack","idx","keep"]):void=>{
 const directory=join(root,".git","objects","pack");mkdirSync(directory,{recursive:true});
 for(const extension of files)writeFileSync(join(directory,`${stem}.${extension}`),extension==="idx"?indexOf(oids):"pack");
};
const options=async(label:string):Promise<ReplicaOptionsV1>=>{
 const worktree=temp(label),store=temp(`${label}-store`),code=temp(`${label}-code`);
 mkdirSync(join(code,"x"),{recursive:true});writeFileSync(join(code,"x","🟦️.ts"),"export const a=1;\n");
 const result:ReplicaOptionsV1={worktree,storeRoot:store,originId:"g1-m01",groupId:"g1",codeRoot:code,pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100};
 writeFileSync(join(worktree,"seed.txt"),"seed\n");await seedV1(result);
 return result;
};

test("a kept pack that only this machine holds absorbs the queued loose objects it holds and nothing else",async()=>{
 const held=oidOf("held"),other=oidOf("other"),unkept=oidOf("unkept"),setup=await options("local");
 writePack(setup.worktree,"pack-local",[held]);
 writePack(setup.worktree,"pack-unkept",[unkept],["pack","idx"]);
 const replica=await openReplicaV1(setup);
 try{
  expect(await localWitnessStemsV1(replica)).toEqual(["pack-local"]);
  const entry=(oid:string):void=>{replica.manifest.set(loosePath(oid),{hlc:"1797000000000-000000-g1-server",operation:"put",sha256:"a".repeat(64),bytes:10,executable:false});enqueueId(replica,replica.book.find(loosePath(oid))!);};
  for(const oid of [held,other,unkept])entry(oid);
  expect(await absorbLooseV1(replica,loosePath(held))).toBe(true);
  expect(replica.files.operationAt(replica.book.find(loosePath(held))!)).toBe("delete");
  expect(await absorbLooseV1(replica,loosePath(other))).toBe(false);
  expect(await absorbLooseV1(replica,loosePath(unkept))).toBe(false);
  expect(await drainLooseStepV1(replica,Date.now()+3_600_000)).toBeUndefined();
 }finally{await closeReplicaV1(replica);}
});

test("a pack the fleet register holds or the consolidator may retire is no local witness",async()=>{
 const held=oidOf("held"),setup=await options("fleet");
 writePack(setup.worktree,"pack-fleet",[held]);
 writePack(setup.worktree,"pack-retiring",[held]);
 await authorisePacksV1(setup.worktree,{retire:["pack-retiring"]});
 const replica=await openReplicaV1(setup);
 try{
  expect(await localWitnessStemsV1(replica)).toEqual(["pack-fleet"]);
  replica.manifest.set(".git/objects/pack/pack-fleet.pack",{hlc:"1797000000000-000000-g1-server",operation:"put",sha256:"b".repeat(64),bytes:4,executable:false});
  expect(await localWitnessStemsV1(replica)).toEqual([]);
 }finally{await closeReplicaV1(replica);}
});

test("one pass absorbs every queued loose object a kept local pack holds, leaves the ones on disk and the unheld ones queued, and costs no store read",async()=>{
 const setup=await options("sweep"),oids=Array.from({length:300},(_,index)=>oidOf(`object ${index}`)),held=oids.slice(0,200),onDisk=oids[0]!,unheld=oids.slice(200);
 writePack(setup.worktree,"pack-local",held);
 mkdirSync(join(setup.worktree,".git","objects",onDisk.slice(0,2)),{recursive:true});writeFileSync(join(setup.worktree,loosePath(onDisk)),"loose");
 const replica=await openReplicaV1(setup);
 try{
  for(const oid of oids){replica.manifest.set(loosePath(oid),{hlc:"1797000000000-000000-g1-server",operation:"put",sha256:"a".repeat(64),bytes:10,executable:false});enqueueId(replica,replica.book.find(loosePath(oid))!);}
  const before=replica.queue.size;
  expect(await absorbQueuedLooseV1(replica,10_000)).toBe(199);
  expect(replica.queue.size).toBe(before-199);
  expect(replica.queue.has(loosePath(onDisk))).toBe(true);
  for(const oid of unheld)expect(replica.queue.has(loosePath(oid))).toBe(true);
  expect(replica.files.operationAt(replica.book.find(loosePath(held[1]!))!)).toBe("delete");
  expect(await absorbQueuedLooseV1(replica,10_000)).toBe(0);
 }finally{await closeReplicaV1(replica);}
});

test("without a witness pack nothing is absorbed and the pass costs nothing",async()=>{
 const setup=await options("none"),replica=await openReplicaV1(setup);
 try{
  replica.manifest.set(loosePath(oidOf("x")),{hlc:"1797000000000-000000-g1-server",operation:"put",sha256:"a".repeat(64),bytes:10,executable:false});enqueueId(replica,replica.book.find(loosePath(oidOf("x")))!);
  expect(await absorbQueuedLooseV1(replica,10_000)).toBe(0);
  expect(replica.queue.size).toBeGreaterThan(0);
 }finally{await closeReplicaV1(replica);}
});
