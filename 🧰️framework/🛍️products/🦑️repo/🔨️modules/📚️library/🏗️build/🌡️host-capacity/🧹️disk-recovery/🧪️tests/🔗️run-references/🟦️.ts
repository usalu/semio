import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runIdV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import {DISK_BOUNDS_V1} from "../../🧺️bounds/🟦️.ts";
import {realDiskWritersV1} from "../../🔌️real/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const roots:string[]=[],fresh=(tag:string)=>{const root=mkdtempSync(join(tmpdir(),tag+"-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("old ticket-attached and unverified runs stay, while verified unattached runs go",async()=>{
 const workspace=fresh("rr-ws"),now=Date.now(),runs=join(workspace,".cache","f","runs"),old=(now-30*86400000)/1000;
 const ticketRoot=join(workspace,".🧬semio","🦑️repo","🎫️tickets","🎆️26","🌙️12","☀️15");
 const make=(id:string,at:number,metadata:string,ticket?:string)=>{
  const directory=join(runs,id),output=join(directory,"output.log"),manifest=join(directory,"run.json");
  mkdirSync(directory,{recursive:true});writeFileSync(output,"x".repeat(9000));utimesSync(output,at,at);
  if(metadata!=="missing"){
   const record={version:1,id:metadata==="mismatched-id"?runIdV1(now,999999,"wrong1"):id,command:"x",pid:999999,startedAtMs:0,state:"finished",exitCode:0,...ticket===undefined?{}:{ticket}};
   writeFileSync(manifest,metadata==="malformed"?"{broken":JSON.stringify(record));utimesSync(manifest,at,at);
  }
  utimesSync(directory,at,at);
 };
 for(let index=0;index<DISK_BOUNDS_V1.runRecords.keepNewest;index++)make(runIdV1(now-index*1000,100+index,"newer0"),now/1000-index,"unattached");
 const ids=cases.map(({name,status,metadata},index)=>{
  const id=runIdV1(now-30*86400000+index*1000,200+index,name),ticket=status===null?undefined:join(ticketRoot,name);
  make(id,old,metadata,ticket);
  if(ticket!==undefined){
   const generated=join(ticket,"🗑️generated");
   mkdirSync(generated,{recursive:true});
   if(status!=="unknown")writeFileSync(join(ticket,"🎫️ticket.json"),JSON.stringify({status}));
   writeFileSync(join(generated,"run-references.jsonl"),JSON.stringify({id,path:join(runs,id),at:new Date(old*1000).toISOString()})+"\n");
  }
  return id;
 });
 const db=new Database(":memory:");
 let expected:boolean[];
 try{
  expected=db.query("SELECT value ->> 'metadata' <> 'unattached' AS retained FROM json_each(?) ORDER BY key").all(JSON.stringify(cases)).map(row=>Boolean((row as {retained:number}).retained));
 }finally{db.close();}
 expect(expected).toEqual(cases.map(item=>item.retained));
 const writer=realDiskWritersV1({workspace,home:fresh("rr-home"),tmp:fresh("rr-tmp"),uid:501,environment:{},alive:()=>false}).find(item=>item.row.id==="run-records")!;
 expect(await writer.collect!({needBytes:1})).toBeGreaterThan(0);
 const remaining=new Set(readdirSync(runs));
 expect(ids.map(id=>remaining.has(id))).toEqual(expected);
});
