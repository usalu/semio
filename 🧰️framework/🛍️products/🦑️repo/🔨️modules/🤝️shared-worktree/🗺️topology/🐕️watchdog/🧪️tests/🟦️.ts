import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import Ajv from "ajv";
import {createServer} from "node:net";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {WATCHDOG_POLICY_V1,WATCHDOG_STATE_ZERO_V1,decideWatchdogV1,requireWatchdogShapeV1,watchdogPartsV1,watchdogTextV1,type WatchdogLimitsV1,type WatchdogStateV1} from "../🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import law from "./🔣️.json" with {type:"json"};

setDefaultTimeout(120_000);
const python=testPythonV1(),oracle=join(import.meta.dirname,"🐍️oracle.py"),directory=join(import.meta.dirname,".."),policyText=readFileSync(join(directory,"🔣️.json"),"utf8"),program=join(directory,"🐚️.sh"),sh=Bun.which("sh"),powershell=Bun.which("pwsh")??Bun.which("powershell");
const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`watchdog-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const limitsOf=(over:Record<string,number>):WatchdogLimitsV1=>({...policy.limits,...over});
const policyWith=(over:Record<string,number>):string=>Object.entries(over).reduce((text,[key,value])=>{const changed=text.replace(new RegExp(`("${key}": )\\d+`,"u"),`$1${value}`);if(changed===text&&policy.limits[key as keyof typeof policy.limits]!==value)throw Error(`No such limit ${key}`);return changed;},policyText);
const environment=(root:string,over:Record<string,number>={}):Record<string,string>=>{const file=join(root,"policy.json");writeFileSync(file,policyWith(over));return {...process.env as Record<string,string>,WATCHDOG_POLICY:file,WATCHDOG_STATE_DIR:join(root,"state"),WATCHDOG_EVIDENCE_DIR:join(root,"evidence"),WATCHDOG_CONF:join(root,"watchdog.conf")};};

const listen=(banner:boolean,port=0):Promise<{port:number;close:()=>Promise<void>}>=>new Promise(resolve=>{const sockets=new Set<{destroy:()=>void}>(),server=createServer(socket=>{sockets.add(socket);if(banner)socket.write("SSH-2.0-test\r\n");socket.on("error",()=>{});});server.listen(port,"localhost",()=>resolve({port:(server.address() as {port:number}).port,close:()=>new Promise(done=>{for(const socket of sockets)socket.destroy();server.close(()=>done());})}));});
const sshTestable=process.platform==="win32"||sh===null||(Bun.which("nc")===null&&Bun.which("bash")===null);
test("the policy and the fixture follow the schema, with Ajv and with the repo validator, and the shell reader finds every key once on its own line",()=>{
 const ajv=new Ajv({strict:true,allowUnionTypes:true});
 for(const [definition,value] of [["Policy",policy],["Fixture",law]] as const){
  expect(ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${definition}`})(value),definition).toBe(true);
  requireWatchdogShapeV1(definition,value);
 }
 expect(()=>requireWatchdogShapeV1("Policy",{...policy,limits:{...policy.limits,surprise:1}})).toThrow();
 const keys=[...policyText.matchAll(/^\s*"([A-Za-z]+)":/gmu)].map(match=>match[1]!);
 for(const key of Object.keys({...policy.limits,...policy.paths,...policy.labels,...policy.texts}))expect(keys.filter(found=>found===key),key).toHaveLength(1);
 expect(policy.probes).toEqual(["exec","home","worktree","state","ssh"]);
 for(const id of policy.probes){expect(readFileSync(program,"utf8")).toContain(`probe_${id}() {`);expect(readFileSync(join(directory,"🔵️.ps1"),"utf8")).toContain(`${id} = {`);}
});

test("every step of the decision law is answered as written by the TypeScript decision and by the Python oracle",()=>{
 for(const item of law.cases){
  let state:WatchdogStateV1={...WATCHDOG_STATE_ZERO_V1,reboots:item.reboots};
  const actions:string[]=[];
  for(const step of item.steps){const decided=decideWatchdogV1(limitsOf(item.limits),state,step);actions.push(decided.action);state=decided.state;}
  expect(actions,item.name).toEqual(item.steps.map(step=>step.action));
 }
 if(python){
  const run=Bun.spawnSync([python,"-I",oracle,"cases"],{stdout:"pipe",stderr:"pipe",windowsHide:true});
  expect(run.exitCode,run.stderr.toString()).toBe(0);
  const found=JSON.parse(run.stdout.toString()) as Record<string,string[]>;
  for(const item of law.cases)expect(found[item.name],`${item.name} (oracle)`).toEqual(item.steps.map(step=>step.action));
 }
});

