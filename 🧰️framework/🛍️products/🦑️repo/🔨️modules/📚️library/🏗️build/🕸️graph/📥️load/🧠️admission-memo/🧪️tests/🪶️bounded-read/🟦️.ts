/** 🪶️ Contract: reading the remembered admission of a selected slice (the memo of a Norm project task read 174 MB, 305571 observations, 635 owners, 932965 row references on the live g1-m08 host) costs a bounded multiple of the file in resident memory and keeps almost nothing once the owners are consumed: the observations are packed rows, the owners a stream. The rows and owners equal an independent Python generator.
 * @see ./🐍️.py */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";

const PEAK_KILOBYTES_PER_OBSERVATION=3,RETAINED_KILOBYTES_PER_OBSERVATION=1,shape={observations:60000,owners:150,rows:1500,stride:331,facts:40};
const launch=(...arguments_:string[])=>spawnSync(process.execPath,arguments_,{encoding:"utf8",maxBuffer:1<<26});

test("reading a stored slice memo stays within a fixed multiple of its file and retains a fraction of it",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-memo-bound-"));
 try{
  const path=join(root,"memo.json"),made=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),path,JSON.stringify(shape)],{encoding:"utf8"});expect(made.status,made.stderr).toBe(0);
  const oracle=JSON.parse(made.stdout) as {observations:number;owners:number;rows:number;bytes:number};
  const read=launch(fileURLToPath(new URL("./🧵️.ts",import.meta.url)),path);expect(read.status,read.stderr).toBe(0);
  const measured=JSON.parse(read.stdout) as {observations:number;owners:number;rows:number;baselineMegabytes:number;peakMegabytes:number;retainedMegabytes:number;fileMegabytes:number};
  expect([measured.observations,measured.owners,measured.rows]).toEqual([oracle.observations,oracle.owners,oracle.rows]);
  const grown=measured.peakMegabytes-measured.baselineMegabytes;
  expect(grown,"peak growth over the loaded modules: at most "+PEAK_KILOBYTES_PER_OBSERVATION+" KB per observation (the live memo grew 2.1 KB)").toBeLessThan(PEAK_KILOBYTES_PER_OBSERVATION*oracle.observations/1024+16);
  expect(measured.retainedMegabytes,"after the owners are consumed the process keeps at most "+RETAINED_KILOBYTES_PER_OBSERVATION+" KB per observation, packed (the live memo kept 0.4 KB beside the modules)").toBeLessThan(RETAINED_KILOBYTES_PER_OBSERVATION*oracle.observations/1024+48);
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);
