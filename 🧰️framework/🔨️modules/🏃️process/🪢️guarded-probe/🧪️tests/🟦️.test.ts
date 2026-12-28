import {afterAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {guardedProgramV1,guardedSpawnSyncV1,guardedToolProgramV1,probeGuardV1} from "../🟨️.mjs";
import {importProbeProgramV1} from "../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs";
import cases from "./🔣️.json" with {type:"json"};

/** 🪢️ A synchronous probe never outlives its parent, answers like `spawnSync`, ends at its own deadline, and the boot program guards with the same text.
 * @see ../🟨️.mjs */
const directory=realpathSync(mkdtempSync(join(tmpdir(),"guarded-probe-"))),started:number[]=[];
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};
const until=async(condition:()=>boolean,milliseconds:number):Promise<boolean>=>{for(const end=Date.now()+milliseconds;!condition();await Bun.sleep(50))if(Date.now()>end)return false;return true;};
afterAll(()=>{for(const pid of started)if(alive(pid))process.kill(pid,"SIGKILL");rmSync(directory,{recursive:true,force:true});});

test("a parent blocked in a synchronous probe and killed hard takes the probe with it",async()=>{
 const pid=join(directory,"probe.pid"),parent=join(directory,"parent.mjs");
 const body=`require("node:fs").writeFileSync(${JSON.stringify(pid)},String(process.pid));${cases.hang}`;
 writeFileSync(parent,`import {guardedProgramV1,guardedSpawnSyncV1} from ${JSON.stringify(pathToFileURL(resolve(import.meta.dir,"../🟨️.mjs")).href)};\nguardedSpawnSyncV1(process.execPath,["--eval",guardedProgramV1(${JSON.stringify(body)},600000)],{timeout:600000});\n`);
 const running=spawn(process.execPath,[parent],{stdio:"ignore"});started.push(running.pid!);
 expect(await until(()=>existsSync(pid)&&readFileSync(pid,"utf8")!=="",30_000),"the probe runs").toBe(true);
 const probe=Number(readFileSync(pid,"utf8"));started.push(probe);
 running.kill("SIGKILL");
 expect(await until(()=>!alive(probe),cases.boundMilliseconds)).toBe(true);
},60_000);

test("answers text and status, ends at its own deadline, and a probe that finished is not held by its guard",()=>{
 const said=guardedSpawnSyncV1(process.execPath,["--eval",guardedProgramV1(`process.stdout.write(${JSON.stringify(cases.answers.text)});process.exitCode=${cases.answers.status};`)]);
 expect([said.status,said.stdout,said.error]).toEqual([cases.answers.status,cases.answers.text,undefined]);
 const at=Date.now(),hung=guardedSpawnSyncV1(process.execPath,["--eval",guardedProgramV1(cases.hang,cases.deadlineMilliseconds)],{timeout:600000});
 expect(hung.signal).toBe("SIGKILL");
 expect(Date.now()-at).toBeLessThan(cases.deadlineMilliseconds+cases.boundMilliseconds);
},60_000);

test("a tool that cannot guard itself is killed when the parent of its probe is killed hard",async()=>{
 const pid=join(directory,"tool.pid"),parent=join(directory,"tool-parent.mjs"),tool=`require("node:fs").writeFileSync(${JSON.stringify(pid)},String(process.pid));${cases.hang}`;
 writeFileSync(parent,`import {spawn} from "node:child_process";\nimport {guardedToolProgramV1} from ${JSON.stringify(pathToFileURL(resolve(import.meta.dir,"../🟨️.mjs")).href)};\nspawn(process.execPath,["-e",guardedToolProgramV1(process.execPath,["-e",${JSON.stringify(tool)}],600000)],{stdio:["pipe","ignore","ignore"]});\nsetInterval(()=>{},1000);\n`);
 const running=spawn(process.execPath,[parent],{stdio:"ignore"});started.push(running.pid!);
 expect(await until(()=>existsSync(pid)&&readFileSync(pid,"utf8")!=="",30_000),"the tool runs").toBe(true);
 const grandchild=Number(readFileSync(pid,"utf8"));started.push(grandchild);
 running.kill("SIGKILL");
 expect(await until(()=>!alive(grandchild),cases.boundMilliseconds)).toBe(true);
},60_000);

test("the boot program guards with the same text and nothing is left",async()=>{
 expect(importProbeProgramV1([],1000)).toContain(JSON.stringify(probeGuardV1));
 expect(started.length).toBeLessThanOrEqual(cases.maximumProcesses);
 expect(await until(()=>started.every(pid=>!alive(pid)),cases.boundMilliseconds)).toBe(true);
});
