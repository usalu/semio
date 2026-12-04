import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,readlinkSync,symlinkSync,utimesSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {snapshotCopyFileV1} from "../../🟦️.ts";
import row from "./🔣️.json" with {type:"json"};

test("copy preserves other snapshot members and removes only its private staging file",()=>{
 const root=mkdtempSync(join(tmpdir(),"sc-")),live=join(root,"l"),lane=join(root,"s"),name="entry",sibling=name+".snapshot-"+process.pid;
 try{
  mkdirSync(live);mkdirSync(lane);
  writeFileSync(join(live,name),row.source);
  writeFileSync(join(lane,sibling),row.sibling);
  writeFileSync(join(lane,name),row.old);
  const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-c","import json,sys; print(json.dumps(sorted(sys.argv[1:])))",name,sibling],{encoding:"utf8"});
  expect(oracle.status).toBe(0);
  expect(snapshotCopyFileV1(live,lane,name,2)).toBeString();
  expect(readdirSync(lane).sort()).toEqual(JSON.parse(oracle.stdout));
  expect(readFileSync(join(lane,sibling),"utf8")).toBe(row.sibling);
  expect(readFileSync(join(lane,name),"utf8")).toBe(row.source);
  expect(()=>snapshotCopyFileV1(live,lane,name,2,()=>{throw Error("interrupt");})).toThrow("interrupt");
  expect(readdirSync(lane).sort()).toEqual(JSON.parse(oracle.stdout));
  expect(snapshotCopyFileV1(live,lane,name,1,()=>writeFileSync(join(live,name),row.changed))).toBeUndefined();
  expect(readFileSync(join(lane,name),"utf8")).toBe(row.source);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("a changing link keeps the previously published lane entry until its target is stable",()=>{
 const root=mkdtempSync(join(tmpdir(),"sc-")),live=join(root,"l"),lane=join(root,"s"),name="entry";
 try{
  mkdirSync(live);mkdirSync(lane);
  symlinkSync(row.source,join(live,name));
  symlinkSync(row.old,join(lane,name));
  expect(snapshotCopyFileV1(live,lane,name,1,()=>{
   rmSync(join(live,name));symlinkSync(row.changed,join(live,name));
  })).toBeUndefined();
  expect(readlinkSync(join(lane,name))).toBe(row.old);
  expect(snapshotCopyFileV1(live,lane,name,1)).toBeString();
  expect(readlinkSync(join(lane,name))).toBe(row.changed);
  expect(readdirSync(lane)).toEqual([name]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("rewriting equal-length content during copy and restoring mtime leaves the previous lane entry intact",()=>{
 const root=mkdtempSync(join(tmpdir(),"sc-")),live=join(root,"l"),lane=join(root,"s"),name="entry",stamp=1700000000;
 try{
  mkdirSync(live);mkdirSync(lane);
  const from=join(live,name),to=join(lane,name);
  writeFileSync(from,row.source);utimesSync(from,stamp,stamp);writeFileSync(to,row.old);
  expect(snapshotCopyFileV1(live,lane,name,1,()=>{
   writeFileSync(from,row.sameSize);utimesSync(from,stamp,stamp);
  })).toBeUndefined();
  expect(readFileSync(to,"utf8")).toBe(row.old);
  expect(snapshotCopyFileV1(live,lane,name,1)).toBeString();
  expect(readFileSync(to,"utf8")).toBe(row.sameSize);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("copy preserves execute classification and retries a concurrent mode change",()=>{
 const root=mkdtempSync(join(tmpdir(),"sc-")),live=join(root,"l"),lane=join(root,"s"),name="entry",from=join(live,name),to=join(lane,name);
 try{mkdirSync(live);mkdirSync(lane);writeFileSync(from,row.source);chmodSync(from,0o755);writeFileSync(to,row.old);chmodSync(to,0o644);
  const fingerprint=snapshotCopyFileV1(live,lane,name,1);expect(fingerprint?.split(":")[3]).toBe("x");expect(lstatSync(to).mode&0o111).not.toBe(0);
  expect(snapshotCopyFileV1(live,lane,name,1,()=>chmodSync(from,0o644))).toBeUndefined();expect(lstatSync(to).mode&0o111).not.toBe(0);
  expect(snapshotCopyFileV1(live,lane,name,1)?.split(":")[3]).toBe("-");expect(lstatSync(to).mode&0o111).toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});
