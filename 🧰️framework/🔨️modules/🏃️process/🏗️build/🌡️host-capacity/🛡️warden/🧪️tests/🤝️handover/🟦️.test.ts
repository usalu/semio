/** 🤝️ Contract: a new warden resumes every process any dead predecessor suspended (the journals of all dead owners, whatever their number), leaves the journal of a live owner alone, and signals only the recorded members whose start text still matches, so no process stays stopped for good.
 * @see ../../🔁️loop/🟦️.ts (`adoptHostWardenSuspensionsV1`) */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {adoptHostWardenSuspensionsV1} from "../../🔁️loop/🟦️.ts";
import type {HostWardenRowV1} from "../../🟦️.ts";

const row=(pid:number,start:string):HostWardenRowV1=>({pid,parent:1,group:pid,memoryKilobytes:1024,stopped:true,elapsedSeconds:10,start,command:`/fake/p${pid}`});
const entry=(pid:number,start:string)=>({id:`p${pid}`,pid,start,kind:"pool-child",sinceMs:1,members:[{pid,start}]});
const journal=(owner:number,start:string,entries:readonly ReturnType<typeof entry>[])=>({version:1,pid:owner,start,atMs:1,entries});

test("every dead predecessor's journal is adopted, a live owner's is kept, a recycled pid is not signalled",()=>{
 const directory=mkdtempSync(join(tmpdir(),"handover-")),folder=join(directory,"suspensions");
 try{
  mkdirSync(folder,{recursive:true});
  writeFileSync(join(folder,"999991.json"),JSON.stringify(journal(999991,"old1",[entry(101,"s101"),entry(102,"s102")])));
  writeFileSync(join(folder,"999992.json"),JSON.stringify(journal(999992,"old2",[entry(201,"s201"),entry(202,"recycled")])));
  writeFileSync(join(folder,`${process.pid}.json`),JSON.stringify(journal(process.pid,"me",[entry(301,"s301")])));
  writeFileSync(join(folder,`${process.ppid}.json`),JSON.stringify(journal(process.ppid,"parent",[entry(401,"s401")])));
  const signalled:number[]=[],rows=[row(101,"s101"),row(102,"s102"),row(201,"s201"),row(202,"s202"),row(301,"s301"),row(401,"s401")];
  adoptHostWardenSuspensionsV1({directory,rows:()=>rows,signal:(pid,name)=>{if(name==="SIGCONT")signalled.push(pid);},startOf:pid=>pid===process.ppid?"parent":"unknown",self:process.pid});
  expect(signalled.sort()).toEqual([101,102,201]);
  expect(existsSync(join(folder,"999991.json"))).toBe(false);
  expect(existsSync(join(folder,"999992.json"))).toBe(false);
  expect(existsSync(join(folder,`${process.pid}.json`))).toBe(true);
  expect(existsSync(join(folder,`${process.ppid}.json`))).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
