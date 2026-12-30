import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdtemp, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { watcherState, watcherHeader, resolvePngAcceptance } from "./after-candidate-watch.mjs";

const id = "20261228T144351068Z-70405-9sjl39";
const line = "Run " + id + ": exact watcher";
const record = {version:1,id,state:"running"};
test("only the exact tracked watcher's completed success enables downstream acceptance", () => {
  assert.equal(watcherState(record,id,line),"running");
  assert.equal(watcherState({...record,state:"finished",exitCode:0,finishedAtMs:1798469031000},id,line),"succeeded");
  for (const bad of [
    {...record,id:id.replace("9sjl39","dead00")},
    {...record,version:2},
  ]) assert.equal(watcherState(bad,id,line),"invalid");
  assert.equal(watcherState(record,id,line.replace("9sjl39","dead00")),"invalid");
  for (const bad of [
    {...record,state:"finished",exitCode:1,finishedAtMs:1798469031000},
    {...record,state:"finished",exitCode:0},
    {...record,state:"finished",exitCode:0,finishedAtMs:0},
    {...record,state:"cancelled",exitCode:130},
    {...record,state:"failed",exitCode:0,finishedAtMs:1798469031000},
  ]) assert.equal(watcherState(bad,id,line),"terminal");
});

test("the watcher reads only a physical bounded header from growing browser logs",async()=>{
 const root = fileURLToPath(new URL("./🗑️generated/",import.meta.url));
 const directory = await mkdtemp(join(root,"watch-header-"));
 try {
  const path = join(directory,"watch.log");
  await writeFile(path,line+"\n"+"x".repeat(1024*1024+64));
  assert.equal(await watcherHeader(path),line);
  await writeFile(path,line+"x".repeat(4096));
  await assert.rejects(watcherHeader(path),/bounded header/);
  const target = join(directory,"claimed.log");
  await symlink(path,target);
  await assert.rejects(watcherHeader(target),/physical/);
 } finally {
  await rm(directory,{force:true,recursive:true});
 }
});
test("only sealed early completion and a second supplemental reconciliation permit handoff",async()=>{
 const record = [];
 const methods = (failed, attested, supplemental) => [
  async()=>{record.push("png");if(failed)throw Error("PNG did not pass");},
  async()=>{record.push("timing");if(!attested)throw Error("missing only-timing receipt");},
  async()=>{record.push("supplemental");if(!supplemental)throw Error("bad supplemental");},
 ];
 const signal = new AbortController().signal;
 assert.equal(await resolvePngAcceptance(...methods(false,false,false),signal),"passed");
 assert.deepEqual(record.splice(0),["png"]);
 assert.equal(await resolvePngAcceptance(...methods(true,true,true),signal),"inconclusive");
 assert.deepEqual(record.splice(0),["png","timing","supplemental"]);
 await assert.rejects(resolvePngAcceptance(...methods(true,false,true),signal),/could not reconcile/);
 assert.deepEqual(record.splice(0),["png","timing"]);
 await assert.rejects(resolvePngAcceptance(...methods(true,true,false),signal),/could not reconcile/);
 assert.deepEqual(record.splice(0),["png","timing","supplemental"]);
 const stopped = new AbortController();
 stopped.abort();
 await assert.rejects(resolvePngAcceptance(...methods(true,true,true),stopped.signal),{name:"AbortError"});
 assert.deepEqual(record.splice(0),[]);
});
