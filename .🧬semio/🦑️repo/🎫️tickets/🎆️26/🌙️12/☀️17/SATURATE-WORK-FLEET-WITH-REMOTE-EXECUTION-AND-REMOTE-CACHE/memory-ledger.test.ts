import {test} from "bun:test";
import {execFileSync} from "node:child_process";
import {readdirSync,readFileSync,statSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";

/** 🧾️ Read-only dump of the host capacity directory of the machine that runs it (grants, waiters, markers) with the process table rows of the pids they name. */
test("memory ledger",()=>{
 const root=join(homedir(),"Library","Caches","semio","host-capacity"),pids=new Set<number>();
 const walk=(directory:string,depth:number)=>{let names:string[]=[];try{names=readdirSync(directory);}catch{return;}
  for(const name of names){const path=join(directory,name);let stat;try{stat=statSync(path);}catch{continue;}
   if(stat.isDirectory()){if(depth<2)walk(path,depth+1);continue;}
   if(stat.size>20000||!/grant|wait|queue|claim|\.json$/iu.test(path.slice(root.length)))continue;
   let text="";try{text=readFileSync(path,"utf8");}catch{continue;}
   for(const match of text.matchAll(/"pid":(\d+)/gu))pids.add(Number(match[1]));
   console.log("@@FILE",path.slice(root.length+1),Math.round((Date.now()-stat.mtimeMs)/1000),text.replaceAll(homedir(),"~").replace(/\n/gu," "));}};
 console.log("@@BEGIN",Date.now());walk(root,0);
 const rows=execFileSync("/bin/ps",["-axww","-o","pid=,ppid=,rss=,etime=,time=,command="],{encoding:"utf8",maxBuffer:32<<20}).split("\n").map(line=>/^\s*(\d+)\s+(\d+)\s+(.*)$/u.exec(line)).filter(Boolean).map(match=>({pid:Number(match![1]),parent:Number(match![2]),rest:match![3]!}));
 for(let grown=true;grown;){grown=false;for(const row of rows)if(!pids.has(row.pid)&&pids.has(row.parent)&&row.parent>1){pids.add(row.pid);grown=true;}}
 for(const row of rows)if(pids.has(row.pid))console.log("@@PROC",row.pid,row.parent,row.rest.replaceAll(homedir(),"~").slice(0,300));
 console.log("@@END");
},60000);
