import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {EventEmitter} from "node:events";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Writable} from "node:stream";
import {setTimeout as sleep} from "node:timers/promises";
import {awaitBlockingStdioExitV1} from "../../⌨️command/🌊️relay/🟦️.ts";
import {processPidEndedV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {processPidExistsV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🫀️pid-existence/🟦️.ts";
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
test("the front door of the repo process arms the terminal bound of a capacity run",async()=>{
 expect(await buildDoorProcessPortsV1().settle?.()).toMatchObject({exited:expect.any(Function),returned:expect.any(Function)});
});

const silent=()=>new Writable({write(_c,_e,done){done();}});

const zombie=async():Promise<Readonly<{pid:number;holder:ReturnType<typeof spawn>}>>=>{
 const holder=spawn("python3",["-c","import subprocess,time;print(subprocess.Popen(['true']).pid,flush=True);time.sleep(30)"],{stdio:["ignore","pipe","ignore"]});
 const pid=await new Promise<number>(resolve=>holder.stdout!.once("data",chunk=>resolve(Number(String(chunk).trim()))));
 await sleep(300);
 return {pid,holder};
};

/** 🧟️ A child that exited but nobody reaped has ended although its pid still exists, a live process has not; `ps` is the second reader of the same table. */
test("an exited process that is not reaped yet counts as ended",async()=>{
 const {pid,holder}=await zombie();
 try{
  const pids={unreaped:pid,running:holder.pid!,reaped:spawnSync("true").pid};
  for(const row of vectors.ended){
   const at=pids[row.child as keyof typeof pids],state=spawnSync("ps",["-p",String(at),"-o","state="],{encoding:"utf8"}).stdout.trim();
   expect(processPidEndedV1(at),row.name).toBe(row.ended);expect(processPidExistsV1(at),row.name).toBe(row.exists);
   expect(state===""||state.startsWith("Z"),row.name).toBe(row.ended);
  }
 }finally{holder.kill("SIGKILL");}
});

/** 💀️ A child that has ended and whose `exit` event never came settles by the watch instead of keeping the wrapper alive; its status is unknown and stays unknown. */
test("the relay settles without a status when the child ended and no exit event ever came",async()=>{
 const {pid,holder}=await zombie();
 try{
  const ghost=Object.assign(new EventEmitter(),{pid,stdout:null,stderr:null}),started=Date.now();
  let notice="";const heard=new Writable({write(chunk,_encoding,done){notice+=chunk;done();}});
  const outcome=await awaitBlockingStdioExitV1(ghost as never,{stdout:silent() as never,stderr:heard as never},50,200,vectors.lost);
  expect(notice,"the notice goes to the passed stream").toContain(String(pid));
  expect(outcome).toEqual({code:null,signal:null});
  expect(Date.now()-started).toBeGreaterThanOrEqual(vectors.lost.graceMilliseconds);expect(Date.now()-started).toBeLessThan(vectors.lost.maximumMilliseconds);
 }finally{holder.kill("SIGKILL");}
});

/** 🔢️ A child whose status the runtime knows (`exitCode`) but whose `exit` event never came settles with that status, not with a guess. */
test("the relay settles with the known status when the exit event never came",async()=>{
 const live=spawn("sh",["-c","sleep 30"]);
 try{
  Object.defineProperty(live,"exitCode",{value:vectors.lost.knownStatus,configurable:true});
  const started=Date.now(),outcome=await awaitBlockingStdioExitV1(live,{stdout:silent() as never,stderr:silent() as never},50,200,vectors.lost);
  expect(outcome.code).toBe(vectors.lost.knownStatus);expect(Date.now()-started).toBeLessThan(vectors.lost.maximumMilliseconds);
 }finally{live.kill("SIGKILL");}
});

test("a child that still runs is waited for, however long no event comes",async()=>{
 const live=spawn("sh",["-c","sleep 30"]);
 try{
  const ghost=Object.assign(new EventEmitter(),{pid:live.pid,stdout:null,stderr:null});
  const settled=awaitBlockingStdioExitV1(ghost as never,{stdout:silent() as never,stderr:silent() as never},50,200,vectors.lost).then(()=>"settled");
  expect(await Promise.race([settled,sleep(vectors.lost.graceMilliseconds*3).then(()=>"waiting")])).toBe("waiting");
  ghost.emit("exit",0,null);expect(await settled).toBe("settled");
 }finally{live.kill("SIGKILL");}
});
