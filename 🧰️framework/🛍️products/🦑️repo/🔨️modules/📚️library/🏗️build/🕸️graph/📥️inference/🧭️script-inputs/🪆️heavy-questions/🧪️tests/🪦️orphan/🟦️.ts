/** 🪦️ Contract: a heavy question child whose parent is killed ends within seconds although its stdin stays open (a living grandparent holds it), so no closed channel tells it. Oracle: the process id of a real child, probed by the operating system (`kill -0`). */
import{expect,test}from"bun:test";
import{join}from"node:path";
import{tmpdir}from"node:os";

const script=join(import.meta.dir,"..","..","📜️script.ts"),output=join(tmpdir(),"semio-heavy-orphan-"+process.pid+".json");
const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch(error){return(error as{code?:string}).code==="EPERM";}};

test("a heavy question child ends within seconds of the kill of its parent",async()=>{
 const parent=`const {spawn}=require("node:child_process");const c=spawn(process.execPath,[${JSON.stringify(script)},"/",${JSON.stringify(output)}],{stdio:["inherit","ignore","ignore"]});console.log(process.pid+" "+c.pid);setInterval(()=>{},1000);`;
 const holder=`require("node:child_process").spawn(process.execPath,["-e",${JSON.stringify(parent)}],{stdio:["inherit","inherit","inherit"]});setInterval(()=>{},1000);`;
 const grandparent=Bun.spawn([process.execPath,"-e",holder],{stdin:"pipe",stdout:"pipe",stderr:"inherit"});
 let pids:number[]=[];
 try{
  pids=new TextDecoder().decode((await grandparent.stdout.getReader().read()).value).trim().split(" ").map(Number);
  const[parentPid,childPid]=pids as[number,number];
  await Bun.sleep(3000);expect(alive(childPid),"the child runs").toBe(true);
  process.kill(parentPid,"SIGKILL");
  const began=Date.now();while(alive(childPid)&&Date.now()-began<10000)await Bun.sleep(100);
  expect(alive(childPid),"the child outlived its parent").toBe(false);
 }finally{for(const pid of pids)try{process.kill(pid,"SIGKILL");}catch{}grandparent.kill("SIGKILL");}
},60000);
