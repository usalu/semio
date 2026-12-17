/** 🫥️ Laws: a snapshot file that vanishes under a loader is a typed, transient refusal that names its path, never a raw ENOENT. */
import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{spawnSync}from"node:child_process";
import{chmodSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import materialization from"../../🧱️materialization/🔣️.json" with{type:"json"};
import{sourceClosureLoaderV1}from"../../🍞️bun/🟦️.ts";
import{sealedCanaryTransientV1}from"../../../../🏛️sealed/📤️promotion/🟦️.ts";

test("a vanished snapshot is a transient snapshot-changed refusal naming the path",()=>{
 const text=sourceClosureLoaderV1(true),sha=createHash("sha256").update(text).digest("hex"),directory=mkdtempSync(join(tmpdir(),"vanished-snapshot-")),loader=join(directory,sha+".loader.js"),missing=join(directory,"0".repeat(64)+".json");
 try{
  writeFileSync(loader,text);chmodSync(loader,0o444);
  const ran=spawnSync(process.execPath,[loader,"0".repeat(64)],{env:{...process.env,[materialization.definitions.Port.const.snapshotEnvironment]:missing},encoding:"utf8"}),printed=(ran.stderr||ran.stdout).trim();
  expect(ran.status).not.toBe(0);
  expect(printed).toContain('"why":"vanished"');
  expect(printed).toContain(missing);
  expect(printed).not.toMatch(/lstat/u);
  expect(sealedCanaryTransientV1(ran.status,ran.signal,printed)).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
