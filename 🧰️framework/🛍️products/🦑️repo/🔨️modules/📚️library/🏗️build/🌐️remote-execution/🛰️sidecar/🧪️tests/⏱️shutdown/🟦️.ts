/** ⏱️ Contract: a stop ends in declared seconds. A child whose event loop is held by a long synchronous stretch cannot answer SIGTERM; the launcher ends it with SIGKILL at the shutdown bound plus its margin, says so in both languages, and starts the next child, so the role is back with new code without waiting for a loop that never turns. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {processPidExistsV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const launcherModule=join(import.meta.dir,"..","..","🟦️.ts");

test("a child that is stuck in a synchronous loop when it is told to stop is ended by the launcher at the shutdown bound, and the launcher says so in both languages",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"sidecar-shutdown-"));scratch.push(folder);
 const entry=join(folder,"role.ts"),runner=join(folder,"run.ts"),pidFile=join(folder,"pid");
 writeFileSync(entry,`import {writeFileSync} from "node:fs";\nwriteFileSync(${JSON.stringify(pidFile)},String(process.pid));\nprocess.on("SIGTERM",()=>{});\nsetTimeout(()=>{for(;;){}},200);\nsetInterval(()=>{},1000);\n`);
 writeFileSync(runner,`import {REMOTE_EXECUTION_SIDECAR_RESTART_V1,runRemoteExecutionSidecarLauncherV1} from ${JSON.stringify(launcherModule)};\nawait runRemoteExecutionSidecarLauncherV1("cache",${JSON.stringify(entry)},{},{...REMOTE_EXECUTION_SIDECAR_RESTART_V1,shutdownMilliseconds:300,killMarginMilliseconds:100});\n`);
 const launcher=Bun.spawn([process.execPath,runner],{stdout:"pipe",stderr:"pipe"});let stderr="";
 void (async()=>{for await(const chunk of launcher.stderr as unknown as AsyncIterable<Uint8Array>)stderr+=new TextDecoder().decode(chunk);})();
 try{
  const deadline=Date.now()+15000;let pid=0;
  while(Date.now()<deadline&&pid===0){try{pid=Number(readFileSync(pidFile,"utf8"));}catch{}await new Promise(done=>setTimeout(done,50));}
  expect(pid).toBeGreaterThan(0);
  await new Promise(done=>setTimeout(done,500));
  const told=Date.now();launcher.kill("SIGTERM");
  while(Date.now()-told<10000&&processPidExistsV1(pid))await new Promise(done=>setTimeout(done,25));
  expect(processPidExistsV1(pid),"the stuck child is gone").toBe(false);
  expect(Date.now()-told,"within the bound plus margin, plus scheduling").toBeLessThan(3000);
  await launcher.exited;
  expect(stderr).toContain("stopping did not finish within");expect(stderr).toContain("das Anhalten wurde nicht innerhalb von");
 }finally{try{launcher.kill("SIGKILL");}catch{}}
},60000);
