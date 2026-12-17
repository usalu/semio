/** 🪞️ Contract: a capture clones every file of the checkout into the lane base when both lie on one clone-capable device and writes no data bytes; a base that cannot clone refuses a physical copy beyond the lane budget before it copies anything, and a cancelled probe or capture leaves no probe file and no stage.
 * @see ../🟦️.ts
 * @see ./🔣️.json */
import {expect,spyOn,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {closeSync,constants,copyFileSync,existsSync,mkdirSync,mkdtempSync,openSync,readdirSync,realpathSync,rmSync,statSync,writeFileSync,ftruncateSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {captureCheckoutSnapshotV1,checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1} from "../../🟦️.ts";
import * as clone from "../🟦️.ts";
import fixture from "./🔣️.json";

const scratch=()=>realpathSync(mkdtempSync(join(tmpdir(),"checkout-clone-")));
const oracle=()=>{
 const python=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 return JSON.parse(python.stdout) as {decisions:boolean[];probes:{clone:boolean;reason:string}[]};
};
const request=(workspace:string,state:string,base:string,more:Record<string,unknown>={})=>({workspace,state,environment:{SEMIO_LAND_CACHE:base,SEMIO_LANGUAGE:"en"},entries:["input"],retention:{minimumFreeBytes:0},observation:{settleMilliseconds:0},...more});

test("the physical copy decision equals an independent computation (oracle: Python)",()=>{
 const decisions=fixture.decisions.map(row=>clone.checkoutPhysicalCopyAllowedV1({clone:row.clone,reason:row.clone?"cloned":"unsupported"},row.copied,row.next,fixture.budget));
 expect(decisions).toEqual(oracle().decisions);
});

test("the probe verdict of every device and clone combination equals an independent computation and removes its probe files (oracle: Python)",async()=>{
 const expected=oracle().probes,directory=scratch();
 try{
  for(const [index,row] of fixture.probes.entries()){
   mkdirSync(join(directory,"base"+index));
   const support=await clone.checkoutCloneSupportV1(directory,join(directory,"base"+index),undefined,{deviceOf:async path=>path===directory?row.devices[0]!:row.devices[1]!,clone:async()=>{if(!row.clones)throw Error("ENOTSUP");}});
   expect({clone:support.clone,reason:support.reason},row.id).toEqual(expected[index]!);
   expect(readdirSync(join(directory,"base"+index)),row.id).toEqual([]);
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the real probe agrees with a direct forced clone of the same filesystem (oracle: node:fs)",async()=>{
 const directory=scratch(),probe=join(directory,"a");
 try{
  writeFileSync(probe,Buffer.alloc(4096,3));
  let direct=true;try{copyFileSync(probe,probe+".c",constants.COPYFILE_FICLONE_FORCE);}catch{direct=false;}
  const support=await clone.checkoutCloneSupportV1(directory,directory);
  expect(support.clone).toBe(direct);
  expect(readdirSync(directory).sort()).toEqual(["a","a.c"].filter(name=>existsSync(join(directory,name))).sort());
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("an aborted probe rejects with the reason, leaves no probe file and is not remembered",async()=>{
 const directory=scratch(),stop=new AbortController(),reason=Error("stop probe");
 try{
  stop.abort(reason);
  await expect(clone.checkoutCloneSupportV1(directory,directory,stop.signal)).rejects.toBe(reason);
  expect(readdirSync(directory)).toEqual([]);
  await expect(clone.checkoutCloneSupportV1(directory,directory)).resolves.toBeDefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a base that cannot clone refuses a physical copy over the lane budget in both languages before it copies a byte",async()=>{
 const root=scratch(),workspace=join(root,"w"),base=join(root,"base"),state=join(root,"m");
 mkdirSync(workspace);
 const file=openSync(join(workspace,"input"),"w");try{ftruncateSync(file,checkoutSnapshotProtocolV1().clone.physicalBudgetBytes+1);}finally{closeSync(file);}
 const support=spyOn(clone,"checkoutCloneSupportV1").mockResolvedValue({clone:false,reason:"unsupported"});
 try{
  await expect(captureCheckoutSnapshotV1(request(workspace,state,base))).rejects.toThrow(/lane budget/u);
  await expect(captureCheckoutSnapshotV1(request(workspace,state,base,{environment:{SEMIO_LAND_CACHE:base,SEMIO_LANGUAGE:"de"}}))).rejects.toThrow(/Lane-Budget/u);
  const entries=readdirSync(checkoutSnapshotBaseV1(workspace,{SEMIO_LAND_CACHE:base}));
  expect(entries.filter(entry=>entry.startsWith(".t")).every(entry=>readdirSync(join(checkoutSnapshotBaseV1(workspace,{SEMIO_LAND_CACHE:base}),entry)).length===0)).toBe(true);
 }finally{support.mockRestore();rmSync(root,{recursive:true,force:true});}
});

test("a capture that is cancelled after its first file leaves neither stage nor probe file behind",async()=>{
 const root=scratch(),workspace=join(root,"w"),base=join(root,"base"),state=join(root,"m"),stop=new AbortController(),reason=Error("stop capture");
 mkdirSync(workspace);writeFileSync(join(workspace,"input"),"physical source");
 try{
  await expect(captureCheckoutSnapshotV1(request(workspace,state,base,{signal:stop.signal,afterCopy:async()=>{stop.abort(reason);}}))).rejects.toBe(reason);
  const entries=readdirSync(checkoutSnapshotBaseV1(workspace,{SEMIO_LAND_CACHE:base}));
  expect(entries.filter(entry=>!entry.startsWith("."))).toEqual([]);
  expect(entries.some(entry=>entry.startsWith(".t")||entry.startsWith(checkoutSnapshotProtocolV1().clone.probeName))).toBe(false);
  expect(statSync(workspace).isDirectory()).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
