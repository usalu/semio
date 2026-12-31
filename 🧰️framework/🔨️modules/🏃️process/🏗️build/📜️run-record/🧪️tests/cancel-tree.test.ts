import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import treeKill from "tree-kill";
import corpus from "./cancel-tree.json" with {type:"json"};

const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}};
const pids=(file:string)=>{try{return readFileSync(file,"utf8").split("\n").filter(Boolean).map(Number);}catch{return [];}};
const signalTree=(pid:number,signal:string)=>new Promise<void>(done=>treeKill(pid,signal,()=>done()));

test.skipIf(process.platform==="win32")("tree-kill agrees which trees outlast the first signal",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"cancel-tree-"));
 try{for(const row of corpus.cases){
  const file=join(folder,String(row.deaf)),child=spawn("sh",[join(import.meta.dirname,"cancel-tree.sh"),"1",String(row.deaf),file],{stdio:"ignore"});
  for(let at=0;at<500&&pids(file).length<corpus.levels;at++)await Bun.sleep(10);
  const tree=pids(file);
  try{
   expect(tree.length).toBe(corpus.levels);
   await signalTree(child.pid!,"SIGTERM");await Bun.sleep(500);
   expect([row.name,tree.some(alive)]).toEqual([row.name,row.needsKill]);
  }finally{for(const pid of tree)if(alive(pid))process.kill(pid,"SIGKILL");}
  await Bun.sleep(200);
  expect(tree.filter(alive)).toEqual([]);
 }}finally{rmSync(folder,{recursive:true,force:true});}
},30000);
