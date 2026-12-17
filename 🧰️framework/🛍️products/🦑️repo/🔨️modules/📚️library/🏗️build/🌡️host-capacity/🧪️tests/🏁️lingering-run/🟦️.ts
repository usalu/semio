import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {EventEmitter} from "node:events";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Writable} from "node:stream";
import {setTimeout as sleep} from "node:timers/promises";
import {awaitBlockingStdioExitV1,processExistsV1,processZombieV1} from "../../⌨️command/🌊️relay/🟦️.ts";
import {buildDoorProcessPortsV1} from "../../../🚪️door/🟦️.ts";
import vectors from "./vectors.json";

const drivers={command:join(import.meta.dir,"..","🌊️blocking-stdio","📜️driver.ts"),door:join(import.meta.dir,"📜️door-driver.ts")};
const direct=(command:readonly string[]):number=>{const {status,signal}=spawnSync(command[0]!,command.slice(1),{stdio:"ignore"});return status??128+(signal==="SIGTERM"?15:9);};

/** 🏁️ Shared vectors `vectors.json` (`oracle.py` observes the same exits without any wrapper; `entry` names the code that starts the wrapper: the capacity command itself, or the front door that the `repo` binary really runs): `repo capacity run` leaves promptly with the exit status of its command, whether the command succeeded, failed or was killed by SIGTERM, whether a grandchild still holds the output, and whether something leaves the wrapper alive after the command ended. */
for(const row of vectors.cases)test(`repo capacity run leaves with the status of its command: ${row.name}`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"lr-")),started=Date.now();
 try{
  const child=spawn(process.execPath,[drivers[("entry" in row?row.entry:"command") as keyof typeof drivers],directory,...row.command],{stdio:["ignore","pipe","pipe"],env:{...process.env,...row.environment}});
  let stdout="",diagnostics="";child.stdout.on("data",chunk=>{stdout+=chunk;});child.stderr.on("data",chunk=>{diagnostics+=chunk;});
  const code=await new Promise<number|null>(resolve=>child.once("close",resolve));
  const background=/background (\d+)/u.exec(stdout);if(background)try{process.kill(Number(background[1]));}catch{}
  expect(code).toBe(row.exit);expect(code).toBe(direct(row.command));
  expect(Date.now()-started).toBeLessThan(row.maximumMilliseconds);
  if(row.diagnostic!==null)expect(diagnostics).toContain(row.diagnostic);
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);

/** 🚪️ The ports of the real front door arm the terminal bound of a `capacity run`: the front door answers `repo capacity run` itself, so a bound that only the script entry wires never reaches the binary. */
test("the front door of the repo process arms the terminal bound of a capacity run",()=>{
 expect(buildDoorProcessPortsV1().settle?.()).toMatchObject({exited:expect.any(Function),returned:expect.any(Function)});
});

const silent=()=>new Writable({write(_c,_e,done){done();}});

const zombie=async():Promise<Readonly<{pid:number;holder:ReturnType<typeof spawn>}>>=>{
 const holder=spawn("python3",["-c","import subprocess,time;print(subprocess.Popen(['true']).pid,flush=True);time.sleep(30)"],{stdio:["ignore","pipe","ignore"]});
 const pid=await new Promise<number>(resolve=>holder.stdout!.once("data",chunk=>resolve(Number(String(chunk).trim()))));
 await sleep(300);
 return {pid,holder};
};

/** 🧟️ A child that exited but nobody reaped is no running process, and a live process is not mistaken for it. */
test("an exited process that is not reaped yet does not count as running",async()=>{
 const {pid,holder}=await zombie();
 try{
  expect(processZombieV1(pid)).toBe(true);expect(processExistsV1(pid)).toBe(false);
  expect(processExistsV1(holder.pid!)).toBe(true);expect(processZombieV1(holder.pid!)).toBe(false);
 }finally{holder.kill("SIGKILL");}
});

/** 💀️ A child whose process is a zombie and whose `exit` event never came settles by the poll instead of keeping the wrapper alive. */
test("the relay settles when the child process is a zombie and no exit event ever came",async()=>{
 const {pid,holder}=await zombie();
 try{
  const ghost=Object.assign(new EventEmitter(),{pid,stdout:null,stderr:null}),started=Date.now();
  const outcome=await awaitBlockingStdioExitV1(ghost as never,{stdout:silent() as never,stderr:silent() as never},50,200,50);
  expect(outcome.signal).toBe("SIGKILL");expect(Date.now()-started).toBeLessThan(3000);
 }finally{holder.kill("SIGKILL");}
});

/** 🔢️ A child whose status the runtime knows (`exitCode`) but whose `exit` event never came settles with that status, not with a guess. */
test("the relay settles with the known status when the exit event never came",async()=>{
 const live=spawn("sh",["-c","sleep 30"]);
 try{
  Object.defineProperty(live,"exitCode",{value:6,configurable:true});
  const started=Date.now(),outcome=await awaitBlockingStdioExitV1(live,{stdout:silent() as never,stderr:silent() as never},50,200,50);
  expect(outcome.code).toBe(6);expect(Date.now()-started).toBeLessThan(3000);
 }finally{live.kill("SIGKILL");}
});
