import {test} from "bun:test";
import {execFileSync} from "node:child_process";

/** 🧮️ Read-only memory census of the machine that runs it: `top`, `ps`, `vm_stat`, `memory_pressure`, swap and attached images, printed as tagged lines between markers. */
test("memory census",()=>{
 const run=(command:string,args:string[]=[])=>{try{return execFileSync(command,args,{encoding:"utf8",maxBuffer:32<<20,timeout:120000,env:{...process.env,LANG:"en_US.UTF-8",LC_ALL:"en_US.UTF-8"}});}catch(error){return `ERROR ${command}: ${String((error as Error).message).slice(0,200)}\n${String((error as{stdout?:string}).stdout??"")}`;}};
 const redact=(text:string)=>text.replace(/((?:token|secret|password|key|authorization)[^\s=:]*[=:\s])\S+/giu,"$1<redacted>");
 const commands=new Map(run("/bin/ps",["-axww","-o","pid=,ppid=,uid=,rss=,etime=,command="]).split("\n").map(line=>/^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\S+)\s+(.*)$/u.exec(line)).filter(Boolean).map(m=>[Number(m![1]),{parent:Number(m![2]),uid:Number(m![3]),rss:Number(m![4]),elapsed:m![5]!,command:redact(m![6]!).replaceAll(process.env.HOME??"\0","~")}] as const));
 const top=run("/usr/bin/top",["-l","1","-o","mem","-stats","pid,mem,cmprs,command"]),lines=top.split("\n"),head=lines.findIndex(line=>/^PID\s/u.test(line));
 console.log("@@BEGIN");
 console.log("@@SELF",process.pid,process.ppid,Date.now());
 console.log(lines.slice(0,head<0?20:head).filter(Boolean).join("\n"));
 console.log("@@VMSTAT\n"+run("/usr/bin/vm_stat"));
 console.log("@@PRESSURE\n"+run("/usr/bin/memory_pressure"));
 console.log("@@SYSCTL\n"+run("/usr/sbin/sysctl",["vm.swapusage","hw.memsize","hw.pagesize","kern.memorystatus_level","kern.memorystatus_vm_pressure_level","vm.compressor_compressed_bytes","vm.compressor_input_bytes"]));
 console.log("@@IMAGES\n"+run("/usr/bin/hdiutil",["info"]).split("\n").filter(line=>/^(image-path|\/dev\/disk)/u.test(line)).join("\n").replaceAll(process.env.HOME??"\0","~"));
 console.log("@@PROC");
 if(head>=0)for(const line of lines.slice(head+1)){const m=/^\s*(\d+)\*?\s+(\S+)\s+(\S+)\s+(.*)$/u.exec(line);if(!m)continue;const p=commands.get(Number(m[1]));console.log([m[1],p?.parent??"",p?.uid??"",m[2],m[3],p?.rss??"",p?.elapsed??"",(p?.command??m[4]!).slice(0,520)].join("\t"));}
 console.log("@@END");
},300000);
