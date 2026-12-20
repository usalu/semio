/** 💥️ Contract: a crashing wrapper writes its error and ends with its exit status once; a failing end falls back to the plain exit.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdtempSync,readFileSync,rmdirSync,unlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{installWrapperCrashExitV1}from"../🟦️.ts";

const rig=(end:(exit:number)=>void=()=>{})=>{
 const handlers=new Map<string,(error:unknown)=>void>(),printed:string[]=[],ended:number[]=[],fell:number[]=[];
 installWrapperCrashExitV1({exit:70,on:(event,handler)=>handlers.set(event,handler),print:text=>printed.push(text),end:exit=>{ended.push(exit);end(exit);},fallback:exit=>fell.push(exit)});
 return{handlers,printed,ended,fell};
};

test("an uncaught error and an unhandled rejection both end the wrapper with the crash status and name the error",()=>{
 for(const event of["uncaughtException","unhandledRejection"] as const){
  const{handlers,printed,ended,fell}=rig();
  expect([...handlers.keys()].sort()).toEqual(["uncaughtException","unhandledRejection"]);
  handlers.get(event)!(new TypeError("undefined is not an object"));
  expect(ended).toEqual([70]);expect(fell).toEqual([]);expect(printed[0]).toContain("TypeError");expect(printed[0]).toContain("Wrapper abgestürzt");
 }
});

test("a second crash and a failing end fall back to the plain exit without ending twice",()=>{
 const twice=rig();twice.handlers.get("uncaughtException")!(new Error("one"));twice.handlers.get("unhandledRejection")!("two");
 expect(twice.ended).toEqual([70]);expect(twice.fell).toEqual([70]);
 const failing=rig(()=>{throw new Error("disk full");});failing.handlers.get("uncaughtException")!(new Error("x"));
 expect(failing.fell).toEqual([70]);
});

test("a real process that throws after an await leaves an exit file with the crash status and names its error on stderr",()=>{
 const dir=mkdtempSync(join(tmpdir(),"wrapper-crash-")),exitFile=join(dir,"exit.json"),script=join(dir,"wrapper.ts");
 writeFileSync(script,`import{writeFileSync}from"node:fs";import{installWrapperCrashExitV1}from${JSON.stringify(join(import.meta.dir,"../🟦️.ts"))};
installWrapperCrashExitV1({exit:70,on:(event,handler)=>process.on(event,handler),print:text=>console.error(text),end:exit=>{writeFileSync(${JSON.stringify(exitFile)},JSON.stringify({exit}));process.exit(0);},fallback:exit=>process.exit(exit)});
await new Promise(done=>setTimeout(done,5));
const stages=undefined as unknown as {some:()=>boolean};
stages.some();`);
 try{
  const result=spawnSync(process.execPath,[script],{encoding:"utf8"});
  expect(result.status).toBe(0);expect(existsSync(exitFile)).toBe(true);
  expect(JSON.parse(readFileSync(exitFile,"utf8"))).toEqual({exit:70});
  expect(result.stderr).toContain("wrapper crashed: TypeError");expect(result.stderr).toContain("Wrapper abgestürzt");
 }finally{for(const file of[exitFile,script])try{unlinkSync(file);}catch{}rmdirSync(dir);}
});
