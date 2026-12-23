import {test} from "bun:test";
import {execFileSync} from "node:child_process";
import {readFileSync,statSync} from "node:fs";

/** 🔎️ Read-only look at the oldest `repo capacity run` of the machine that runs it: its process tree with CPU time twice a minute apart, working directory, open files with their age and last lines, and the head of the script it runs. It signals and writes nothing. */
test("capacity run probe",async()=>{
 const run=(command:string,args:string[])=>{try{return execFileSync(command,args,{encoding:"utf8",maxBuffer:32<<20,timeout:60000,stdio:["ignore","pipe","ignore"],env:{...process.env,LC_ALL:"en_US.UTF-8",LANG:"en_US.UTF-8"}});}catch(error){return String((error as {stdout?:string}).stdout??"");}};
 const redact=(text:string)=>text.replace(/((?:token|secret|password|key|authorization)[^\s=:]*[=:\s])\S+/giu,"$1<redacted>").replaceAll(process.env.HOME??"\0","~");
 const table=()=>new Map(run("/bin/ps",["-axww","-o","pid=,ppid=,etime=,time=,rss=,stat=,command="]).split("\n").map(line=>/^\s*(\d+)\s+(\d+)\s+(\S+)\s+(\S+)\s+(\d+)\s+(\S+)\s+(.*)$/u.exec(line)).filter(Boolean).map(m=>[Number(m![1]),{parent:Number(m![2]),elapsed:m![3]!,cpu:m![4]!,rss:Number(m![5]),state:m![6]!,command:m![7]!}]));
 const first=table(),roots=[...first].filter(([,p])=>/capacity run .*--memory=128\b|capacity run --memory=128\b/u.test(p.command)&&p.elapsed.includes("-"));
 console.log("@@BEGIN roots",roots.length);
 const tree=(all:ReturnType<typeof table>,pid:number):number[]=>[pid,...[...all].filter(([,p])=>p.parent===pid).flatMap(([child])=>tree(all,child))];
 await Bun.sleep(60_000);
 const second=table();
 for(const [root] of roots){
  for(const pid of tree(second,root)){
   const p=second.get(pid);if(!p)continue;
   console.log(`@@PROC ${pid} parent=${p.parent} elapsed=${p.elapsed} cpu=${first.get(pid)?.cpu??"-"}->${p.cpu} rssMB=${Math.round(p.rss/1024)} state=${p.state}`);
   console.log(redact(p.command).slice(0,1500));
   console.log(run("/usr/bin/footprint",["-p",String(pid)]).split("\n").find(line=>line.includes("Footprint:"))??"footprint unreadable");
   for(const line of run("/usr/sbin/lsof",["-nP","-p",String(pid)]).split("\n")){
    const cell=line.split(/\s+/u),fd=cell[3]??"",type=cell[4]??"",name=cell.slice(8).join(" ");
    if(fd!=="cwd"&&!(type==="REG"&&/^\d+[wu]?$/u.test(fd))&&!type.startsWith("IPv"))continue;
    let age="";try{age=` mtimeAgoSeconds=${Math.round((Date.now()-statSync(name).mtimeMs)/1000)} bytes=${statSync(name).size}`;}catch{}
    console.log(`@@OPEN ${fd} ${type} ${redact(name)}${age}`);
    if(/\.(log|txt|out|jsonl)$/u.test(name))try{console.log(redact(readFileSync(name,"utf8").slice(-1200)));}catch{}
   }
   const script=/\s(\/[^\n]*?\.(?:py|sh|ts|mjs))(?:\s|$)/u.exec(p.command)?.[1];
   if(script&&/python|\/sh |bash/u.test(p.command))try{console.log("@@SCRIPT "+redact(script)+"\n"+redact(readFileSync(script,"utf8").slice(0,2500)));}catch(error){console.log("@@SCRIPT unreadable "+redact(script));}
  }
 }
 console.log("@@GRANTS\n"+redact(run(process.env.HOME+"/.local/bin/repo",["capacity","status","--json"])).slice(0,6000));
 console.log("@@END");
},200000);