test.skipIf(process.platform==="win32"||sh===null)("the shell program answers every step of the decision law as written, reading the limits from the policy file",()=>{
 for(const item of law.cases){
  const root=temp("decide"),env={...environment(root,item.limits),WATCHDOG_STATE_FILE:join(root,"state")};
  writeFileSync(env["WATCHDOG_STATE_FILE"]!,`failures=0\nsince=0\nstage=ok\nstageAt=0\nreboots=${item.reboots.join(" ")}\n`);
  const actions=item.steps.map(step=>{const run=Bun.spawnSync([sh!,program,"decide",String(step.at),String(step.uptime),step.failed?"1":"0"],{env,stdout:"pipe",stderr:"pipe"});expect(run.exitCode,run.stderr.toString()).toBe(0);return run.stdout.toString().trim();});
  expect(actions,item.name).toEqual(item.steps.map(step=>step.action));
 }
});

test.skipIf(powershell===null)("the PowerShell program answers every step of the decision law as written",()=>{
 for(const item of law.cases){
  const root=temp("ps"),env=environment(root,item.limits),state=join(root,"state.json");
  writeFileSync(state,JSON.stringify({failures:0,since:0,stage:"ok",stageAt:0,reboots:item.reboots}));
  const actions=item.steps.map(step=>{const run=Bun.spawnSync([powershell!,"-NoProfile","-File",join(directory,"🔵️.ps1"),"decide","-State",state,"-At",String(step.at),"-Uptime",String(step.uptime),"-Failed",step.failed?"1":"0"],{env,stdout:"pipe",stderr:"pipe"});expect(run.exitCode,run.stderr.toString()).toBe(0);return run.stdout.toString().trim();});
  expect(actions,item.name).toEqual(item.steps.map(step=>step.action));
 }
});

test.skipIf(process.platform==="win32"||sh===null)("a probe counts only after it succeeded once, a vanished home is then a failure, and a state file that cannot be removed fails the state probe",()=>{
 const root=temp("probes"),env=environment(root,{probeTimeoutSeconds:5}),home=join(root,"home"),entry=join(root,"entry");
 mkdirSync(home);mkdirSync(entry);mkdirSync(join(root,"state"));
 writeFileSync(env["WATCHDOG_CONF"]!,`home=${home}\nworktree=${join(root,"absent")}\nstate=${entry}\nsshPort=\n`);
 const probes=():string=>{const run=Bun.spawnSync([sh!,program,"probes"],{env,stdout:"pipe",stderr:"pipe"});expect(run.exitCode,run.stderr.toString()).toBe(0);return run.stdout.toString().trim();};
 expect(probes()).toBe("");
 expect(existsSync(join(root,"state","seen.home"))).toBe(true);
 expect(existsSync(join(root,"state","seen.state"))).toBe(true);
 expect(existsSync(join(root,"state","seen.worktree"))).toBe(false);
 expect(readdirSync(entry)).toEqual([]);
 rmSync(home,{recursive:true});
 expect(probes()).toBe("home");
 rmSync(entry,{recursive:true});
 expect(probes().split(" ").sort()).toEqual(["home","state"]);
});

test.skipIf(sshTestable)("the ssh probe wants the banner: a listener that answers passes, one that accepts and stays silent fails within the probe limit",async()=>{
 const root=temp("ssh"),env=environment(root,{probeTimeoutSeconds:4});
 mkdirSync(join(root,"state"));
 const probes=async():Promise<string>=>{const run=Bun.spawn([sh!,program,"probes"],{env,stdout:"pipe",stderr:"pipe"});const text=await new Response(run.stdout).text();await run.exited;return text.trim();};
 const first=await listen(true);
 writeFileSync(env["WATCHDOG_CONF"]!,`sshPort=${first.port}\n`);
 expect(await probes()).toBe("");
 expect(existsSync(join(root,"state","seen.ssh"))).toBe(true);
 await first.close();
 const silent=await listen(false,first.port);
 const started=Date.now();
 expect(await probes()).toBe("ssh");
 expect(Date.now()-started).toBeLessThan(15_000);
 await silent.close();
});

test.skipIf(sshTestable)("the incident of 2026-12-13: a sshd that accepts and stays silent and a home that no longer answers fail the ssh and home probes of a machine whose kernel and shell still run",async()=>{
 const root=temp("incident"),env=environment(root,{probeTimeoutSeconds:4}),home=join(root,"home"),entry=join(root,"entry"),tree=join(root,"tree");
 for(const directory of [home,entry,tree,join(root,"state")])mkdirSync(directory);
 const probes=async():Promise<string>=>{const run=Bun.spawn([sh!,program,"probes"],{env,stdout:"pipe",stderr:"pipe"});const text=await new Response(run.stdout).text();await run.exited;return text.trim();};
 const healthy=await listen(true);
 writeFileSync(env["WATCHDOG_CONF"]!,`home=${home}\nworktree=${tree}\nstate=${entry}\nsshPort=${healthy.port}\n`);
 expect(await probes()).toBe("");
 await healthy.close();
 const wedged=await listen(false,healthy.port);
 rmSync(home,{recursive:true});rmSync(tree,{recursive:true});
 expect((await probes()).split(" ").sort()).toEqual(["home","ssh","worktree"]);
 await wedged.close();
});

