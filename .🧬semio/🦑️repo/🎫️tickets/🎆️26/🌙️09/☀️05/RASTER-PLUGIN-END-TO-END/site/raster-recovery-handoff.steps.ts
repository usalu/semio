import assert from "node:assert/strict";
import type {Page} from "playwright";
import fixture from "./raster-recovery-handoff.fixture.json";

type Sample=Readonly<{width:number;height:number;data:Uint8Array}>;
type Witness=Readonly<{documentKey:string;writer:string;archiveDigest:string}>;
/** 🧰️ Real packed-browser adapters must provide observable fault, durability, and exact-document custody. */
export type RecoveryHandoffPortsV1=Readonly<{
 pageA:Page;pageB:Page;
 prepare:()=>Promise<Witness>;
 durableMark:(page:Page,id:string)=>Promise<Witness>;
 holdUnwrittenMark:(page:Page,id:string)=>Promise<void>;
 crashOwningGuest:(page:Page)=>Promise<void>;
 waitForRestart:(page:Page)=>Promise<void>;
 waitDurable:(page:Page)=>Promise<Witness>;
 openFollower:(page:Page,key:string)=>Promise<Witness>;
 storeUnrelatedArchive:(page:Page,id:string)=>Promise<Witness>;
 releaseWriter:(page:Page)=>Promise<void>;
 claimFollower:(page:Page)=>Promise<Witness>;
 reopen:(page:Page,key:string)=>Promise<Witness>;
 pixels:(page:Page)=>Promise<Sample>;
}>;

/** 🧪️ Runs only with a real adapter that can identify the guest and exact archive ownership. */
export async function verifyRasterRecoveryHandoffV1(p:RecoveryHandoffPortsV1):Promise<void>{
 const byId=new Map(fixture.marks.map(mark=>[mark.id,mark]));
 const check=async(page:Page,phase:string)=>{
  const sample=await p.pixels(page),row=fixture.phases.find(row=>row.id===phase);assert.ok(row);assert.equal(sample.width,fixture.width);assert.equal(sample.height,fixture.height);assert.equal(sample.data.length,fixture.width*fixture.height*4);
  for(const id of row.visible){const mark=byId.get(id);assert.ok(mark);const offset=(mark.y*sample.width+mark.x)*4;assert.deepEqual([...sample.data.slice(offset,offset+4)],mark.rgba);}
 };
 const initial=await p.prepare(),saved=await p.durableMark(p.pageA,"durable-a");assert.equal(saved.documentKey,initial.documentKey);assert.notEqual(saved.archiveDigest,initial.archiveDigest);
 await p.holdUnwrittenMark(p.pageA,"pending-b");await check(p.pageA,"before-crash");await p.crashOwningGuest(p.pageA);await p.waitForRestart(p.pageA);await check(p.pageA,"after-restart");
 const restored=await p.waitDurable(p.pageA);assert.equal(restored.documentKey,saved.documentKey);
 const follower=await p.openFollower(p.pageB,saved.documentKey);assert.equal(follower.documentKey,saved.documentKey);assert.notEqual(follower.writer,saved.writer);
 await p.holdUnwrittenMark(p.pageB,"follower-d");
 const foreign=await p.storeUnrelatedArchive(p.pageA,"foreign-c");assert.equal(foreign.documentKey,saved.documentKey);assert.notEqual(foreign.archiveDigest,restored.archiveDigest);
 const beforeClaim=await p.pixels(p.pageA),missing=byId.get("follower-d")!,offset=(missing.y*beforeClaim.width+missing.x)*4;assert.notDeepEqual([...beforeClaim.data.slice(offset,offset+4)],missing.rgba);
 await p.releaseWriter(p.pageA);
 const claimed=await p.claimFollower(p.pageB);assert.equal(claimed.documentKey,saved.documentKey);assert.equal(claimed.writer,follower.writer);await check(p.pageB,"after-follower-claim");
 const reopened=await p.reopen(p.pageB,saved.documentKey);assert.equal(reopened.documentKey,saved.documentKey);await check(p.pageB,"after-reopen");
}
