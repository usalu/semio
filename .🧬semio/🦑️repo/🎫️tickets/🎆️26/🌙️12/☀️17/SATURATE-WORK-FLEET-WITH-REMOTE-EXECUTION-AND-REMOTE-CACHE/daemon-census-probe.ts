import {test} from "bun:test";
import {execFileSync} from "node:child_process";
import {readdirSync} from "node:fs";
import {homedir} from "node:os";

/** 🩺️ Read-only census of the macOS daemons that grow with uptime, and of what Spotlight indexes under this account's semio folders. */
test("daemon census",()=>{
 const run=(command:string,args:string[])=>{try{return execFileSync(command,args,{encoding:"utf8",maxBuffer:32<<20,timeout:60000,env:{...process.env,LANG:"en_US.UTF-8",LC_ALL:"en_US.UTF-8"}}).trim();}catch(error){return "failed "+(error as Error).message.slice(0,80);}};
 const home=homedir(),watched=/nesessionmanager|^mds|fseventsd|neagent|configd|nehelper|networkserviceproxy|symptomsd|mDNSResponder|trustd|syspolicyd/u;
 console.log("@@BEGIN");
 console.log("boot",run("/usr/sbin/sysctl",["-n","kern.boottime"]));
 console.log("os",run("/usr/bin/sw_vers",["-productVersion"]));
 for(const line of run("/usr/bin/top",["-l","1","-o","mem","-n","400","-stats","pid,mem,cmprs,time,command"]).split("\n")){const found=/^\s*(\d+)\*?\s+(\S+)\s+(\S+)\s+(\S+)\s+(.*?)\s*$/u.exec(line);if(found&&watched.test(found[5]!))console.log("proc",found[5],found[1],found[2],found[3],found[4],run("/bin/ps",["-o","etime=","-p",found[1]!]));}
 console.log("extensions",run("/usr/bin/systemextensionsctl",["list"]).split("\n").filter(line=>line.includes("[activated")).map(line=>line.split("\t")[3]).join(";"));
 console.log("sockets",run("/usr/sbin/netstat",["-an","-f","inet"]).split("\n").length);
 console.log("spotlight",run("/usr/bin/mdutil",["-s",home]).replace(/\s+/gu," "));
 const count=(folder:string)=>run("/usr/bin/mdfind",["-onlyin",folder,"-count","kMDItemFSName == '*'"]);
 const folders=[home,`${home}/Documents/semio`,`${home}/Documents/semio/.cache`,`${home}/.cache`,`${home}/.local`,`${home}/.semio`,`${home}/Library/Caches/semio`,`${home}/Documents/semio/.🧬semio`,`${home}/Documents/semio/node_modules`];
 for(const folder of folders)console.log("indexed",folder.replace(home,"~"),count(folder));
 console.log("top-level",readdirSync(`${home}/Documents/semio`).join(","));
 console.log("@@END");
},200000);
