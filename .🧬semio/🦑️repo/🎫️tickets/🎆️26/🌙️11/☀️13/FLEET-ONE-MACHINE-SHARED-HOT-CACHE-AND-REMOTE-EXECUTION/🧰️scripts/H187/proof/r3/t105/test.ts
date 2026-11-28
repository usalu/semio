/** 🛟️ Contract: a successor that cannot take over (a corrupt index makes it end, a slow one does not listen in time) never ends the service: the old process keeps serving without a failed request, the launcher says in both languages that the hand-over failed and, once the hand-over is older than its bound, that it is overdue, and the next try takes over. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const launcherModule="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H187/proof/r3/m103.ts";

test("two successors that end before they listen and a third that listens late leave no gap: generation 1 serves until generation 2 takes over, and the launcher reports the failure and the overdue hand-over",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"sidecar-handover-failed-"));scratch.push(folder);
 const entry=join(folder,"role.ts"),runner=join(folder,"run.ts"),count=join(folder,"count"),probe=Bun.serve({port:0,hostname:"127.0.0.1",fetch:()=>new Response("")}),port=probe.port;probe.stop(true);
 writeFileSync(entry,`
import {existsSync,readFileSync,writeFileSync} from "node:fs";
const successor=process.env.SEMIO_SIDECAR_SUCCESSOR==="1",generation=successor?"2":"1",file=${JSON.stringify(count)};
const number=successor?(existsSync(file)?Number(readFileSync(file,"utf8")):0)+1:0;
if(successor)writeFileSync(file,String(number));
if(successor&&number<=2)process.exit(1);
if(successor&&number===3)await Bun.sleep(1000);
const server=Bun.serve({port:${port},hostname:"127.0.0.1",reusePort:true,fetch:async()=>{await new Promise(done=>setTimeout(done,5));return new Response(generation);}});
process.send?.({type:"listening"});
if(!successor)setTimeout(()=>{process.send?.({type:"successor"});},500);
process.on("SIGTERM",async()=>{await server.stop(false);process.exit(75);});
setInterval(()=>{},1000);
`);
 writeFileSync(runner,`import {REMOTE_EXECUTION_SIDECAR_RESTART_V1,runRemoteExecutionSidecarLauncherV1} from ${JSON.stringify(launcherModule)};\nawait runRemoteExecutionSidecarLauncherV1("cache",${JSON.stringify(entry)},{},{...REMOTE_EXECUTION_SIDECAR_RESTART_V1,handoverMilliseconds:1500,handoverAttempts:2,handoverRetryMilliseconds:100,handoverRetryAfterMilliseconds:700});\n`);
 const launcher=Bun.spawn([process.execPath,runner],{stdout:"pipe",stderr:"pipe"});
 const failures:string[]=[],seen:Record<string,number>={};let running=true,stderr="";
 void (async()=>{for await(const chunk of launcher.stderr as unknown as AsyncIterable<Uint8Array>)stderr+=new TextDecoder().decode(chunk);})();
 try{
  for(let attempt=0;attempt<100;attempt++){try{if((await fetch(`http://127.0.0.1:${port}/`)).status===200)break;}catch{}await new Promise(done=>setTimeout(done,50));}
  const client=async():Promise<void>=>{while(running){try{const response=await fetch(`http://127.0.0.1:${port}/`),text=await response.text();if(response.status!==200)failures.push(String(response.status));else seen[text]=(seen[text]??0)+1;}catch(error){failures.push(String((error as Error).message));}}};
  const clients=Array.from({length:4},()=>client());
  const deadline=Date.now()+15000;while(Date.now()<deadline&&!((seen["2"]??0)>0&&stderr.includes("still does not listen")))await new Promise(done=>setTimeout(done,100));
  await new Promise(done=>setTimeout(done,500));
  running=false;await Promise.all(clients);
  expect(failures,"no request failed while two successors ended and a third loaded").toEqual([]);
  expect(seen["1"]??0).toBeGreaterThan(0);expect(seen["2"]??0,"the third successor took over").toBeGreaterThan(0);
  expect(await (await fetch(`http://127.0.0.1:${port}/`)).text()).toBe("2");
  expect(stderr).toContain("could not take over");expect(stderr).toContain("konnte nicht übernehmen");
  expect(stderr).toContain("the old process keeps serving");expect(stderr).toContain("bedient ohne Lücke weiter");
  expect(stderr,"the hand-over was older than its bound before the third successor listened").toContain("still does not listen");expect(stderr).toContain("lauscht noch nicht");
 }finally{running=false;launcher.kill("SIGTERM");await launcher.exited;}
},60000);
