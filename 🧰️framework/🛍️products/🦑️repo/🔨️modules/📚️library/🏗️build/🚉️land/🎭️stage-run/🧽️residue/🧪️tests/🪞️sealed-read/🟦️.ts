/** 🪞️ Contract: `repo` runs from a sealed image whose loader answers `readFileSync` of its own files with the captured bytes; the proofs of a stage overlay judge the live tree as it is now, so a library file that changed after the image was captured neither fails an equal overlay nor passes a stale one.
 * @see ../../🟦️.ts
 * @see ../../../🐑️clone/🟦️.ts */
import {expect,mock,test} from "bun:test";
import * as fs from "node:fs";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";

const real={...fs},originalRead=fs.readFileSync,captured=new Map<string,string>();
mock.module("node:fs",()=>({...real,default:{...real},readFileSync:(name:unknown,options?:BufferEncoding|{encoding?:BufferEncoding})=>{
 const bytes=captured.get(String(name));
 if(bytes===undefined)return originalRead(name as string,options as BufferEncoding);
 return options===undefined?Buffer.from(bytes):bytes;
}}));
const {stageProofV1}=await import("../../🟦️.ts"),{stageCloneProofV1}=await import("../../../🐑️clone/🟦️.ts"),{stageSyncPaceV1}=await import("../../../🔁️change-sync/🟦️.ts");
const path="lib/a.ts",fail=()=>new Error("cancelled");

for(const row of [{name:"an equal overlay",image:"old!",held:"live",differing:[] as string[]},{name:"a stale overlay",image:"old!",held:"old!",differing:[path]}])test(`${row.name} is judged by the live bytes, not by those of the image`,async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"stage-proof-"))),root=join(directory,"live"),overlay=join(directory,"overlay");
 try{
  for(const [folder,text] of [[root,"live"],[overlay,row.held]] as const){mkdirSync(dirname(join(folder,path)),{recursive:true});writeFileSync(join(folder,path),text);}
  captured.set(join(root,path),row.image);
  expect(fs.readFileSync(join(root,path),"utf8")).toBe(row.image);
  expect(spawnSync("cmp",["-s",join(root,path),join(overlay,path)]).status).toBe(row.differing.length);
  const since=Number.POSITIVE_INFINITY,pace=stageSyncPaceV1(),no=()=>false;
  expect(await stageProofV1({root,overlay,linked:no,real:no,mirrored:()=>true,skipped:no,omitted:no,pace,fail},[path],since)).toEqual(row.differing);
  expect(await stageCloneProofV1(root,overlay,[path],[path],no,since,pace,fail)).toEqual(row.differing);
 }finally{captured.clear();rmSync(directory,{recursive:true,force:true});}
});
