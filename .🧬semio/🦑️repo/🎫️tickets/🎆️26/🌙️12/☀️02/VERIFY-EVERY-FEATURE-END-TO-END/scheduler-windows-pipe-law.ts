import {createServer} from "node:net";
import {resolve} from "node:path";
const root=process.cwd(),target=resolve(import.meta.dir,"🗑️generated"),rustc=resolve(root,".cache/b/t/m/r/6c89319e599cfdd1/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe"),source=resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs"),scheduler=resolve(target,"scheduler-pipe-law.exe"),fake=resolve(target,"fake-rustc.exe");
for(const [input,output] of [[source,scheduler],[resolve(import.meta.dir,"fake-rustc.rs"),fake]]){const result=Bun.spawnSync([rustc,"--edition=2024","--crate-name","pipe_law",input,"-o",output],{stdout:"pipe",stderr:"pipe"});if(result.exitCode!==0)throw Error(result.stderr.toString());}
const path=`\\\\.\\pipe\\semio-scheduler-law-${process.pid}`,ops:string[]=[];
const server=createServer(socket=>{let pending="";socket.on("data",data=>{pending+=data.toString();for(;;){const i=pending.indexOf("\n");if(i<0)break;const line=pending.slice(0,i);pending=pending.slice(i+1);const message=JSON.parse(line);ops.push(message.op);if(message.op==="admit"){socket.write('{"v":1,"op":"verdict","admitted":false}\n');setTimeout(()=>socket.write('{"v":1,"op":"verdict","admitted":true}\n'),100);}if(message.op==="done")socket.end();}});});
await new Promise<void>((ok,fail)=>{server.once("error",fail);server.listen(path,ok)});
const child=Bun.spawn([scheduler,fake,"--crate-name","law","--crate-type","lib",resolve(import.meta.dir,"fake-rustc.rs"),"--out-dir",target],{env:{...process.env,SEMIO_BUILD_BROKER:path,SEMIO_BUILD_PASS:"law"},stdout:"pipe",stderr:"pipe"});
const timer=setTimeout(()=>child.kill(),8000),exit=await child.exited;clearTimeout(timer);await new Promise<void>(ok=>server.close(()=>ok()));
console.log(JSON.stringify({exit,ops,stderr:await new Response(child.stderr).text()}));
if(exit!==0 || ops[0]!=="admit" || !ops.includes("rss") || ops.at(-1)!=="done")process.exitCode=1;
