/** 💥️ Contract: a crashing wrapper writes its error and ends with its exit status once; a failing end falls back to the plain exit.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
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