test.skipIf(process.platform==="win32"||sh===null)("a failed tick is logged and the first escalation captures evidence into the evidence directory and nothing else",()=>{
 const root=temp("tick"),env=environment(root,{windowSeconds:0,failureThreshold:1,bootGraceSeconds:0,commandSeconds:3,probeTimeoutSeconds:5,evidenceKeep:2}),home=join(root,"home");
 mkdirSync(home);mkdirSync(join(root,"state"));
 writeFileSync(env["WATCHDOG_CONF"]!,`home=${home}\n`);
 const tick=():void=>{const run=Bun.spawnSync([sh!,program,"tick"],{env,stdout:"pipe",stderr:"pipe"});expect(run.exitCode,run.stderr.toString()).toBe(0);};
 tick();
 expect(readdirSync(join(root,"evidence"))).toEqual([]);
 rmSync(home,{recursive:true});
 tick();
 const names=readdirSync(join(root,"evidence")),captures=names.filter(name=>name.endsWith("-evidence"));
 expect(captures).toHaveLength(1);
 expect(readdirSync(join(root,"evidence",captures[0]!))).toEqual(expect.arrayContaining(["ps.txt","mount.txt","df.txt","uptime.txt"]));
 const log=readFileSync(join(root,"evidence","decisions.log"),"utf8");
 expect(log).toContain("failed probes: home");
 expect(log).toContain(watchdogTextV1("evidence",{seconds:0,directory:join(root,"evidence")}));
 expect(readFileSync(join(root,"state","state"),"utf8")).toContain("stage=evidence");
 expect(readFileSync(join(root,"state","heartbeat"),"utf8").trim()).toMatch(/^\d+$/u);
});

test("every platform declares one service, its program, state and evidence directories outside the worktree, in English and German texts",()=>{
 const macos=watchdogPartsV1("macos","__WORKER_HOME__/Documents/semio","__WORKER_HOME__/entry"),linux=watchdogPartsV1("linux","__WORKER_HOME__/semio","__WORKER_HOME__/entry"),windows=watchdogPartsV1("windows","C:\\semio","__WORKER_HOME__\\entry");
 expect(macos["watchdog-target"]).toBe("/Library/LaunchDaemons/tech.semio.fleet.watchdog.plist");
 expect(macos["watchdog-definition"]).toContain("<key>StartInterval</key><integer>30</integer>");
 expect(macos["watchdog-definition"]).toContain("/Library/Application Support/semio/watchdog/watchdog.sh");
 expect(macos["watchdog-config"]).toBe("home=__WORKER_HOME__\nworktree=__WORKER_HOME__/Documents/semio\nstate=__WORKER_HOME__/entry\nsshPort=__SSH_PORT__");
 expect(linux["watchdog-target"]).toBe("/etc/systemd/system/semio-fleet-watchdog.service");
 expect(linux["watchdog-timer-target"]).toBe("/etc/systemd/system/semio-fleet-watchdog.timer");
 expect(linux["watchdog-timer-definition"]).toContain("OnUnitActiveSec=30");
 expect(linux["watchdog-definition"]).toContain('ExecStart=/bin/sh "/usr/local/libexec/semio-watchdog/watchdog.sh" tick');
 expect(windows["watchdog-target"]).toBe("semio-fleet-watchdog");
 expect(windows["watchdog-definition"]).toContain("<UserId>S-1-5-18</UserId>");
 expect(windows["watchdog-definition"]).toContain('watchdog.ps1" run');
 for(const parts of [macos,linux,windows])for(const path of [parts["watchdog-program-directory"]!,parts["watchdog-state-directory"]!,parts["watchdog-evidence-directory"]!])expect(path).not.toContain("semio/Documents");
 for(const action of ["evidence","detach","reboot","rate-limited"] as const){const text=watchdogTextV1(action,{seconds:300,directory:"/e",count:3,hours:6});expect(text).not.toContain("{");expect(text).toContain(" / ");}
 expect(WATCHDOG_POLICY_V1.limits.maxReboots).toBe(3);
 expect(WATCHDOG_POLICY_V1.limits.rebootWindowSeconds).toBe(21600);
});

test.skipIf(python===null)("the LaunchDaemon plist parses with the standard library plistlib and runs the program as a tick every interval",()=>{
 const root=temp("plist"),file=join(root,"watchdog.plist");
 writeFileSync(file,watchdogPartsV1("macos","/w","/e")["watchdog-definition"]!);
 const run=Bun.spawnSync([python!,"-I",oracle,"plist",file],{stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 const value=JSON.parse(run.stdout.toString());
 expect(value.Label).toBe("tech.semio.fleet.watchdog");
 expect(value.StartInterval).toBe(policy.limits.intervalSeconds);
 expect(value.RunAtLoad).toBe(true);
 expect(value.ProgramArguments).toEqual(["/bin/sh",`${policy.paths.macosProgram}/watchdog.sh`,"tick"]);
});
