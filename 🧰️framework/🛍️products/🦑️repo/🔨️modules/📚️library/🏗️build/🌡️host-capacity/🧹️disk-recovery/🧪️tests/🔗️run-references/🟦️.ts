import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runIdV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import {DISK_BOUNDS_V1} from "../../🧺️bounds/🟦️.ts";
import {realDiskWritersV1} from "../../🔌️real/🟦️.ts";

/** 🧪️ Contract: a run folder that the reference file of an open (or unknown) ticket names is never removed by the run-records collector, however old; a run that only a closed ticket names, or nobody, goes by the bound. */
const roots:string[]=[],fresh=(tag:string)=>{const root=mkdtempSync(join(tmpdir(),tag+"-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("an old run named by an open ticket stays, an old run named by a closed ticket or by nobody goes",async()=>{
 const workspace=fresh("rr-ws"),now=Date.now(),runs=join(workspace,".cache","f","runs"),keep=DISK_BOUNDS_V1.runRecords.keepNewest,old=(now-30*86400000)/1000;
 const make=(id:string,at:number)=>{const dir=join(runs,id);mkdirSync(dir,{recursive:true});writeFileSync(join(dir,"run.json"),JSON.stringify({version:1,id,command:"x",pid:999999,startedAtMs:0,state:"finished",exitCode:0}));writeFileSync(join(dir,"output.log"),"x".repeat(9000));for(const path of[join(dir,"output.log"),join(dir,"run.json"),dir])utimesSync(path,at,at);return id;};
 for(let index=0;index<keep;index++)make(runIdV1(now-index*1000,100+index,"newer0"),now/1000-index);
 const named=make(runIdV1(now-30*86400000,201,"open00"),old),closed=make(runIdV1(now-30*86400000+1000,202,"done00"),old),nobody=make(runIdV1(now-30*86400000+2000,203,"none00"),old);
 const tickets=join(workspace,".🧬semio","🦑️repo","🎫️tickets","🎆️26","🌙️12","☀️15");
 for(const [name,status,id] of [["OPEN","open",named],["DONE","closed",closed]] as const){const folder=join(tickets,name,"🗑️generated");mkdirSync(folder,{recursive:true});writeFileSync(join(tickets,name,"🎫️ticket.json"),JSON.stringify({status}));writeFileSync(join(folder,"run-references.jsonl"),JSON.stringify({id,path:join(runs,id),at:"t"})+"\n"+"broken\n");}
 const real=realDiskWritersV1({workspace,home:fresh("rr-home"),tmp:fresh("rr-tmp"),uid:501,environment:{},imageBacked:false,alive:()=>false});
 await real.find(item=>item.row.id==="run-records")!.collect!({needBytes:1});
 expect(existsSync(join(runs,named))).toBe(true);
 expect(existsSync(join(runs,closed))).toBe(false);
 expect(existsSync(join(runs,nobody))).toBe(false);
});
