import {test,expect} from "bun:test";
import {spawn} from "node:child_process";
import {once} from "node:events";
import {readFile} from "node:fs/promises";
test("AbortSignal emits an error before its child closes",async()=>{
 const source=await readFile(new URL("./verify-dwg-origin.mjs",import.meta.url),"utf8");
 expect(source).toContain('child.once("error", error => { failure = error; })');
 expect(source).toContain('child.once("close", (code, signal)');
 const stop=new AbortController();
 const child=spawn("repo",["tools","exec","--light","node","--","-e","process.stdout.write('READY\\n');setInterval(()=>{},1000)"],{signal:stop.signal,killSignal:"SIGINT",stdio:["ignore","pipe","ignore"]});
 let closed=false;
 const close=new Promise(resolve=>child.once("close",(code,signal)=>{closed=true;resolve({code,signal})}));
 const error=new Promise(resolve=>child.once("error",resolve));
 const ready=new Promise<void>((resolve,reject)=>{let text="";child.stdout.on("data",chunk=>{text+=chunk;if(text.includes("READY"))resolve()});child.stdout.once("error",reject);child.once("close",()=>reject(Error("closed before ready")))});
 try{
  await Promise.race([ready,Bun.sleep(5000).then(()=>{throw Error("child did not start")})]);
  stop.abort();
  const failure=await error;
  expect((failure as Error).name).toBe("AbortError");
  expect(closed).toBe(false);
  await Promise.race([close,Bun.sleep(5000).then(()=>{throw Error("child did not close")})]);
  expect(closed).toBe(true);
 }finally{if(!closed)child.kill("SIGKILL");await close;}
},12000);
