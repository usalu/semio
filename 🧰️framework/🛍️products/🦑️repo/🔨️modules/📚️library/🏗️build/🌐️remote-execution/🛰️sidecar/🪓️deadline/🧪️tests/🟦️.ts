import {expect,test} from "bun:test";
import {join} from "node:path";

test("a process whose main thread is held in a synchronous loop after the deadline was armed is ended with SIGKILL by the thread, in about the declared time",async()=>{
 const child=Bun.spawn([process.execPath,join(import.meta.dir,"🧱️held.ts"),"400"],{stdout:"pipe",stderr:"pipe"});
 const began=Date.now(),watchdog=setTimeout(()=>child.kill("SIGKILL"),30000);
 try{
  await child.exited;
  expect(child.signalCode).toBe("SIGKILL");
  expect(Date.now()-began,"ended by the deadline thread, not by the watchdog of this test").toBeLessThan(20000);
  expect(await new Response(child.stdout as ReadableStream).text()).toContain("armed");
 }finally{clearTimeout(watchdog);}
},60000);

test("a deadline that is never armed leaves the process alone",async()=>{
 const child=Bun.spawn([process.execPath,"-e",`import {startSidecarDeadlineV1} from ${JSON.stringify(join(import.meta.dir,"..","🟦️.ts"))};startSidecarDeadlineV1();await Bun.sleep(700);process.exit(0);`],{stdout:"pipe",stderr:"pipe"});
 expect(await child.exited).toBe(0);
});
