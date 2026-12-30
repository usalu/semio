import { test } from "node:test";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
import { applyGuarded, applyWithOwner, before, after, base } from "./root-worker-mount-plan.mjs";
test("exact bases produce every planned edit in memory",()=>{const result=applyGuarded(before);for(const [path,text] of after)assert.equal(result.get(path),text,path)});
test("every source drift and missing source is refused",()=>{for(const path of before.keys()){const drift=new Map(before);drift.set(path,drift.get(path)+"\n");assert.throws(()=>applyGuarded(drift),/source drift/,path);drift.delete(path);assert.throws(()=>applyGuarded(drift),/source drift/,path)}});
test("pre-existing worker file is refused",()=>{const collision=new Map(before);collision.set(base.newFile,"already owned");assert.throws(()=>applyGuarded(collision),/already exists/)});

test("atomic owner rechecks stale data at commit",async()=>{
 const live=new Map(before), target=[...before.keys()][0];
 const digest=text=>createHash("sha256").update(text).digest("hex");
 const owner={async read(){return new Map(live)},async compareAndSwap(expected,changes){live.set(target,live.get(target)+"\n");for(const [path,sha] of Object.entries(expected)){if(sha===null ? live.has(path) : !live.has(path)||digest(live.get(path))!==sha)throw Error("commit drift")}for(const [path,text] of changes)live.set(path,text)}};
 await assert.rejects(applyWithOwner(owner),/commit drift/);assert.equal(live.has(base.newFile),false);for(const [path,text] of before)if(path!==target)assert.equal(live.get(path),text);
});
