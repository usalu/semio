import {createServer} from "node:net";
import {resolve} from "node:path";
const binary=resolve(import.meta.dir,"🗑️generated/pipe-duplex-law.exe");
for(const mode of ["send-first","read-first"]){
 const path=`\\\\.\\pipe\\semio-duplex-law-${process.pid}-${mode}`;
 let received=false;
 const server=createServer(socket=>socket.on("data",data=>{if(data.toString().includes("request\n")){received=true;socket.end("verdict\n");}}));
 await new Promise<void>((ok,fail)=>{server.once("error",fail);server.listen(path,ok)});
 const child=Bun.spawn([binary,path,mode],{stdout:"pipe",stderr:"pipe"});
 const timer=setTimeout(()=>child.kill(),5000);
 const exit=await child.exited;clearTimeout(timer);
 await new Promise<void>(ok=>server.close(()=>ok()));
 console.log(JSON.stringify({mode,received,exit,stderr:await new Response(child.stderr).text()}));
 if(exit!==0 || !received)process.exitCode=1;
}
