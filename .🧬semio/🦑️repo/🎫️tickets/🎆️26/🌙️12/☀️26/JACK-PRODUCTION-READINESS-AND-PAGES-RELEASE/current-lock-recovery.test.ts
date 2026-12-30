import assert from "node:assert/strict";
import { test } from "bun:test";
import { canonicalLockRun,type RepoLockRun } from "./current-lock-recovery";

const run:RepoLockRun={
 id:"20261229T121220300Z-10512-abc123",state:"finished",exitCode:0,
 command:"repo stage lock ticket/🗑️generated/lz",startedAtMs:20,finishedAtMs:80,
};

test("a replacement lock producer must be a successful direct lock of the exact stage",()=>{
 assert.deepEqual(canonicalLockRun(run,run.command),run);
 assert.throws(()=>canonicalLockRun({...run,command:run.command.replace("/lz","/other")},run.command),/direct canonical stage lock/);
 assert.throws(()=>canonicalLockRun({...run,state:"failed",exitCode:101},run.command),/registry recovery did not pass/);
 assert.throws(()=>canonicalLockRun({...run,state:"running"},run.command),/registry recovery did not pass/);
 assert.throws(()=>canonicalLockRun({...run,finishedAtMs:9},run.command),/registry recovery did not pass/);
});
