import{expect,test}from"bun:test";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{WATCHDOG_SOURCE_V1}from"../../🐕️watchdog/🟨️.mjs";

const run=(directory:string,source:string,timeout=20000)=>{
 writeFileSync(join(directory,"main.mjs"),source);
 return Bun.spawnSync([process.execPath,"main.mjs"],{cwd:directory,stdout:"pipe",stderr:"pipe",timeout});
};
const plugin='Bun.plugin({name:"virtual",setup(build){build.onResolve({filter:/virtual-module/},()=>({path:"virtual-module",namespace:"virtual"}));build.onLoad({filter:/.*/,namespace:"virtual"},()=>({contents:"export default 42",loader:"js"}));}});';

/** 🧵️ A loader plugin registered in a process never reaches its worker threads, so a thread started from a module file loads that file and its imports from the live tree. */
test("a loader plugin of the process does not apply to its worker threads",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-worker-plugin-"));
 try{
  writeFileSync(join(directory,"plugin.mjs"),plugin);
  writeFileSync(join(directory,"thread.mjs"),'try{postMessage("applied "+(await import("./virtual-module.mjs")).default)}catch{postMessage("refused")}');
  const result=run(directory,'await import("./plugin.mjs");const own=await import("./virtual-module.mjs");const worker=new Worker(new URL("./thread.mjs",import.meta.url));worker.onmessage=message=>{console.log(own.default+" "+message.data);process.exit(0)};');
  expect(result.stdout.toString().trim(),result.stderr.toString()).toBe("42 refused");
 }finally{rmSync(directory,{recursive:true,force:true});}
},30000);

/** 🐕️ The farm watchdog is a source text without imports, so it runs identically from a sealed snapshot, and its starter runs it as a blob thread that ends the process once its parent is gone. */
test("the started watchdog ends an orphaned process",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-watchdog-"));
 try{
  expect(WATCHDOG_SOURCE_V1).not.toMatch(/\bimport\s*\(|\brequire\s*\(|from\s*["']\./u);
  const dead=Bun.spawnSync([process.execPath,"-e","0"]).pid??2147483646,watchdog=join(import.meta.dir,"../../🐕️watchdog/🟨️.mjs");
  const result=run(directory,`const{startParentWatchdogV1}=await import(${JSON.stringify(watchdog)});Object.defineProperty(process,"ppid",{value:${dead}});startParentWatchdogV1();setInterval(()=>{},1000);`,15000);
  expect(result.exitCode===1||result.signalCode==="SIGKILL"||result.exitCode===137,"exit "+result.exitCode+" "+result.signalCode).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
},30000);
