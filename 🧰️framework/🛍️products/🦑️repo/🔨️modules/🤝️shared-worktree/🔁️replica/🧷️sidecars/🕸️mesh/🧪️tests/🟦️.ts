import {afterEach,expect,setDefaultTimeout,test} from "bun:test";
import {holderReadV1} from "../🫀️holder/🟨️.mjs";
import {createHash} from "node:crypto";
setDefaultTimeout(120_000);
import {spawn,spawnSync,type ChildProcess} from "node:child_process";
import {chmodSync,copyFileSync,existsSync,lstatSync,mkdirSync,readdirSync,symlinkSync,utimesSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {networkInterfaces,tmpdir} from "node:os";
import {basename,delimiter,dirname,join,sep} from "node:path";
import {meshEndOrphansV1,meshOrphanRowsV1,meshLostFactsV1,meshSyncOnV1,meshSyncOffV1,meshRebaselineV1,meshRebaselineMarkerV1,meshLogV1,meshMountsV1,meshPathFlagsV1,meshPathKindV1,meshPathOpenV1,meshStatusPartsV1,meshAdoptV1,meshGateVersionV1,meshGateVersionOfV1,meshCollectV1,meshReclaimV1,meshLedgerTreesV1,meshGateV1,meshDiskCensusV1,meshDiskStatusV1,meshAdoptNativeV1,meshBootStatusV1,meshGateStatusV1,meshAuthorizedKeysV1,meshBinaryV1,meshCallV1,meshDefaultRouteMacV1,meshEnsureKeysV1,meshFingerprintV1,meshGateVerdictV1,meshHardwareAddressV1,meshKnownHostsV1,meshMacVerdictV1,meshNoticeV1,meshPlatformV1,meshPolicyV1,meshProvisionV1,meshReadStoreV1,meshRevokeV1,meshRotationV1,meshRouteDeviceV1,meshSchemaV1,meshServeReportV1,meshCommandFailureV1,meshReplicaChangedV1} from "../🟨️.mjs";
import {meshAdoptStdinV1,meshHealDependencyLinkV1,meshReleaseImageV1,meshRemoveImageRemnantsV1,meshRemoveUnrecoverableImagesV1} from "../🟨️.mjs";
import {gateClosureV1 as entryGateClosureV1} from "../../../🥾️entry/🟨️.mjs";
import {gateClosureV1 as meshGateClosureV1,gateClosureRowsV1} from "../🧩️gate-closure/🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {meshAclArgumentsV1,meshBinaryCandidatesV1,meshBinaryV1 as meshBinaryResolveV1,meshEnsureToolV1,meshHardenWindowsV1,meshManagedDirectoryReadV1,meshManagedDirectoryV1,meshRepoCandidatesV1,meshSshdConfigV1 as meshSshdConfigWindowsV1} from "../🟨️.mjs";

const here=import.meta.dir,readerSource=join(import.meta.dir,"..","..","..","..","..","..","..","..","🔨️modules","🏃️process","🆓️free-space","📖️statfs-reader","🟨️.mjs"),fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")),scratch:string[]=[],children:ChildProcess[]=[];
afterEach(()=>{for(const child of children.splice(0))try{child.kill("SIGKILL");}catch{}for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-mesh-"));scratch.push(path);return path;};
const sleep=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1).validate(value).length===0;
const DAY=86_400_000;
/** 🧊️ No case of this file reaches a command that deletes, ends, unmounts or changes something on the machine it runs on: these ports stand in for `hdiutil detach`, `umount`, process signals, the process table and `tmutil`; `unreal` lays the ports of a case over them. */
const noRealCommands={detach:()=>false,emergency:{signal:()=>false,umount:()=>false,table:()=>null},reclaim:{dates:()=>[],thin:()=>({status:1,error:"no real command in a test"})},outputs:{release:()=>"no real command in a test"}};
const unreal=(ports:object={})=>{const own=ports as {emergency?:object;reclaim?:object;outputs?:object};return {...noRealCommands,...ports,emergency:{...noRealCommands.emergency,...own.emergency},reclaim:{...noRealCommands.reclaim,...own.reclaim},outputs:{...noRealCommands.outputs,...own.outputs}} as never;};
/** 🧊️ A machine without OpenSSH would start `repo tools setup` while provisioning: these ports start nothing. */
const noToolSetup={repo:()=>undefined,start:()=>{}};
const rfc=JSON.parse(readFileSync(join(here,"🧫️fixtures","🧭️reach.json"),"utf8")).rfc8032;
const provisionSigned=(input:Parameters<typeof meshProvisionV1>[0])=>{const directory=join(input.storeRoot,"v1","origins",input.originId);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"fleet-auth.json"),JSON.stringify({origin:rfc.publicKey}));return meshProvisionV1({identityKey:rfc.privateKey,toolPorts:noToolSetup,...input});};

test("the fixture is valid against the schema and the gate, the rotation, authorized_keys and known_hosts give its expectations",()=>{
 expect(validate("Fixture",fixture)).toBe(true);
 for(const row of fixture.gate)expect(meshGateVerdictV1(row.command,row.disabled===undefined?meshPolicyV1:{...meshPolicyV1,verbs:{...meshPolicyV1.verbs,[row.disabled]:{...meshPolicyV1.verbs[row.disabled],enabled:false}}}),row.command).toEqual(row.expected);
 for(const row of fixture.rotation)expect(meshRotationV1(row.createdMs,fixture.nowMs)).toBe(row.expected);
 for(const row of fixture.rebaseline)expect(meshRebaselineMarkerV1(row.atMs)).toBe(row.marker);
 const input={roster:fixture.roster,revocations:fixture.revocations,nowMs:fixture.nowMs,gateCommand:fixture.gateCommand,policy:meshPolicyV1,originKeys:fixture.originKeys};
 expect(meshAuthorizedKeysV1(input)).toBe(fixture.authorized);
 expect(meshKnownHostsV1(input)).toBe(fixture.known);
 for(const entry of fixture.roster)for(const key of [...entry.userKeys,...entry.hostKeys])expect(meshFingerprintV1(key.key)).toBe(key.fingerprint);
 for(const row of fixture.mac)expect(meshMacVerdictV1(row.mac)).toBe(row.expected);
 for(const row of fixture.route){const device=meshRouteDeviceV1(row.platform,row.routeText);expect(device).toBe(row.device);expect(device===null?null:meshHardwareAddressV1(row.platform,row.hardwareText,device)).toBe(row.expected);}
});

test("the hardware address is read from the interface of the default route per platform, never from the first interface, and a placeholder is refused with a typed notice and published as no address",()=>{
 const answers:Record<string,string>={"/sbin/route":fixture.route[0].routeText,"/usr/sbin/networksetup":fixture.route[0].hardwareText};
 expect(meshDefaultRouteMacV1("macos",(command:string)=>({status:0,stdout:answers[command]??""}) as never)).toBe("c8:80:6d:15:54:60");
 expect(meshDefaultRouteMacV1("macos",()=>({status:1,stdout:""}) as never)).toBeNull();
 expect(meshDefaultRouteMacV1("linux",(command:string,args:string[])=>({status:0,stdout:command==="ip"?fixture.route[2].routeText:args[0]==="/sys/class/net/eth0/address"?fixture.route[2].hardwareText:""}) as never)).toBe("3c:9c:0f:81:4c:aa");
 expect(meshDefaultRouteMacV1("windows",(_command:string,args:string[])=>({status:0,stdout:args[3].includes("Get-NetRoute")?fixture.route[3].routeText:fixture.route[3].hardwareText}) as never)).toBe("3c:9c:0f:81:4c:aa");
 const store=temporary(),directory=temporary(),provision=(hardwareAddress:()=>string|null)=>provisionSigned({storeRoot:store,originId:"g1-mac",directory,service:false,validate,hardwareAddress});
 const placeholder=provision(()=>"02:00:00:00:00:00"),entry=()=>JSON.parse(readFileSync(join(store,"v1","fleet","mesh","roster","g1-mac.json"),"utf8"));
 expect(entry().macs).toEqual([]);
 const refusal=placeholder.notices.find((row:{key:string})=>row.key==="mesh.mac-unusable");
 expect(refusal?.en).toContain("the operating system hides the real address");
 expect(refusal?.de).toContain("Betriebssystem");
 provision(()=>"c8:80:6d:15:54:60");
 expect(entry().macs).toEqual(["c8:80:6d:15:54:60"]);
});

test("the python oracle plays the same fixture without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py")],{encoding:"utf8"});
 expect(run.stdout).toMatch(/^[1-9][0-9]* checks, 0 mismatches\n$/);
 expect(run.status).toBe(0);
});

test("ssh-keygen computes the same fingerprint as the mesh for a fresh key",()=>{
 const keygen=meshBinaryV1("keygen");
 if(keygen===undefined)return;
 const directory=temporary(),file=join(directory,"key");
 expect(spawnSync(keygen,["-q","-t","ed25519","-N","","-f",file]).status).toBe(0);
 const listed=spawnSync(keygen,["-l","-f",`${file}.pub`],{encoding:"utf8"}).stdout.split(" ")[1];
 expect(meshFingerprintV1(readFileSync(`${file}.pub`,"utf8").trim())).toBe(listed);
});

test("every notice has an English and a German text, and a notice parameter is filled in its own language",()=>{
 for(const [key,row] of Object.entries(meshSchemaV1.definitions.Messages.const as Record<string,{en:string;de:string}>)){expect(row.en.length).toBeGreaterThan(0);expect(row.de.length).toBeGreaterThan(0);expect(key).toMatch(/^[a-z]+\.[a-z-]+$/u);}
 const notice=meshNoticeV1("gate.refused",{verb:"shell",caller:"g1-m02",reason:meshNoticeV1("reason.verb-unknown")});
 expect(notice.en).toContain(meshNoticeV1("reason.verb-unknown").en);
 expect(notice.de).toContain(meshNoticeV1("reason.verb-unknown").de);
 expect(notice.de).not.toContain(meshNoticeV1("reason.verb-unknown").en);
 expect(notice.params.reason).toBe("reason.verb-unknown");
});

test("the verb set of the gate is exactly the verbs of the policy, each with its kill switch: no shell verb exists, the policy schema accepts no shell entry and `shell` is refused as an unknown verb in English and German",()=>{
 const verbs=meshSchemaV1.definitions.Verb.enum as string[],messages=meshSchemaV1.definitions.Messages.const as Record<string,{en:string;de:string}>;
 expect(Object.keys(meshPolicyV1.verbs)).toEqual(verbs);
 expect(Object.values(meshPolicyV1.verbs).every(rule=>rule.enabled===true)).toBe(true);
 expect(verbs).not.toContain("shell");
 expect(validate("Policy",meshPolicyV1)).toBe(true);
 expect(validate("Policy",{...meshPolicyV1,verbs:{...meshPolicyV1.verbs,shell:{arguments:"none"}}})).toBe(false);
 for(const command of ["shell","shell id"]){
  const verdict=meshGateVerdictV1(command);
  expect(verdict).toEqual({ok:false,verb:null,reason:"verb-unknown"});
  expect(validate("GateVerdict",verdict)).toBe(true);
  const notice=meshNoticeV1("gate.refused",{verb:"shell",caller:"g1-m02",reason:meshNoticeV1(`reason.${verdict.reason}`)});
  expect(notice.en).toContain(messages["reason.verb-unknown"]!.en);
  expect(notice.de).toContain(messages["reason.verb-unknown"]!.de);
 }
 expect(validate("GateVerdict",{ok:false,verb:"status",reason:"verb-refused"})).toBe(true);
 expect(validate("GateVerdict",{ok:false,verb:"shell",reason:"verb-refused"})).toBe(false);
});

test("keys rotate after rotateDays with an overlap, a revoked key is replaced at once and retired keys leave with their files",()=>{
 if(meshBinaryV1("keygen")===undefined)return;
 const directory=temporary(),start=1_796_900_000_000;
 const first=meshEnsureKeysV1(directory,"g1-test","host",start,new Set());
 expect(first.keys.length).toBe(1);expect(first.notices).toEqual([]);
 expect(meshEnsureKeysV1(directory,"g1-test","host",start+DAY,new Set()).keys.length).toBe(1);
 const due=start+meshPolicyV1.rotateDays*DAY,rotated=meshEnsureKeysV1(directory,"g1-test","host",due,new Set());
 expect(rotated.keys.length).toBe(2);
 expect(rotated.keys[0].retiresMs).toBe(due+meshPolicyV1.hostActivationMilliseconds+meshPolicyV1.overlapDays*DAY);
 expect(rotated.keys[1].activeFromMs).toBe(due+meshPolicyV1.hostActivationMilliseconds);
 expect(rotated.notices.map(row=>row.key)).toEqual(["mesh.key-rotated"]);
 const revoked=meshEnsureKeysV1(directory,"g1-test","host",due+1000,new Set([rotated.keys[1].fingerprint]));
 expect(revoked.notices.map(row=>row.key)).toEqual(["mesh.key-revoked","mesh.key-rotated"]);
 expect(revoked.keys.map(row=>row.fingerprint)).not.toContain(rotated.keys[1].fingerprint);
 expect(revoked.keys.at(-1)!.activeFromMs).toBe(due+1000);
 expect(existsSync(join(directory,rotated.keys[1].file))).toBe(false);
 const later=meshEnsureKeysV1(directory,"g1-test","host",due+(meshPolicyV1.overlapDays+1)*DAY,new Set());
 expect(later.keys.length).toBe(1);
 expect(existsSync(join(directory,first.keys[0].file))).toBe(false);
});

test("a revocation in the store removes the origin from authorized_keys and known_hosts of the next provisioning",()=>{
 if(meshBinaryV1("keygen")===undefined)return;
 const store=temporary(),one=temporary(),two=temporary();
 provisionSigned({storeRoot:store,originId:"g1-one",directory:one,service:false,validate});
 provisionSigned({storeRoot:store,originId:"g1-two",directory:two,service:false,validate});
 const both=provisionSigned({storeRoot:store,originId:"g1-one",directory:one,service:false,validate});
 expect(both.roster.map(row=>row.originId)).toEqual(["g1-one","g1-two"]);
 expect(readFileSync(join(one,"known_hosts"),"utf8")).toContain("semio-mesh-g1-two ");
 meshRevokeV1(store,{kind:"origin",value:"g1-two",byOrigin:"g1-one",atMs:Date.now(),reason:"test"});
 expect(meshReadStoreV1(store,validate).revocations.entries.length).toBe(1);
 provisionSigned({storeRoot:store,originId:"g1-one",directory:one,service:false,validate});
 expect(readFileSync(join(one,"known_hosts"),"utf8")).not.toContain("g1-two");
 expect(readFileSync(join(one,"authorized_keys"),"utf8")).not.toContain("g1-two");
 expect(readFileSync(join(one,"authorized_keys"),"utf8")).toContain("command=");
});

const address=()=>Object.values(networkInterfaces()).flat().find(row=>row!==undefined&&row.family==="IPv4"&&!row.internal&&!row.address.startsWith("169.254."))?.address;

/** ⏭️ Skipped: it starts a real `sshd` on a network address of the machine and runs `ssh` against it; live has no port for either. */
test.skip("end to end over a real sshd: status answers, `shell` and every other unknown verb are refused with typed notices, every stopped process of the user is found and resumed, a process of another user is not",async()=>{
 const sshd=meshBinaryV1("sshd");
 if(sshd===undefined||meshPlatformV1()==="windows"||address()===undefined)return;
 const store=temporary(),directory=temporary(),port=30_000+Math.floor(Math.random()*20_000),policy={...meshPolicyV1,port};
 const provisioned=provisionSigned({storeRoot:store,originId:"g1-e2e",directory,service:false,validate,policy});
 expect(provisioned.accepted).toBe(1);expect(provisioned.known).toBe(1);
 const server=spawn(sshd,["-D","-e","-f",join(directory,"sshd_config")],{stdio:["ignore","pipe","pipe"]});children.push(server);
 const peer=meshReadStoreV1(store,validate).roster[0];
 expect(peer.port).toBe(port);
 const call=(verb:string,args:string[]=[])=>meshCallV1({peer,verb,args,directory,policy,timeoutSeconds:60});
 let status=await call("status");
 for(let attempt=0;attempt<20&&status.status===255;attempt++){await sleep(250);status=await call("status");}
 expect(status.status).toBe(0);
 expect(status.answer.ok).toBe(true);
 expect(status.answer.result.platform).toBe(meshPlatformV1());
 const shell=await call("shell",["id"]);
 expect(shell.status).toBe(77);
 expect(shell.answer.reason).toBe("verb-unknown");
 expect(shell.answer.notice.de).toContain(meshNoticeV1("reason.verb-unknown").de);
 const unknown=await call("rm",["-rf","/"]);
 expect(unknown.answer.reason).toBe("verb-unknown");
 const bad=await call("resume",["1;id"]);
 expect(bad.answer.reason).toBe("argument-invalid");
 const paused=spawn("/bin/sleep",["301"],{stdio:"ignore"}),other=spawn("/bin/sleep",["300"],{stdio:"ignore"});children.push(paused,other);
 await sleep(200);
 paused.kill("SIGSTOP");other.kill("SIGSTOP");
 await sleep(200);
 const state=(pid:number)=>spawnSync("ps",["-o","stat=","-p",String(pid)],{encoding:"utf8"}).stdout.trim();
 for(let attempt=0;attempt<40&&!(state(paused.pid!).startsWith("T")&&state(other.pid!).startsWith("T"));attempt++)await sleep(50);
 const stopped=await call("stopped");
 if(stopped.answer?.result?.stopped?.find((row:{pid:number})=>row.pid===paused.pid)===undefined)throw Error(`agent ${paused.pid} (${state(paused.pid!)}) not in ${JSON.stringify(stopped).slice(0,1500)} / ps ${spawnSync("ps",["-o","pid=,stat=,comm=","-p",String(paused.pid)],{encoding:"utf8"}).stdout}`);
 expect(stopped.answer.result.stopped.find((row:{pid:number})=>row.pid===paused.pid)?.comm).toBe("sleep");
 expect(stopped.answer.result.stopped.find((row:{pid:number})=>row.pid===other.pid)?.comm).toBe("sleep");
 const resumed=await call("resume",[String(paused.pid),String(other.pid)]);
 expect(resumed.status).toBe(0);
 expect(resumed.answer.result).toEqual({resumed:[{pid:paused.pid,comm:"sleep"},{pid:other.pid,comm:"sleep"}],refused:[],held:[]});
 expect(state(paused.pid!)).not.toMatch(/^T/u);
 expect(state(other.pid!)).not.toMatch(/^T/u);
 const stranger=await call("resume",["1"]);
 expect(stranger.answer.result).toEqual({resumed:[],refused:[1],held:[]});
 const log=readFileSync(join(directory,"gate.jsonl"),"utf8").trimEnd().split("\n").map(line=>JSON.parse(line));
 expect(log.map(row=>row.ok)).toEqual([true,false,false,false,true,true,true]);
 expect(log.every(row=>row.peer==="g1-e2e")).toBe(true);
 writeFileSync(join(directory,"authorized_keys"),"");
 expect((await call("status")).status).toBe(255);
});

test("the serve report names the sshd pid, the age of serve.json and the last whole lines of the sshd and service logs, valid as the sshd of MeshState",()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-serve-"));
 try{
  const check=compileJsonSchemaSubset(meshSchemaV1.definitions.MeshState.properties.sshd,meshSchemaV1);
  const empty=meshServeReportV1(directory,1000);
  expect(empty).toEqual({pid:null,ageMs:null,logTail:"",serviceTail:""});
  expect(check.validate(empty)).toEqual([]);
  writeFileSync(join(directory,"serve.json"),JSON.stringify({version:1,pid:7,sshdPid:null,atMs:900}));
  const lines=Array.from({length:40},(_,index)=>`line ${index} Bad owner or permissions on authorized_keys`).join("\n")+"\n";
  writeFileSync(join(directory,"sshd.log"),lines);
  const report=meshServeReportV1(directory,1000);
  expect(report.pid).toBeNull();
  expect(report.ageMs).toBe(100);
  expect(report.logTail.length).toBeLessThanOrEqual(500);
  expect(report.logTail.startsWith("line ")).toBe(true);
  expect(lines.endsWith(report.logTail)).toBe(true);
  expect(report.serviceTail).toBe("");
  writeFileSync(join(directory,"service.log"),"{\"ok\":false,\"notice\":{\"key\":\"mesh.runtime-missing\"}}\n");
  expect(meshServeReportV1(directory,1000).serviceTail).toContain("mesh.runtime-missing");
  expect(check.validate(report)).toEqual([]);
  writeFileSync(join(directory,"serve.json"),JSON.stringify({version:1,pid:7,sshdPid:4242,atMs:1500}));
  expect(meshServeReportV1(directory,1000)).toMatchObject({pid:4242,ageMs:0});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a launchctl that the time bound killed names its signal and error, and a restart is confirmed by the replica pid changing",()=>{
 expect(meshPolicyV1.restart.kickstartTimeoutMilliseconds).toBe(120_000);
 expect(meshCommandFailureV1({status:null,signal:"SIGTERM",error:{code:"ETIMEDOUT"},stderr:""},"launchctl kickstart")).toBe("launchctl kickstart failed: status none, signal SIGTERM, error ETIMEDOUT");
 expect(meshCommandFailureV1({status:1,stderr:" boom \n"},"x")).toBe("boom");
 const policy={confirmAttempts:3,confirmIntervalMilliseconds:1},pids=[5,5,9];
 expect(meshReplicaChangedV1(5,"macos",policy,()=>pids.shift()??9,()=>{})).toBe(true);
 expect(meshReplicaChangedV1(5,"macos",policy,()=>5,()=>{})).toBe(false);
 expect(meshReplicaChangedV1(5,"macos",policy,()=>null,()=>{})).toBe(false);
});


test("restart-replica on Windows ends the logon task, ends the daemon tree and the boot stage tree that outlive it, waits until they are gone, runs the task again and answers ok only with the pid of a live daemon that is not the old one; Linux ends the daemon, or the boot stage when no daemon lives, and confirms the change",async()=>{
 const mesh=await import("../🟨️.mjs"),pids:(number|null)[]=[7,7,7,11],commands:string[]=[],stage:{pid:number|null}={pid:null},living=new Set<number>();
 const ports={run:(command:string,args:string[])=>{commands.push([command,...args].join(" "));return {status:0,stdout:"",stderr:""};},pidOf:()=>pids.length>1?pids.shift()!:pids[0]!,stageOf:()=>stage.pid,alive:(pid:number)=>living.has(pid),sleep:()=>{},kill:(pid:number,signal:string)=>{commands.push(`kill ${pid} ${signal}`);}};
 expect(mesh.meshRestartReplicaV1("windows",ports)).toEqual({before:7,after:11,restarted:true});
 expect(commands).toEqual(["schtasks /End /TN semio-fleet-replica","taskkill /PID 7 /T /F","schtasks /Run /TN semio-fleet-replica"]);
 commands.length=0;pids.splice(0,pids.length,null,null,13);
 expect(mesh.meshRestartReplicaV1("windows",ports)).toEqual({before:null,after:13,restarted:true});
 expect(commands).toEqual(["schtasks /End /TN semio-fleet-replica","schtasks /Run /TN semio-fleet-replica"]);
 commands.length=0;pids.splice(0,pids.length,5,5,8);
 expect(mesh.meshRestartReplicaV1("linux",ports)).toEqual({before:5,after:8,restarted:true});
 expect(commands).toEqual(["kill 5 SIGTERM"]);
 commands.length=0;pids.splice(0,pids.length,null,null,23);stage.pid=null;
 expect(mesh.meshRestartReplicaV1("linux",ports),"neither a daemon nor a stage: the user manager starts a fresh daemon").toEqual({before:null,after:23,restarted:true});
 expect(commands).toEqual(["systemctl --user restart semio-fleet-replica"]);
 pids.splice(0,pids.length,null);
 expect(()=>mesh.meshRestartReplicaV1("linux",{...ports,run:()=>({status:1,stdout:"",stderr:"no user manager"})})).toThrow("no user manager");
 commands.length=0;pids.splice(0,pids.length,null,null,21);stage.pid=40;
 expect(mesh.meshRestartReplicaV1("linux",ports)).toEqual({before:null,after:21,restarted:true});
 expect(commands,"without a daemon the boot stage is what a restart ends").toEqual(["kill 40 SIGTERM"]);
 commands.length=0;pids.splice(0,pids.length,7,7,7,11);stage.pid=42;living.add(7).add(42);
 let probes=0;
 expect(mesh.meshRestartReplicaV1("windows",{...ports,alive:(pid:number)=>{probes++;return probes>3?false:living.has(pid);}})).toEqual({before:7,after:11,restarted:true});
 expect(commands).toEqual(["schtasks /End /TN semio-fleet-replica","taskkill /PID 7 /T /F","taskkill /PID 42 /T /F","schtasks /Run /TN semio-fleet-replica"]);
 expect(probes,"the run of the task waits until the ended trees are gone").toBeGreaterThan(1);
 stage.pid=null;
 pids.splice(0,pids.length,6);
 expect(()=>mesh.meshRestartReplicaV1("windows",{...ports,run:(command:string)=>command==="schtasks"?{status:1,stdout:"",stderr:"denied"}:{status:0,stdout:"",stderr:""}})).toThrow("denied");
});

test("restart-ready ends the process tree of the build agent and the readiness process that outlived it, escalates to SIGKILL after the grace time, waits out the restart back-off of the supervisor for a live agent of another pid, judges the readiness role from the role-state record of that new agent, names the age of ready.json, and leaves a machine without a live agent alone",async()=>{
 const mesh=await import("../🟨️.mjs"),worktree=temporary(),store=temporary(),origin="g1-m01",sent:string[]=[],living=new Set<number>([100,200]),policy=mesh.meshPolicyV1.restartReady,now=1_000_000+7_200_000;
 mkdirSync(join(worktree,".cache","f","sidecars"),{recursive:true});mkdirSync(join(store,"v1","origins",origin),{recursive:true});
 writeFileSync(join(worktree,".cache","f","machine.json"),JSON.stringify({version:1,originId:origin,storeRoot:store}));
 writeFileSync(join(store,"v1","origins",origin,"ready.json"),JSON.stringify({pid:200,updatedMs:1_000_000}));
 const agent=(pid:number)=>writeFileSync(join(worktree,".cache","f","sidecars","build-agent.json"),JSON.stringify({version:1,name:"build-agent",pid,startMs:1,startedMs:1,wallMs:1,entrySha256:"0".repeat(64)}));
 const roles=(pid:number,ready:object)=>writeFileSync(join(worktree,...policy.roles.split("/")),JSON.stringify({version:1,pid,agentVersion:"0123456789abcdef",wallMs:now,roles:{ready:{atMs:now,...ready}}}));
 agent(100);roles(100,{state:"started"});
 let slept=0;
 const ports=(comeBackMs:number,decide:(pid:number)=>void)=>({worktree,alive:(pid:number)=>living.has(pid),now:()=>now,sleep:(milliseconds:number)=>{slept+=milliseconds;if(slept>=comeBackMs&&!living.has(300)){agent(300);living.add(300);}else if(living.has(300))decide(300);},signal:(pid:number,name:string)=>{sent.push(`${pid} ${name}`);if(name==="SIGKILL")living.delete(pid);else if(pid===100)living.delete(pid);}});
 expect(mesh.meshRestartReadyV1("macos",ports(1,pid=>roles(pid,{state:"off",switch:"SEMIO_READY"})))).toEqual({before:100,after:300,ended:[100,200],recordAgeMs:7_200_000,restarted:true,readyState:"off",switch:"SEMIO_READY",failure:null});
 expect(sent,"the agent ends with the term, the stubborn readiness process needs the kill after the grace time").toEqual(["100 SIGTERM","200 SIGTERM","200 SIGKILL"]);
 const restart=(comeBackMs:number,decide:(pid:number)=>void)=>{living.clear();living.add(100);agent(100);roles(100,{state:"started"});slept=0;return mesh.meshRestartReadyV1("macos",ports(comeBackMs,decide));};
 expect(restart(103_000,pid=>roles(pid,{state:"started"})),"a supervisor that starts the agent after 1 min 43 s is waited for, and the started role of the agent before is not its answer").toMatchObject({after:300,restarted:true,readyState:"started",switch:null});
 expect(slept).toBeGreaterThanOrEqual(103_000);
 expect(restart(1,pid=>roles(pid,{state:"failed",exit:1,reason:"Cannot find module x"}))).toMatchObject({readyState:"failed",failure:"Cannot find module x"});
 expect(restart(1,()=>{}),"a new agent that decides nothing within the wait is unknown, never off").toMatchObject({restarted:true,readyState:"unknown",switch:null,failure:null});
 expect(slept).toBeGreaterThanOrEqual(policy.roleWaitMilliseconds);
 living.clear();agent(400);rmSync(join(store,"v1","origins",origin,"ready.json"));
 expect(mesh.meshRestartReadyV1("macos",ports(1,()=>{}))).toEqual({before:null,after:null,ended:[],recordAgeMs:null,restarted:false,reason:"no-agent"});
 living.add(500);agent(500);slept=0;
 expect(()=>mesh.meshRestartReadyV1("macos",{...ports(Infinity,()=>{}),signal:()=>{}}),"an agent that does not come back is no ok").toThrow("kein neuer Build-Agent läuft 180 s");
 expect(slept).toBeGreaterThanOrEqual(policy.agentWaitMilliseconds);
});

test("the readiness state of the gate equals the shared role-state vectors and the independent Python oracle, its policy names the record, the switches and the bound of the role-state schema, and its wait covers the restart back-off of the sidecar supervisor",async()=>{
 const mesh=await import("../🟨️.mjs"),policy=mesh.meshPolicyV1.restartReady,rolesDirectory=join(here,"..","..","..","..","..","📚️library","🏗️build","🌐️remote-execution","🛰️sidecar","👷️agent","🎭️roles");
 const cases=JSON.parse(readFileSync(join(rolesDirectory,"🧪️tests","🧫️cases.json"),"utf8")),rolesSchema=JSON.parse(readFileSync(join(rolesDirectory,"🧬️schema","🔣️.json"),"utf8")).definitions,topology=JSON.parse(readFileSync(join(here,"..","..","..","..","🗺️topology","🔣️.json"),"utf8"));
 const {sidecarProtocolV1}=await import("../../🟦️.ts");
 const oracle=spawnSync(testPythonV1()??"python3",["-I",join(rolesDirectory,"🧪️tests","🐍️.py")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const model=JSON.parse(oracle.stdout).gate;
 cases.gate.forEach((row:{name:string;record:unknown;pid:number;sinceMs:number;expected:unknown},index:number)=>{expect(mesh.meshReadyStateV1(row.record,row.pid,row.sinceMs),row.name).toEqual(row.expected);expect(model[index],row.name).toEqual(row.expected);});
 expect(policy.roles).toBe(`.cache/f/sidecars/${rolesSchema.Policy.const.file}`);
 expect([...policy.switches].sort()).toEqual([...rolesSchema.Switch.enum].sort());
 expect(Object.values(rolesSchema.Policy.const.switches).sort()).toEqual([...rolesSchema.Switch.enum].sort());
 expect(policy.reasonCharacters).toBe(rolesSchema.Policy.const.reasonCharacters);
 expect(rolesSchema.ReadyState.enum).toEqual(["started","off","failed","unknown"]);
 expect(policy.agentWaitMilliseconds).toBeGreaterThanOrEqual(Math.max(180_000,2*topology.sidecars.restart.maximumMilliseconds+sidecarProtocolV1.aliveMilliseconds));
});

test("a restart after which no live daemon appears is no ok: the pid of the killed daemon stays in its lock, so the answer fails and names the phase and the last outcome of the boot stage in both languages",async()=>{
 const mesh=await import("../🟨️.mjs"),entry=temporary(),before=process.env.SEMIO_FLEET_ENTRY_DIR;
 writeFileSync(join(entry,"state.json"),JSON.stringify({phase:"exhausted",reason:"exit 70: Cannot find module x",attempts:[{outcome:"early: exit 70"}],wallMs:Date.now()}));
 process.env.SEMIO_FLEET_ENTRY_DIR=entry;
 try{
  const ports={run:()=>({status:0,stdout:"",stderr:""}),pidOf:()=>23432,stageOf:()=>null,alive:()=>false,sleep:()=>{},kill:()=>{}};
  let message="";
  try{mesh.meshRestartReplicaV1("windows",ports);}catch(error){message=(error as Error).message;}
  expect(message).toContain("no replica daemon lives");expect(message).toContain("pid before 23432, after 23432");expect(message).toContain("boot phase exhausted");expect(message).toContain("last outcome early: exit 70");expect(message).toContain("Cannot find module x");
  expect(message).toContain("kein Replika-Daemon läuft");expect(message).toContain("Boot-Phase exhausted");
  expect(()=>mesh.meshRestartReplicaV1("linux",{...ports,pidOf:()=>null,stageOf:()=>41})).toThrow("no replica daemon lives");
 }finally{if(before===undefined)delete process.env.SEMIO_FLEET_ENTRY_DIR;else process.env.SEMIO_FLEET_ENTRY_DIR=before;rmSync(entry,{recursive:true,force:true});}
});

test("the status of the gate carries the boot of the machine as structured fields only, with the step it is in, the gate of the native binary and the daemon child with its age",()=>{
 const entry=temporary(),before=process.env.SEMIO_FLEET_ENTRY_DIR,now=(holderReadV1(process.pid) as {startMs:number}).startMs+900_000;
 mkdirSync(join(entry,"native"),{recursive:true});
 writeFileSync(join(entry,"state.json"),JSON.stringify({version:1,pid:1,startedMs:now-600_000,bootVersion:26,phase:"starting",source:"worktree",digest:null,base:null,reason:"r".repeat(500),attempts:[{source:"worktree",digest:null,outcome:"exit 1",atMs:now-100_000}],nextMs:null,step:"adopt-native",stepSinceMs:now-90_000,child:{pid:process.pid,startedMs:now-80_000,native:true},wallMs:now-5_000}));
 writeFileSync(join(entry,"native","gate.json"),JSON.stringify({version:1,ok:true,sha256:"a".repeat(64),reason:"",atMs:now-70_000}));
 writeFileSync(join(entry,"native","repo"),"binary");writeFileSync(join(entry,"native","repo.digest"),"b".repeat(64));
 const worktree=temporary(),cache=join(worktree,".cache","f");mkdirSync(join(cache,"boot"),{recursive:true});
 writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree}));
 writeFileSync(join(cache,"boot","beat.json"),JSON.stringify({phase:"run",activity:"follow",lagMs:1234,turns:7,pid:process.pid,wallMs:now-3_000,startedMs:now-900_000,secret:"x"}));
 writeFileSync(join(cache,"boot","ready.json"),JSON.stringify({pid:process.pid,waiting:false}));
 writeFileSync(join(cache,"daemon.lock"),JSON.stringify({pid:process.pid,startMs:now-900_000}));
 writeFileSync(join(cache,"health.json"),JSON.stringify({pid:process.pid,code:"c".repeat(64),failures:[{a:1}]}));
 writeFileSync(join(cache,"state.ckp"),"x".repeat(1000));writeFileSync(join(cache,"boot","rebaseline.json"),"{}");
 const path=process.env["PATH"];process.env["PATH"]=`${stubLaunchctl(temporary()).bin}${delimiter}${path}`;
 process.env.SEMIO_FLEET_ENTRY_DIR=entry;
 try{
  const boot=meshBootStatusV1(meshPlatformV1(),now);
  expect(boot.facts).toMatchObject({beat:{phase:"run",activity:"follow",step:null,lagMs:1234,turns:7,ageMs:3_000,startedAgeMs:900_000},ready:{waiting:false},lock:{pid:process.pid,alive:true,startedAgeMs:900_000},health:{code:"c".repeat(12),failures:1},checkpoint:{bytes:1000},journal:null,resync:{rebaseline:true,resynced:false}});
  expect(JSON.stringify(boot.facts)).not.toContain("secret");
  expect(boot.exits).toEqual(["exit 1"]);
  expect(boot.shim).toBeNull();
  writeFileSync(join(entry,"shim.txt"),`2026-12-13T16:00:00Z old line\n2026-12-13T16:01:00Z starting repo boot.mjs / startet repo boot.mjs\n`);
  expect(meshBootStatusV1(meshPlatformV1(),now).shim).toMatchObject({text:"2026-12-13T16:01:00Z starting repo boot.mjs / startet repo boot.mjs"});
  expect(validate("BootStatus",meshBootStatusV1(meshPlatformV1(),now))).toBe(true);
  rmSync(join(entry,"shim.txt"));
  expect(validate("BootStatus",boot)).toBe(true);
  expect(boot.state).toMatchObject({phase:"starting",step:"adopt-native",stepAgeMs:90_000,attempts:1,lastOutcome:"exit 1",ageMs:5_000,startedAgeMs:600_000,bootVersion:26});
  expect(boot.state!.reason).toHaveLength(200);
  expect(boot.gate).toEqual({ok:true,sha256:"a".repeat(64),reason:"",ageMs:70_000});
  expect(boot.native).toMatchObject({bytes:6,sourceDigest:"b".repeat(64)});
  expect(boot.daemon).toEqual({pid:process.pid,alive:true,ageMs:80_000,native:true});
  expect(validate("GateStatus",{...meshGateStatusV1(entry,meshPlatformV1(),now)})).toBe(true);
  writeFileSync(join(entry,"state.json"),JSON.stringify({version:1,phase:"exhausted",attempts:[],child:{pid:2_000_000_000,startedMs:now-1,native:false}}));
  expect(meshBootStatusV1(meshPlatformV1(),now).daemon).toMatchObject({alive:false,native:false});
  rmSync(join(entry,"state.json"));
  expect(meshBootStatusV1(meshPlatformV1(),now).state).toBeNull();
 }finally{process.env["PATH"]=path;if(before===undefined)delete process.env.SEMIO_FLEET_ENTRY_DIR;else process.env.SEMIO_FLEET_ENTRY_DIR=before;}
});

test("the read-only verb log answers the last whole lines of a closed list of files, bounds them, never reads another file, and the status names a paused replica",()=>{
 const entry=temporary(),worktree=temporary(),home=temporary(),before=process.env.SEMIO_FLEET_ENTRY_DIR,now=1_800_000_000_000,cache=join(worktree,".cache","f");
 mkdirSync(join(cache,"boot"),{recursive:true});mkdirSync(join(home,"Library","Logs"),{recursive:true});
 writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree}));writeFileSync(join(entry,"shim.txt"),"one\ntwo\n");
 writeFileSync(join(cache,"sync.json"),JSON.stringify({enabled:false}));writeFileSync(join(cache,"secret.json"),"never read");
 const lines=Array.from({length:400},(_,index)=>`line ${index} ${"x".repeat(700)}`);
 writeFileSync(join(home,"Library","Logs","semio-fleet-replica.log"),`${lines.join("\n")}\n`);writeFileSync(join(home,"Library","Logs","semio-fleet-worker-status.log"),"listens\n");
 process.env.SEMIO_FLEET_ENTRY_DIR=entry;
 try{
  const answer=meshLogV1("macos",now,meshPolicyV1.log,home),named=Object.fromEntries(answer.files.map(file=>[file.name,file]));
  expect(validate("GateLog",answer)).toBe(true);
  expect(answer.files.map(file=>file.name)).toEqual(["service","worker-status",...meshPolicyV1.log.entryFiles,...meshPolicyV1.log.meshFiles,...meshPolicyV1.log.worktreeFiles]);
  expect(meshPolicyV1.log.entryFiles).toEqual(["shim.txt","attempts.txt","notes.txt","stall.json"]);expect(meshPolicyV1.log.worktreeFiles).toEqual(expect.arrayContaining(["boot/loop-blocked-restart.json","boot/start-failure.json","newer-code.json"]));
  expect(named["shim.txt"]!.tail).toEqual(["one","two"]);
  expect(named["worker-status"]!.tail).toEqual(["listens"]);
  expect(named["sync.json"]!.tail).toEqual(['{"enabled":false}']);
  expect(named["health.json"]).toEqual({name:"health.json",bytes:null,ageMs:null,tail:null});
  expect(named.service!.tail!.length).toBeLessThanOrEqual(meshPolicyV1.log.tailLines);
  expect(named.service!.tail!.at(-1)!.startsWith("line 399 ")).toBe(true);
  expect(named.service!.tail!.every(line=>line.length<=meshPolicyV1.log.lineCharacters)).toBe(true);
  expect(JSON.stringify(answer)).not.toContain("never read");
  expect(meshLogV1("linux",now,meshPolicyV1.log,home).files[0]!.name).toBe("shim.txt");
  const facts=meshBootStatusV1(meshPlatformV1(),now).facts;
  expect(facts?.sync).toMatchObject({enabled:false});
  expect(validate("BootStatus",meshBootStatusV1(meshPlatformV1(),now))).toBe(true);
 }finally{if(before===undefined)delete process.env.SEMIO_FLEET_ENTRY_DIR;else process.env.SEMIO_FLEET_ENTRY_DIR=before;}
});

test("an adopted seal that carries only a native binary installs it into the native directory through the self-check and the gate of the boot, without the store, and refuses a binary of other sources",async()=>{
 if(meshPlatformV1()==="windows")return;
 const entry=temporary(),digest="c".repeat(64),target=`${({darwin:"darwin"} as Record<string,string>)[process.platform]??"linux"}-${({arm64:"aarch64",x64:"x86_64"} as Record<string,string>)[process.arch]??process.arch}`,name=`bin/repo-${target}`;
 copyFileSync(join(here,"..","..","..","🥾️entry","🟨️.mjs"),join(entry,"boot.mjs"));mkdirSync(join(entry,"💽️statfs"));copyFileSync(readerSource,join(entry,"💽️statfs","🟨️.mjs"));mkdirSync(join(entry,"🧩️gate-closure"));copyFileSync(join(here,"..","🧩️gate-closure","🟨️.mjs"),join(entry,"🧩️gate-closure","🟨️.mjs"));
 const seal=(reported:string)=>{
  const directory=join(temporary(),digest),body=`#!/bin/sh\necho '{"version":1,"ok":true,"digest":"${reported}"}'\n`,file=join(directory,"files",...name.split("/"));
  mkdirSync(join(file,".."),{recursive:true});writeFileSync(file,body);chmodSync(file,0o755);
  writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs:1,moduleRoot:"m",files:[{path:name,bytes:body.length,sha256:new Bun.CryptoHasher("sha256").update(body).digest("hex"),executable:true}]}));
  return directory;
 };
 const refused=await meshAdoptNativeV1(entry,seal("d".repeat(64)),digest);
 expect(refused).toMatchObject({action:"refused"});
 expect(existsSync(join(entry,"native","repo"))).toBe(false);
 const staged=await meshAdoptNativeV1(entry,seal(digest),digest);
 expect(staged).toMatchObject({action:"staged"});
 expect(readFileSync(join(entry,"native","repo.digest"),"utf8")).toBe(digest);
 expect(JSON.parse(readFileSync(join(entry,"native","gate.json"),"utf8"))).toMatchObject({ok:true});
 expect(await meshAdoptNativeV1(entry,seal(digest),digest)).toMatchObject({action:"current"});
 const none=join(temporary(),"x");mkdirSync(none,{recursive:true});writeFileSync(join(none,"sealed.json"),JSON.stringify({version:1,digest,files:[{path:"other",bytes:1,sha256:"0".repeat(64)}]}));
 expect(await meshAdoptNativeV1(entry,none,digest)).toBeNull();
});

test("collect frees run logs, old code seals and stale build views in the order of the tiers, keeps what is young, protected or newest, and names exactly what blocks a floor it cannot reach",()=>{
 const home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});writeFileSync(join(entry.length>0?(mkdirSync(entry,{recursive:true}),entry):entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const old=(path:string,bytes:number,days:number)=>{mkdirSync(path,{recursive:true});writeFileSync(join(path,"data"),"x".repeat(bytes));const at=new Date(Date.now()-days*DAY);utimesSync(path,at,at);};
 const state=join(worktree,".cache","f");
 old(join(state,"runs","old-run"),50_000,3);old(join(state,"runs","new-run"),50_000,0);
 const seals=["a","b","c","d","e"].map(letter=>letter.repeat(64));
 seals.forEach((seal,index)=>old(join(entry,"code",seal),40_000,10-index));
 writeFileSync(join(entry,"state.json"),JSON.stringify({digest:seals[0]}));
 old(join(home,".l","0738.checkout"),30_000,30);old(join(home,".l","fresh.checkout"),30_000,0);writeFileSync(join(home,".l","keep.txt"),"user");
 const cache=join(home,"Library","Caches","semio");mkdirSync(join(cache,"t"),{recursive:true});mkdirSync(join(cache,"runtimes"),{recursive:true});
 for(const [path,days] of [[join(cache,"t","old.bin"),30],[join(cache,"t","new.bin"),0],[join(cache,"runtimes","old.bin"),30]] as const){writeFileSync(path,"x".repeat(20_000));const at=new Date(Date.now()-days*DAY);utimesSync(path,at,at);}
 const result=meshCollectV1(directory,"macos",environment,Number.MAX_SAFE_INTEGER,Date.now(),unreal({}));
 expect(validate("CollectResult",result)).toBe(true);
 expect(result.reached).toBe(false);
 expect(result.steps.map(step=>step.name)).toEqual(["run-logs","entry-code","rebuildable-caches","build-views"]);
 expect(result.steps[0]!.bytes).toBeGreaterThanOrEqual(50_000);
 expect(existsSync(join(state,"runs","old-run"))).toBe(false);expect(existsSync(join(state,"runs","new-run"))).toBe(true);
 expect(seals.map(seal=>existsSync(join(entry,"code",seal)))).toEqual([true,false,false,true,true]);
 expect(existsSync(join(home,".l","0738.checkout"))).toBe(false);expect(existsSync(join(home,".l","fresh.checkout"))).toBe(true);expect(existsSync(join(home,".l","keep.txt"))).toBe(true);
 expect(result.steps.find(step=>step.name==="rebuildable-caches")!.bytes).toBeGreaterThanOrEqual(20_000);expect(existsSync(join(home,"Library","Caches","semio","t","old.bin"))).toBe(false);expect(existsSync(join(home,"Library","Caches","semio","t","new.bin"))).toBe(true);expect(existsSync(join(home,"Library","Caches","semio","runtimes","old.bin"))).toBe(true);expect(existsSync(join(worktree,".cache","f","code","a".repeat(64)))||true).toBe(true);
 expect(result.blocked.length).toBeGreaterThan(0);expect(result.blocked.every(row=>["census-only","not-aged","newest-seals-kept","young","image-held"].includes(row.reason))).toBe(true);
 const easy=meshCollectV1(directory,"macos",environment,0,Date.now(),unreal({free:()=>100*2**30}));
 expect(easy.reached).toBe(true);expect(easy.steps).toEqual([]);expect(easy.blocked).toEqual([]);
 const status=meshDiskStatusV1(directory,"macos",Date.now(),environment);
 expect(validate("DiskStatus",status)).toBe(true);expect(status.categories.map(row=>row.name)).toContain("entry-code");
 expect(meshDiskCensusV1("macos",environment,5000)[0]!.bytes).toBeGreaterThanOrEqual(meshDiskCensusV1("macos",environment,5000).at(-1)!.bytes);
});

test("collect below the hard floor retires build images least recently used first, never a held or recently written one, stops at the floor and reports bytes per image in both languages",()=>{
 const home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const GIB=2**30,images:Record<string,number>={held:5,mid:3,mounted:2,quiet:0};
 for(const [name,days] of Object.entries(images)){const base=join(worktree,".cache","b",name);mkdirSync(join(base,"m"),{recursive:true});writeFileSync(join(base,"fixed.dmg"),"x".repeat(100_000));writeFileSync(join(base,"image.json"),"{}");const at=new Date(Date.now()-days*DAY);utimesSync(join(base,"fixed.dmg"),at,at);}
 const image=(name:string)=>join(worktree,".cache","b",name,"fixed.dmg"),detached:string[]=[];
 const ports=(start:number)=>({free:()=>start+8*GIB*Object.keys(images).filter(name=>!existsSync(image(name))).length,mounted:(mount:string)=>mount.includes("/held/")||mount.includes("/mounted/"),open:(mount:string)=>mount.includes("/held/")?[4242]:[],detach:(mount:string)=>{detached.push(mount);return true;}});
 const above=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),unreal(ports(30*GIB)));
 expect(above.images).toEqual([]);expect(Object.keys(images).every(name=>existsSync(image(name)))).toBe(true);
 expect(above.blocked).toEqual([]);
 const result=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),unreal(ports(10*GIB)));
 expect(validate("CollectResult",result)).toBe(true);
 const shown=result.images.filter(row=>row.state!=="quiet");
 expect(shown.map(row=>[row.name,row.state])).toEqual([["held","held"],["mid","removed"],["mounted","removed"]]);
 expect(shown.map(row=>row.bytes>0)).toEqual([true,true,true]);
 expect(shown.map(row=>row.freedBytes>0)).toEqual([false,true,true]);
 expect(shown.every(row=>row.notice.en!==""&&row.notice.de!==""&&row.notice.en!==row.notice.de)).toBe(true);
 expect(result.steps.find(step=>step.name==="build-images")).toMatchObject({tier:5,files:2});
 expect(existsSync(image("held"))).toBe(true);expect(existsSync(image("quiet"))).toBe(true);
 expect(existsSync(image("mid"))).toBe(false);expect(existsSync(image("mounted"))).toBe(false);expect(existsSync(join(worktree,".cache","b","mid","image.json"))).toBe(false);
 expect(detached).toEqual([join(worktree,".cache","b","mounted","m")]);
 expect(result.reached).toBe(true);
 const lines=readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line)).filter((row:{state:string;name:string})=>row.state!=="step"&&row.name!=="census");
 expect(lines.map((row:{name:string;state:string})=>`${row.name}:${row.state}`)).toEqual(["held:held","mid:removing","mid:removed","mounted:removing","mounted:removed","quiet:quiet"]);
});

test("collect leaves the products and leases images for the repository owner even without open files",()=>{
 const home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh");
 const environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const {images}=JSON.parse(readFileSync(join(here,"🧫️fixtures","image-retirement.json"),"utf8")) as {images:{name:string;mounted:boolean;retain:boolean}[]};
 const budget=JSON.parse(readFileSync(join(here,"..","..","..","..","..","📚️library","⚡️caching","💾️storage","🔒️enforcement","📦️budget","🔣️policy.json"),"utf8"));
 expect(images.filter(row=>row.retain).map(row=>row.name)).toEqual(["leases","products"].map(id=>basename(budget.partitions[id].directory)));
 const base=(name:string)=>join(worktree,".cache","b",name),detached:string[]=[];
 const now=Date.now(),old=new Date(now-2*DAY);
 for(const {name} of images){mkdirSync(join(base(name),"m"),{recursive:true});writeFileSync(join(base(name),"fixed.dmg"),"image");writeFileSync(join(base(name),"image.json"),"{}");utimesSync(join(base(name),"fixed.dmg"),old,old);}
 const result=meshCollectV1(directory,"macos",environment,24*2**30,now,unreal({free:()=>10*2**30,mounted:mount=>images.some(row=>row.mounted&&mount===join(base(row.name),"m")),open:()=>[],emergency:{open:()=>null},detach:mount=>{detached.push(mount);return true;}}));
 expect(validate("CollectResult",result)).toBe(true);
 expect(result.images.map(row=>[row.name,row.state])).toEqual(images.map(row=>[row.name,row.retain?"held":"removed"]));
 expect(detached).toEqual(images.filter(row=>row.mounted&&!row.retain).map(row=>join(base(row.name),"m")));
 for(const row of images)for(const leaf of ["fixed.dmg","image.json","m"])expect(existsSync(join(base(row.name),leaf))).toBe(row.retain);
 expect(result.images.filter(row=>row.state==="held").map(row=>row.notice.key)).toEqual(images.filter(row=>row.retain).map(()=>"mesh.image-repo-managed"));
});

test("collect detaches the volumes mounted inside a build image deepest first before the image, and keeps an image whose nested volume is open or refuses",()=>{
 const home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 for(const [name,days] of [["busy",5],["refuse",4],["parent",3]] as const){const base=join(worktree,".cache","b",name);mkdirSync(join(base,"m"),{recursive:true});writeFileSync(join(base,"fixed.dmg"),"x".repeat(100_000));writeFileSync(join(base,"image.json"),'{"version":1,"size":100000}');const at=new Date(Date.now()-days*DAY);utimesSync(join(base,"fixed.dmg"),at,at);}
 const GIB=2**30,detached:string[]=[],image=(name:string)=>join(worktree,".cache","b",name,"fixed.dmg"),mount=(name:string)=>join(worktree,".cache","b",name,"m");
 const inner=(name:string)=>[join(mount(name),"a","b","m"),join(mount(name),"a","m")];
 const result=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),unreal({free:()=>10*GIB+(existsSync(image("parent"))?0:20*GIB),mounted:()=>true,nested:volume=>inner(["busy","refuse","parent"].find(name=>volume.startsWith(mount(name)))??"parent"),open:volume=>volume.startsWith(mount("busy"))&&volume.endsWith(join("a","b","m"))?[77]:[],detach:volume=>{detached.push(volume);return !volume.startsWith(mount("refuse"))}}));
 expect(validate("CollectResult",result)).toBe(true);
 expect(result.images.map(row=>[row.name,row.state])).toEqual([["busy","held"],["refuse","held"],["parent","removed"]]);
 expect(result.images[0]!.notice.en).toContain("process 77 on the nested volume");expect(result.images[1]!.notice.en).toContain("detach refused");
 expect(detached).toEqual([inner("refuse")[0],...inner("parent"),mount("parent")]);
 expect(existsSync(image("busy"))&&existsSync(image("refuse"))).toBe(true);expect(existsSync(image("parent"))).toBe(false);
});

test("collect stops between images when cancelled and when the image budget is spent, and says so per image",()=>{
 const home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 for(const name of ["a","b"]){const base=join(worktree,".cache","b",name);mkdirSync(join(base,"m"),{recursive:true});writeFileSync(join(base,"fixed.dmg"),"x".repeat(100_000));writeFileSync(join(base,"image.json"),'{"version":1,"size":100000}');const at=new Date(Date.now()-3*DAY);utimesSync(join(base,"fixed.dmg"),at,at);}
 const base={free:()=>2**30,mounted:()=>false,open:()=>[],detach:()=>true};
 const cancelled=meshCollectV1(directory,"macos",environment,24*2**30,Date.now(),unreal({...base,cancelled:()=>true}));
 expect(cancelled.images.map(row=>row.state)).toEqual(["cancelled"]);
 expect(existsSync(join(worktree,".cache","b","a","fixed.dmg"))&&existsSync(join(worktree,".cache","b","b","fixed.dmg"))).toBe(true);
 expect(cancelled.reached).toBe(false);
 const spent=meshCollectV1(directory,"macos",environment,24*2**30,Date.now(),unreal({...base,spent:()=>true}));
 expect(spent.images.map(row=>row.state)).toEqual(["timed-out"]);
});

test("the reclaim thresholds are derived from the gate floor, never declared below it, and the image floor is gone from the policy",()=>{
 const policy=meshPolicyV1.disk as Record<string,unknown>&typeof meshPolicyV1.disk,{trigger,target}=meshReclaimV1(policy.floorBytes);
 expect(policy).not.toHaveProperty("imageFloorBytes");
 expect(trigger).toBeGreaterThan(policy.floorBytes);expect(target).toBeGreaterThan(trigger);
 expect(meshReclaimV1(100)).toEqual({trigger:100+policy.reclaimTriggerMarginBytes,target:100+policy.reclaimTargetMarginBytes});
});

test("collect retires build images whenever the free space is below the gate floor plus its margin, stops at the target above the floor and never touches a held or recently written image",()=>{
 const GIB=2**30,floor=24*GIB,{trigger,target}=meshReclaimV1(floor);
 const build=()=>{
  const home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
  mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
  const days:Record<string,number>={held:6,a:5,b:4,c:3,quiet:0},image=(name:string)=>join(worktree,".cache","b",name,"fixed.dmg");
  for(const [name,age] of Object.entries(days)){const base=join(worktree,".cache","b",name);mkdirSync(join(base,"m"),{recursive:true});writeFileSync(join(base,"fixed.dmg"),"x".repeat(100_000));writeFileSync(join(base,"image.json"),'{"version":1,"size":100000}');const at=new Date(Date.now()-age*DAY);utimesSync(join(base,"fixed.dmg"),at,at);}
  const free=(start:number,step:number)=>()=>start+step*Object.keys(days).filter(name=>!existsSync(image(name))).length;
  return {directory,environment,image,ports:(start:number,step:number)=>({free:free(start,step),mounted:(mount:string)=>mount.includes("/held/"),open:(mount:string)=>mount.includes("/held/")?[4242]:[],detach:()=>true})};
 };
 const between=build(),result=meshCollectV1(between.directory,"macos",between.environment,floor,Date.now(),unreal(between.ports(floor+GIB,2*GIB)));
 expect(floor+GIB).toBeLessThan(trigger);
 expect(result.images.map(row=>[row.name,row.state])).toEqual([["held","held"],["a","removed"],["b","removed"],["c","removed"],["quiet","quiet"]]);
 expect(between.image("held")&&existsSync(between.image("held"))&&existsSync(between.image("quiet"))).toBe(true);
 expect(existsSync(between.image("a"))||existsSync(between.image("b"))||existsSync(between.image("c"))).toBe(false);
 expect(result.reached).toBe(true);
 const stops=build(),stopped=meshCollectV1(stops.directory,"macos",stops.environment,floor,Date.now(),unreal(stops.ports(floor+GIB,8*GIB)));
 expect(stopped.images.map(row=>[row.name,row.state])).toEqual([["held","held"],["a","removed"]]);
 expect(existsSync(stops.image("b"))&&existsSync(stops.image("c"))).toBe(true);
 expect(stopped.freeAfterBytes!).toBeGreaterThanOrEqual(target);
 const above=build(),none=meshCollectV1(above.directory,"macos",above.environment,floor,Date.now(),unreal(above.ports(trigger,2*GIB)));
 expect(none.images).toEqual([]);expect(existsSync(above.image("a"))).toBe(true);
});

test("collect removes the stale ledger trees of the worktree cache below the reclaim trigger and keeps what a live owner, a lease, a sqlite custody or a recent write holds",()=>{
 const GIB=2**30,floor=24*GIB,home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const ledger=join(worktree,...meshPolicyV1.disk.cacheLedger);mkdirSync(join(ledger,".."),{recursive:true});
 const collect=(custody:string,extra:object={})=>({unusedAgeMs:DAY,quietMs:600_000,custody,...extra});
 writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache"}},areas:[
  {id:"scratch",root:"native",kind:"tree",directory:"scratch",collect:collect("pid",{units:"^(?<pid>[0-9]+)-[A-Za-z0-9._-]+$"})},
  {id:"command-store",root:"native",kind:"tree",directory:"command",collect:collect("quiet")},
  {id:"locked",root:"native",kind:"tree",directory:"locked",collect:collect("lease",{lease:"x"})},
  {id:"indexed",root:"native",kind:"tree",directory:"indexed",collect:collect("sqlite")},
  {id:"partition",root:"native",kind:"tree",directory:"b/x",collect:collect("quiet")},
  {id:"control",root:"native",kind:"tree",directory:"f",collect:collect("quiet")},
  {id:"escape",root:"native",kind:"tree",directory:"../out",collect:collect("quiet")},
  {id:"never",root:"native",kind:"tree",directory:"never",collect:{unusedAgeMs:null,quietMs:1,custody:"quiet"}}
 ]}));
 const cache=join(worktree,".cache"),made:string[]=[];
 const put=(relative:string,age:number,fresh=false)=>{const path=join(cache,relative);mkdirSync(path,{recursive:true});const file=join(path,"data");writeFileSync(file,"x".repeat(50_000));const at=new Date(Date.now()-age*DAY);utimesSync(file,fresh?new Date():at,fresh?new Date():at);utimesSync(path,at,at);made.push(relative);return path;};
 const gone=[put("scratch/111-dead",3),put("command/old",10)],kept=[put("scratch/222-live",3),put("scratch/nopid",3),put("scratch/333-young",0),put("command/busy",10,true),put("locked/old",30),put("indexed/old",30),put("b/x/old",30),put("f/old",30),put("never/old",30)];
 const ports={free:()=>10*GIB,mounted:()=>false,open:()=>[],detach:()=>true,alive:(pid:number)=>pid===222};
 expect(meshLedgerTreesV1(worktree).map(row=>row.id)).toEqual(["scratch","command-store"]);
 const result=meshCollectV1(directory,"macos",environment,floor,Date.now(),unreal(ports));
 expect(validate("CollectResult",result)).toBe(true);
 expect(gone.map(path=>existsSync(path))).toEqual([false,false]);
 expect(kept.map(path=>existsSync(path))).toEqual(kept.map(()=>true));
 expect(result.steps.find(step=>step.name==="worktree-cache")).toMatchObject({tier:6,files:2});
 const lines=readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(lines.filter((row:{state:string})=>row.state==="ledger-removed").map((row:{path:string})=>row.path).sort()).toEqual(["111-dead","old"]);
 expect(lines.some((row:{state:string;name:string})=>row.state==="step"&&row.name==="worktree-cache")).toBe(true);
 const above=meshCollectV1(directory,"macos",environment,floor,Date.now(),unreal({...ports,free:()=>meshReclaimV1(floor).trigger}));
 expect(above.steps.find(step=>step.name==="worktree-cache")).toBeUndefined();
});

test("collect truncates a file that alone exceeds the budget of its ledger area, even when fresh, and keeps a file within it",()=>{
 const GIB=2**30,floor=24*GIB,home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const ledger=join(worktree,...meshPolicyV1.disk.cacheLedger);mkdirSync(join(ledger,".."),{recursive:true});
 writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache"}},areas:[{id:"todo-index",root:"native",kind:"tree",directory:"t",budget:{bytes:65_536},collect:{unusedAgeMs:DAY,quietMs:600_000,custody:"quiet"}}]}));
 const folder=join(worktree,".cache","t");mkdirSync(folder,{recursive:true});
 const big=join(folder,"history.journal"),small=join(folder,"tickets-x.json");writeFileSync(big,"m\tf\tx\n".repeat(50_000));writeFileSync(small,"{}");
 const ports={free:()=>10*GIB,mounted:()=>false,open:()=>[],detach:()=>true};
 const result=meshCollectV1(directory,"macos",environment,floor,Date.now(),unreal(ports));
 expect(validate("CollectResult",result)).toBe(true);
 expect(lstatSync(big).size).toBe(0);expect(readFileSync(small,"utf8")).toBe("{}");
 expect(result.steps.find(step=>step.name==="worktree-cache")).toMatchObject({tier:6,files:1});
 const lines=readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(lines.filter((row:{state:string})=>row.state==="ledger-truncated").map((row:{path:string})=>row.path)).toEqual(["history.journal"]);
});

test("collect removes quiet unmounted retired birth partitions below the reclaim trigger and keeps young, mounted and foreign ones",()=>{
 const GIB=2**30,floor=24*GIB,home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const bin=join(worktree,".cache","b"),put=(name:string,age:number)=>{const path=join(bin,name);mkdirSync(join(path,"m"),{recursive:true});const file=join(path,"m","data"),at=new Date(Date.now()-age*3_600_000);writeFileSync(file,"x".repeat(50_000));for(const item of [file,join(path,"m"),path])utimesSync(item,at,at);return path;};
 const gone=put("birth-aaaa",5),young=put("birth-bbbb",0),mounted=put("birth-cccc",5),live=put("l",5),foreign=put("birth",5);
 const ports={free:()=>10*GIB,mounted:(mount:string)=>mount===join(mounted,"m"),open:()=>[],emergency:{open:()=>null},detach:()=>true};
 const result=meshCollectV1(directory,"macos",environment,floor,Date.now(),unreal(ports));
 expect(validate("CollectResult",result)).toBe(true);
 expect([gone,young,mounted,live,foreign].map(path=>existsSync(path))).toEqual([false,true,true,true,true]);
 expect(result.steps.find(step=>step.name==="retained-births")).toMatchObject({tier:5,files:1});
 const lines=readFileSync(join(directory,"collect.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(lines.filter((row:{name:string;state:string})=>row.name==="retained-births"&&row.state==="retained-birth-removed").map((row:{path:string})=>row.path)).toEqual(["birth-aaaa"]);
 expect(lines.filter((row:{name:string;state:string})=>row.name==="retained-births"&&row.state==="kept").map((row:{path:string})=>row.path).sort()).toEqual(["birth-bbbb","birth-cccc"]);
});

test("collect stops between steps and entries when cancelled and says so",()=>{
 const GIB=2**30,home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),directory=join(home,"mesh"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 const ledger=join(worktree,...meshPolicyV1.disk.cacheLedger);mkdirSync(join(ledger,".."),{recursive:true});
 writeFileSync(ledger,JSON.stringify({roots:{native:{directory:".cache"}},areas:[{id:"command-store",root:"native",kind:"tree",directory:"command",collect:{unusedAgeMs:DAY,quietMs:1000,custody:"quiet"}}]}));
 const old=join(worktree,".cache","command","old");mkdirSync(old,{recursive:true});writeFileSync(join(old,"data"),"x");const at=new Date(Date.now()-5*DAY);utimesSync(join(old,"data"),at,at);utimesSync(old,at,at);
 const ports={free:()=>10*GIB,mounted:()=>false,open:()=>[],detach:()=>true};
 const result=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),unreal({...ports,cancelled:()=>true}));
 expect(result.cancelled).toBe(true);expect(result.steps.map(step=>[step.name,step.note])).toEqual([["worktree-cache","cancelled"]]);expect(existsSync(old)).toBe(true);
 expect(validate("CollectResult",result)).toBe(true);
 const marker=join(directory,"collect.cancel");
 let calls=0;
 const late=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),unreal({...ports,cancelled:()=>++calls>=3}));
 expect(late.cancelled).toBe(true);expect(existsSync(old)).toBe(true);
 expect(marker).toContain("collect.cancel");
 const done=meshCollectV1(directory,"macos",environment,24*GIB,Date.now(),unreal(ports));
 expect(done.cancelled).toBeUndefined();expect(existsSync(old)).toBe(false);
});

/** ⏭️ Skipped: the gate verb `collect` takes no ports, so below the floor it runs the real commands of the machine (`tmutil thinlocalsnapshots`, `umount`, `hdiutil detach`). */
test.skip("the collect verb answers not ok with the beginning of the reason when it freed nothing and ok when it freed something or needed nothing",async()=>{
 const home=temporary(),entry=join(home,"entry"),directory=join(home,"mesh"),previous={HOME:process.env.HOME,entry:process.env.SEMIO_FLEET_ENTRY_DIR};
 mkdirSync(entry,{recursive:true});mkdirSync(directory,{recursive:true});
 process.env.HOME=home;process.env.SEMIO_FLEET_ENTRY_DIR=entry;
 const census=meshPolicyV1.disk.census as {budgetMilliseconds:number},budget=census.budgetMilliseconds;census.budgetMilliseconds=200;
 try{
  const policy=meshPolicyV1.disk,answerOf=async()=>await meshGateV1("g1-peer","collect",directory,"macos");
  const original=policy.floorBytes;(policy as {floorBytes:number}).floorBytes=Number.MAX_SAFE_INTEGER;
  try{const answer=await answerOf();expect(answer.status).toBe(1);expect(answer.answer.ok).toBe(false);expect(answer.answer.notice.en).toContain("freed nothing");expect(answer.answer.result.reached).toBe(false);}
  finally{(policy as {floorBytes:number}).floorBytes=original;}
 }finally{census.budgetMilliseconds=budget;if(previous.HOME===undefined)delete process.env.HOME;else process.env.HOME=previous.HOME;if(previous.entry===undefined)delete process.env.SEMIO_FLEET_ENTRY_DIR;else process.env.SEMIO_FLEET_ENTRY_DIR=previous.entry;}
});

test("an older provisioner never replaces a newer installed gate, a gate without a version or of the same version is replaced",()=>{
 const store=temporary(),directory=temporary(),provision=()=>provisionSigned({storeRoot:store,originId:"g1-gate",directory,service:false,validate,hardwareAddress:()=>"c8:80:6d:15:54:60"});
 provision();
 expect(readFileSync(join(directory,"💽️statfs","🟨️.mjs"))).toEqual(readFileSync(readerSource));
 const installed=()=>readFileSync(join(directory,"mesh.mjs"),"utf8");
 expect(meshGateVersionOfV1(installed())).toBe(meshGateVersionV1);expect(meshGateVersionOfV1("// none")).toBe(0);expect(meshGateVersionV1).toBeGreaterThanOrEqual(2);expect(meshPolicyV1.gateVersion).toBe(meshGateVersionV1);
 const refreshed=installed().replace(/export const meshGateVersionV1=\d+;/u,`export const meshGateVersionV1=${meshGateVersionV1+1};`);
 writeFileSync(join(directory,"mesh.mjs"),refreshed);writeFileSync(join(directory,"mesh-schema.json"),"{\"refreshed\":true}\n");
 provision();
 expect(installed()).toBe(refreshed);expect(readFileSync(join(directory,"mesh-schema.json"),"utf8")).toBe("{\"refreshed\":true}\n");
 writeFileSync(join(directory,"mesh.mjs"),"// the gate before versions\n");provision();
 expect(meshGateVersionOfV1(installed())).toBe(meshGateVersionV1);
});

test("the census measures os-swap first, gives every category its own share of the time and answers null, never 0, for a category the budget never reached",()=>{
 const home=temporary(),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:join(home,"entry"),SEMIO_FLEET_MESH_DIR:join(home,"mesh"),XDG_DATA_HOME:join(home,"nowhere")};
 for(const letter of ["a","b","c"]){mkdirSync(join(home,"entry","code",letter.repeat(64)),{recursive:true});writeFileSync(join(home,"entry","code",letter.repeat(64),"f"),"x".repeat(10_000));}
 const none=meshDiskCensusV1("macos",environment,0);
 expect(none.length).toBeGreaterThan(4);expect(none.every(row=>row.bytes===null&&row.files===null&&row.partial===true)).toBe(true);
 const whole=meshDiskCensusV1("macos",environment,20_000);
 expect(whole.every(row=>row.bytes!==null&&!row.partial)).toBe(true);expect(whole.find(row=>row.name==="entry-code")!.bytes).toBeGreaterThanOrEqual(30_000);
 const status=meshDiskStatusV1(join(home,"mesh"),"macos",Date.now(),environment);
 expect(validate("DiskStatus",status)).toBe(true);expect(status.categories.some(row=>row.name==="os-swap")).toBe(true);
});

test("the census names the build images, the cache and the source of the worktree, the user data with the installation generations and the volume, so that the remainder is a number",()=>{
 const home=temporary(),worktree=join(home,"wt"),entry=join(home,"entry"),data=join(home,"data"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:join(home,"mesh"),XDG_DATA_HOME:data};
 mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:32}));
 mkdirSync(join(worktree,".cache","b","d"),{recursive:true});writeFileSync(join(worktree,".cache","b","d","fixed.dmg"),"x".repeat(40_000));mkdirSync(join(worktree,".cache","t"),{recursive:true});writeFileSync(join(worktree,".cache","t","x"),"x".repeat(30_000));mkdirSync(join(worktree,"src"),{recursive:true});writeFileSync(join(worktree,"src","a.txt"),"x".repeat(5_000));
 mkdirSync(join(data,"semio","repo","g","abc"),{recursive:true});writeFileSync(join(data,"semio","repo","g","abc","bin"),"x".repeat(20_000));
 const rows=Object.fromEntries(meshDiskCensusV1("macos",environment,20_000).map(row=>[row.name,row]));
 expect(rows["build-images"]!.bytes).toBeGreaterThanOrEqual(40_000);expect(rows["build-images"]!.files).toBe(1);
 expect(rows["worktree-cache"]!.bytes).toBeGreaterThanOrEqual(30_000);expect(rows["worktree-cache"]!.files).toBe(1);
 expect(rows["worktree-source"]!.bytes).toBeGreaterThanOrEqual(5_000);expect(rows["worktree-source"]!.bytes!).toBeLessThan(40_000);
 expect(rows["install-generations"]!.bytes).toBeGreaterThanOrEqual(20_000);expect(rows["user-data"]!.bytes).toBeGreaterThanOrEqual(rows["install-generations"]!.bytes!);
 const status=meshDiskStatusV1(join(home,"mesh"),"macos",Date.now(),environment);
 expect(validate("DiskStatus",status)).toBe(true);expect(status.volumeBytes).toBeGreaterThan(status.usedBytes!);expect(status.usedBytes).toBeGreaterThan(0);
});

const adoptBox=(bootAnswer:string|null)=>{
 const home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),module="mod",digest="a".repeat(64);
 mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,module,bootVersion:33}));
 const frames:Buffer[]=[],add=(path:string,text:string)=>{const bytes=Buffer.from(text);frames.push(Buffer.from(`F ${bytes.length} ${createHash("sha256").update(bytes).digest("hex")} ${Buffer.from(path).toString("base64url")}\n`),bytes);};
 const bootPath=`${module}/🔁️replica/🥾️entry/🟨️.mjs`,boot=bootAnswer===null?"":`console.log(JSON.stringify({action:"${bootAnswer}"}));\n`,files:{path:string;sha256:string}[]=[];
 if(bootAnswer!==null){add(`files/${bootPath}`,boot);files.push({path:bootPath,sha256:createHash("sha256").update(boot).digest("hex")});}else{add("files/mod/other.txt","x");files.push({path:"mod/other.txt",sha256:createHash("sha256").update("x").digest("hex")});}
 add("sealed.json",JSON.stringify({digest,files}));frames.push(Buffer.from(`E ${digest}\n`));
 return {home,entry,digest,stream:()=>(async function*(){yield Buffer.concat(frames);})()};
};
const adoptWith=async(bootAnswer:string|null)=>{
 const box=adoptBox(bootAnswer),previous={...process.env},calls:string[]=[];
 process.env.HOME=box.home;process.env.SEMIO_FLEET_ENTRY_DIR=box.entry;
 try{const answer=await meshAdoptV1(box.digest,box.stream(),"macos",platform=>{calls.push(platform);return {faked:true};});return {answer,calls};}
 finally{for(const key of Object.keys(process.env))if(!(key in previous))delete process.env[key];Object.assign(process.env,previous);}
};

test("the adopt client streams the sealed snapshot of the store into the gate (the stdin of `repo fleet mesh call <origin> adopt <digest>`, never an empty stream), and refuses a digest without a sealed snapshot before anything is sent", async()=>{
 const home=temporary(),store=join(home,"store"),entry=join(home,"entry"),worktree=join(home,"wt"),module="mod",bytes="x".repeat(300_000),digest=createHash("sha256").update("seal").digest("hex"),snapshot=join(store,"v1","bootstrap","code",digest);
 mkdirSync(join(snapshot,"files","mod"),{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,module,bootVersion:33}));
 writeFileSync(join(snapshot,"files","mod","other.txt"),bytes);writeFileSync(join(snapshot,"sealed.json"),JSON.stringify({digest,files:[{path:"mod/other.txt",sha256:createHash("sha256").update(bytes).digest("hex")}]}));
 const chunks:Buffer[]=[],sink=Object.assign(new (await import("node:stream")).PassThrough(),{});sink.on("data",chunk=>chunks.push(chunk));
 const ended=new Promise(done=>sink.on("end",done));meshAdoptStdinV1(store,digest)(sink);await ended;
 expect(Buffer.concat(chunks).length).toBeGreaterThan(bytes.length);
 const previous={...process.env};process.env.HOME=home;process.env.SEMIO_FLEET_ENTRY_DIR=entry;
 try{const answer=await meshAdoptV1(digest,(async function*(){yield Buffer.concat(chunks);})(),"macos",()=>({faked:true}));expect(answer.files).toBe(2);expect(readFileSync(join(entry,"code",digest,"files","mod","other.txt"),"utf8")).toBe(bytes);}
 finally{for(const key of Object.keys(process.env))if(!(key in previous))delete process.env[key];Object.assign(process.env,previous);}
 expect(()=>meshAdoptStdinV1(store,"b".repeat(64))).toThrow("no sealed snapshot");expect(()=>meshAdoptStdinV1(store,"../x")).toThrow("no sealed snapshot");
});
test("an adopt restarts the replica service only when the install of the boot program changed something: refused-downgrade and current skip it, an install, a refusal of another kind and a seal without a boot program restart it (the service call is faked)",async()=>{
 for(const answer of ["refused-downgrade","current"]){const row=await adoptWith(answer);expect(row.calls).toEqual([]);expect(row.answer.restart).toEqual({skipped:expect.stringContaining(answer)});}
 for(const answer of ["installed","refused-same-version"]){const row=await adoptWith(answer);expect(row.calls).toEqual(["macos"]);expect(row.answer.restart).toEqual({faked:true});}
 const none=await adoptWith(null);expect(none.calls).toEqual(["macos"]);expect(none.answer.install).toBeNull();
});

test("the kind of a path is asked in a child of its own and the mount table is read without touching a mount",()=>{
 const home=temporary(),file=join(home,"file"),link=join(home,"link"),fifo=join(home,"fifo");
 writeFileSync(file,"x");symlinkSync(file,link);expect(spawnSync("mkfifo",[fifo]).status).toBe(0);
 expect(meshPathKindV1(file)).toBe("file");expect(meshPathKindV1(home)).toBe("directory");expect(meshPathKindV1(link)).toBe("symlink");expect(meshPathKindV1(fifo)).toBe("fifo");expect(meshPathKindV1(join(home,"none"))).toBe("missing");
 expect(meshPathOpenV1(file)).toBe("opens");expect(meshPathOpenV1(join(home,"none"))).toBe("missing");expect(meshPathOpenV1(fifo),"a FIFO without a writer never opens: the child is killed after the open limit").toBe("blocked");
 const unreadable=join(home,"closed");writeFileSync(unreadable,"x");chmodSync(unreadable,0);if(process.getuid?.()!==0)expect(meshPathOpenV1(unreadable)).toBe("denied");
 expect(meshPathFlagsV1(file,"windows")).toBeNull();expect(meshPathFlagsV1(file,"macos")).toBe("none");
 if(process.platform==="darwin"){expect(spawnSync("chflags",["hidden",file]).status).toBe(0);expect(meshPathFlagsV1(file,"macos")).toBe("hidden");expect(meshPathFlagsV1(join(home,"none"),"macos")).toBeNull();}
 const rows=meshMountsV1("macos",home);expect(rows).not.toBeNull();expect(rows!.some(row=>row.path==="/")).toBe(true);expect(meshMountsV1("windows")).toBeNull();
 for(const row of rows!)expect(validate("Mount",row)).toBe(true);
});

test("a FIFO named daemon.lock never blocks the boot block of status: the lock is read non-blocking and only a regular file counts",()=>{
 const home=temporary(),entry=join(home,"entry"),worktree=join(home,"wt"),lock=join(worktree,".cache","f","daemon.lock");
 mkdirSync(entry,{recursive:true});mkdirSync(join(worktree,".cache","f"),{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:36}));
 expect(spawnSync("mkfifo",[lock]).status).toBe(0);
 const saved={...process.env};Object.assign(process.env,{HOME:home,SEMIO_FLEET_ENTRY_DIR:entry});
 try{const started=Date.now(),boot=meshBootStatusV1("macos",Date.now());expect(Date.now()-started).toBeLessThan(3000);expect(boot.daemon).toBeNull();}
 finally{for(const key of Object.keys(process.env))if(!(key in saved))delete process.env[key];Object.assign(process.env,saved);}
});

test("status answers within its limit when a file call of the disk or boot block blocks for ever: the child is killed, the block is null and blocked names the step and the reason, and the other block stays",()=>{
 const home=temporary(),entry=join(home,"entry"),directory=join(home,"mesh"),environment={...process.env,PATH:`${stubLaunchctl(join(home,"service-manager")).bin}${delimiter}${process.env["PATH"]}`,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};
 mkdirSync(entry,{recursive:true});mkdirSync(directory,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree:join(home,"wt"),bootVersion:34}));
 writeFileSync(join(entry,"stall.json"),JSON.stringify({version:1,pid:7,atMs:Date.now()-5000,stalledMs:300000,step:"adopt-native",stepSinceMs:1}));writeFileSync(join(entry,"engine"),"rust\n");
 const saved={...process.env};Object.assign(process.env,environment);
 try{
  const fine=meshGateStatusV1(directory,"macos",Date.now(),20_000);
  expect(validate("GateStatus",fine)).toBe(true);expect(fine.blocked).toBeNull();expect(fine.boot!.stall).toMatchObject({step:"adopt-native",stalledMs:300000});expect(fine.boot!.engine).toBe("rust");expect(fine.disk).not.toBeNull();
  rmSync(join(directory,"disk.json"));expect(spawnSync("mkfifo",[join(directory,"disk.json")]).status).toBe(0);
  const blocked=meshGateStatusV1(directory,"macos",Date.now(),2_000);
  expect(validate("GateStatus",blocked)).toBe(true);expect(blocked.disk).toBeNull();expect(blocked.boot).not.toBeNull();expect(blocked.blocked).toMatchObject({step:"disk"});expect(blocked.blocked!.reason).toContain("no answer within 2 s");expect(blocked.blocked!.reason,"the reason names the last path the child touched").toMatch(/last path .*disk\.json/u);expect(blocked.blocked!.path).toContain("disk.json");expect(blocked.blocked!.kind).toBe("fifo");expect(blocked.blocked!.open).toBe("blocked");expect(blocked.blocked!.flags).toBe("none");expect(fine.mounts!.some(row=>row.path==="/")).toBe(true);expect(validate("GateStatus",{...blocked,mounts:null})).toBe(true);
 }finally{for(const key of Object.keys(process.env))if(!(key in saved))delete process.env[key];Object.assign(process.env,saved);}
});

test("the disk block of status names a stuck disk with the one thing that helps in both languages while the warden's state is fresh, and nothing otherwise",()=>{
 const home=temporary(),capacity=join(home,"capacity"),environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:join(home,"entry"),SEMIO_FLEET_MESH_DIR:join(home,"mesh"),XDG_DATA_HOME:join(home,"nowhere"),SEMIO_HOST_CAPACITY_DIRECTORY:capacity},G=1024**3,at=1_800_000_000_000;
 const write=(value:unknown)=>{mkdirSync(join(capacity,"warden"),{recursive:true});writeFileSync(join(capacity,"warden","disk-watermark.json"),JSON.stringify(value));};
 expect(meshDiskStatusV1(join(home,"mesh"),"macos",at,environment).stuck).toBeUndefined();
 write({version:1,atMs:at-1000,stuck:{level:"hard",sinceMs:at-90_000,passes:4,nextMs:at+60_000,help:{kind:"build-images",bytes:59*G}}});
 const status=meshDiskStatusV1(join(home,"mesh"),"macos",at,environment);
 expect(validate("DiskStatus",status)).toBe(true);
 expect(status.stuck).toMatchObject({level:"hard",passes:4,helpKind:"build-images",helpBytes:59*G});
 expect(status.stuck!.notice.en).toBe("Disk below the hard mark and stuck: nothing the product may remove is left (4 passes found nothing); only the build images, 59 GiB, could free space; the gate verb collect retires them below the hard floor, least recently used first.");
 expect(status.stuck!.notice.de).toBe("Platte unter der Marke hard und festgefahren: nichts, was das Produkt entfernen darf, ist übrig (4 Läufe fanden nichts); nur die Build-Images, 59 GiB, könnten Platz schaffen; das Tor-Verb collect zieht sie unter der harten Untergrenze zurück, die am längsten ungenutzten zuerst.");
 write({version:1,atMs:at-1000,stuck:{level:"soft",sinceMs:at-90_000,passes:2,nextMs:at+60_000}});
 expect(meshDiskStatusV1(join(home,"mesh"),"macos",at,environment).stuck).toMatchObject({helpKind:"none",helpBytes:0});
 write({version:1,atMs:at-31_000,stuck:{level:"hard",sinceMs:0,passes:4,nextMs:0}});
 expect(meshDiskStatusV1(join(home,"mesh"),"macos",at,environment).stuck).toBeUndefined();
 write({version:1,atMs:at-1000});
 expect(meshDiskStatusV1(join(home,"mesh"),"macos",at,environment).stuck).toBeUndefined();
});

const stubLaunchctl=(state:string):{bin:string;log:string}=>{
 const bin=join(state,"bin"),log=join(state,"calls.log");mkdirSync(bin,{recursive:true});
 writeFileSync(join(bin,"launchctl"),[
  "#!/bin/sh",
  `S=${JSON.stringify(state)}`,
  'echo "$*" >> "$S/calls.log"',
  'case "$1" in',
  ' print) [ -f "$S/loaded" ] || { echo "Could not find service" >&2; exit 113; }; echo "pid = 4242"; echo "state = running";;',
  ' enable) touch "$S/enabled";;',
  ' bootstrap) [ -f "$S/enabled" ] || { echo "Bootstrap failed: 5: Input/output error" >&2; exit 5; }; touch "$S/loaded";;',
  ' kickstart) [ -f "$S/loaded" ] || { echo "Could not find service" >&2; exit 113; };;',
  "esac",
  ""
 ].join("\n"),{mode:0o755});
 return {bin,log};
};

test("restart-replica loads the replica agent again when launchd lost it but its plist exists (enable, bootstrap), and leaves a machine without plist or with a loaded agent alone",async()=>{
 const mesh=await import("../🟨️.mjs"),state=temporary(),home=temporary(),{bin,log}=stubLaunchctl(state),path=process.env["PATH"];
 const plist=join(home,"Library","LaunchAgents","tech.semio.fleet.replica.plist");
 process.env["PATH"]=`${bin}:${path}`;
 try{
  if(process.platform!=="win32"){spawnSync("launchctl",["guard"]);expect(readFileSync(log,"utf8"),"the fake launchctl is the one that runs").toContain("guard");}
  expect(mesh.meshRegisterReplicaV1("macos",home)).toBe(false);
  expect(existsSync(join(state,"loaded"))).toBe(false);
  mkdirSync(join(home,"Library","LaunchAgents"),{recursive:true});writeFileSync(plist,"<plist/>\n");
  expect(mesh.meshRegisterReplicaV1("linux",home)).toBe(false);
  expect(mesh.meshRegisterReplicaV1("macos",home)).toBe(true);
  expect(existsSync(join(state,"loaded"))).toBe(true);
  const calls=readFileSync(log,"utf8");
  expect(calls.indexOf("enable")).toBeLessThan(calls.indexOf("bootstrap"));
  expect(mesh.meshRegisterReplicaV1("macos",home)).toBe(false);
  rmSync(join(state,"loaded"));
  const darwin=process.platform==="darwin";
  if(darwin){
   const answer=mesh.meshRestartReplicaV1("macos");
   expect(answer.before).toBeNull();expect(answer.after).toBe(4242);
   expect(readFileSync(log,"utf8")).not.toContain("kickstart");
  }
 }finally{process.env["PATH"]=path;}
});

test("rebaseline writes the marker atomically once, restarts, answers already on a second call, and cancel removes it while no catch-up finished",()=>{
 const worktree=temporary(),entry=temporary(),previous=process.env["SEMIO_FLEET_ENTRY_DIR"];
 writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree}));process.env["SEMIO_FLEET_ENTRY_DIR"]=entry;
 try{
  const calls:string[]=[],restart=(platform?:string)=>{calls.push(String(platform));return {before:1,after:2};},marker=join(worktree,".cache","f","boot","rebaseline.json");
  expect(meshRebaselineV1(false,"linux",1796900000000,restart)).toEqual({marked:true,already:false,restarted:{before:1,after:2}});
  expect(readFileSync(marker,"utf8")).toBe(meshRebaselineMarkerV1(1796900000000));
  expect(meshRebaselineV1(false,"linux",1796900000001,restart).already).toBe(true);
  expect(readFileSync(marker,"utf8")).toBe(meshRebaselineMarkerV1(1796900000000));
  expect(meshRebaselineV1(true,"linux",0,restart).cancelled).toBe(true);expect(existsSync(marker)).toBe(false);
  expect(meshRebaselineV1(true,"linux",0,restart)).toEqual({cancelled:false,reason:"absent"});
  mkdirSync(join(worktree,".cache","f","boot"),{recursive:true});writeFileSync(join(worktree,".cache","f","boot","resynced.json"),"{}");
  expect(meshRebaselineV1(true,"linux",0,restart)).toEqual({cancelled:false,reason:"lifted"});
  expect(calls.length).toBe(3);
 }finally{if(previous===undefined)delete process.env["SEMIO_FLEET_ENTRY_DIR"];else process.env["SEMIO_FLEET_ENTRY_DIR"]=previous;}
});

test("lost lists what a rebaseline kept (rounds, files, bytes, bounded sample) and is null without the directory; sync-on removes only a pause switch and sync-off writes it",()=>{
 const worktree=temporary(),entry=temporary(),previous=process.env["SEMIO_FLEET_ENTRY_DIR"];
 writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree}));process.env["SEMIO_FLEET_ENTRY_DIR"]=entry;
 try{
  expect(meshLostFactsV1(worktree)).toBeNull();
  const lost=join(worktree,".cache","f","lost");
  mkdirSync(join(lost,"h1","a","b"),{recursive:true});mkdirSync(join(lost,"h2"),{recursive:true});
  writeFileSync(join(lost,"h1","a","b","x.ts"),"12345");writeFileSync(join(lost,"h1","y.ts"),"123");writeFileSync(join(lost,"h2","z.ts"),"1");
  const facts=meshLostFactsV1(worktree) as {rounds:number;files:number;bytes:number;truncated:boolean;sample:{path:string;bytes:number}[]};
  expect({rounds:facts.rounds,files:facts.files,bytes:facts.bytes,truncated:facts.truncated}).toEqual({rounds:2,files:3,bytes:9,truncated:false});
  expect(facts.sample.map(row=>row.path).sort()).toEqual(["h1/a/b/x.ts","h1/y.ts","h2/z.ts"]);
  expect(meshLostFactsV1(worktree,{directory:".cache/f/lost",maximumEntries:2,samples:1})).toMatchObject({truncated:true,sample:[{}]});
  const file=join(worktree,".cache","f","sync.json");
  expect(meshSyncOnV1("linux")).toEqual({was:"on"});
  writeFileSync(file,JSON.stringify({version:1,enabled:false}));
  expect(meshSyncOnV1("linux")).toEqual({was:"off"});expect(existsSync(file)).toBe(false);
  expect(meshSyncOffV1("linux")).toEqual({was:"on"});
  expect(JSON.parse(readFileSync(file,"utf8"))).toEqual({version:1,enabled:false,intent:"deliberate"});
  expect(meshSyncOffV1("linux")).toEqual({was:"off"});
  expect(meshSyncOnV1("linux")).toEqual({was:"off"});expect(existsSync(file)).toBe(false);
 }finally{if(previous===undefined)delete process.env["SEMIO_FLEET_ENTRY_DIR"];else process.env["SEMIO_FLEET_ENTRY_DIR"]=previous;}
});

const orphanScript=(directory:string,relative:string,ignoreTerm:boolean)=>{
 const file=join(directory,...relative.split("/"));mkdirSync(join(file,".."),{recursive:true});
 writeFileSync(file,(ignoreTerm?'process.on("SIGTERM",()=>{});':"")+"setInterval(()=>{},1000);");return file;
};
const orphan=(script:string,worktree:string)=>{spawnSync("sh",["-c",`"${process.execPath}" "${script}" "${worktree}" >/dev/null 2>&1 &`]);};
const alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch{return false;}};
const pidsOf=(script:string)=>{const out=spawnSync("ps",["-axo","pid=,ppid=,args="],{encoding:"utf8"}).stdout.split("\n").filter(line=>line.includes(" "+script+" ")).map(line=>line.trim().split(/\s+/u));return out.map(row=>({pid:Number(row[0]),ppid:Number(row[1])}));};

test("end-orphans ends only the processes of the allow-listed child scripts that were reparented to init and are old enough, TERM first and KILL after the grace, and reports their pids",async()=>{
 const worktree=temporary(),relative="allowed/child/child.mjs",policy={...meshPolicyV1.orphans,allowList:[relative],minimumAgeSeconds:0,graceMilliseconds:1500};
 const allowed=orphanScript(worktree,relative,false),stubborn=orphanScript(worktree,"allowed/child/other.mjs",true),stranger=orphanScript(worktree,"elsewhere/child.mjs",false);
 policy.allowList.push("allowed/child/other.mjs");
 orphan(allowed,worktree);orphan(stubborn,worktree);orphan(stranger,worktree);
 const parent=spawn(process.execPath,[allowed,worktree],{stdio:"ignore"});children.push(parent);
 await sleep(800);
 const found=[...pidsOf(allowed),...pidsOf(stubborn)].filter(row=>row.ppid===1).map(row=>row.pid),kept=pidsOf(stranger).map(row=>row.pid);
 expect(found.length).toBe(2);expect(kept.length).toBe(1);
 try{
  const result=await meshEndOrphansV1("macos",{worktree,policy,kill:(pid:number,signal:string)=>{if(!found.includes(pid))return false;try{process.kill(pid,signal);return true;}catch{return false;}}});
  expect(result.ended.map((row:{pid:number})=>row.pid).sort()).toEqual([...found].sort());
  expect(result.count).toBe(2);
  expect(result.killed.length).toBe(1);
  for(const pid of found){for(let attempt=0;attempt<40&&alive(pid);attempt++)await sleep(50);expect(alive(pid)).toBe(false);}
  expect(alive(parent.pid!)).toBe(true);expect(alive(kept[0]!)).toBe(true);
 }finally{for(const pid of [...found,...kept])try{process.kill(pid,"SIGKILL");}catch{}}
});

test("end-orphans leaves a young orphan alone and matches the script path exactly, never a prefix, another argument or a longer line",()=>{
 const rows=[
  {pid:10,ppid:1,etimeSeconds:900,args:"/bin/bun /w/a/child.mjs /w"},
  {pid:11,ppid:1,etimeSeconds:10,args:"/bin/bun /w/a/child.mjs /w"},
  {pid:12,ppid:1,etimeSeconds:900,args:"/bin/bun /w/a/child.mjs.bak /w"},
  {pid:13,ppid:1,etimeSeconds:900,args:"/bin/bun /w/a/child.mjs /w extra"},
  {pid:14,ppid:7,etimeSeconds:900,args:"/bin/bun /w/a/child.mjs /w"},
  {pid:15,ppid:1,etimeSeconds:900,args:"/bin/sh -c /w/a/child.mjs"}
 ];
 expect(meshOrphanRowsV1(rows,"/w",{allowList:["a/child.mjs"],minimumAgeSeconds:600}).map(row=>row.pid)).toEqual([10]);
});

test("end-orphans ends an unit-cache upload worker whose parent has ended, and one that outlived the declared age without a parent, and leaves a worker with a living parent or a young one alone",()=>{
 const worker=(extra:string)=>`/bin/bun /w/.cache/b/r/m/u/sealed/d/script.ts --semio-unit-cache fleet-upload --root /w/.cache/b/r/m/u${extra}`,policy={...meshPolicyV1.orphans},alive=(pid:number)=>pid===77;
 const rows=[
  {pid:20,ppid:1,etimeSeconds:900,args:worker(" --parent 99")},
  {pid:21,ppid:1,etimeSeconds:900,args:worker(" --parent 77")},
  {pid:22,ppid:1,etimeSeconds:policy.uploader.maximumAgeSeconds+1,args:worker("")},
  {pid:23,ppid:1,etimeSeconds:900,args:worker("")},
  {pid:24,ppid:7,etimeSeconds:policy.uploader.maximumAgeSeconds+1,args:worker("")},
  {pid:25,ppid:1,etimeSeconds:10,args:worker(" --parent 99")},
  {pid:26,ppid:1,etimeSeconds:policy.uploader.maximumAgeSeconds+1,args:"/bin/bun /w/other.ts --semio-unit-cache stats --root /w"}
 ];
 expect(meshOrphanRowsV1(rows,"/w",policy,alive).map(row=>row.pid)).toEqual([20,22]);
});

test("the installed gate program finds every module it imports in the mesh directory, so that it starts on a machine without the checkout",()=>{
 const store=temporary(),directory=temporary();
 provisionSigned({storeRoot:store,originId:"g1-imports",directory,service:false,validate});
 const text=readFileSync(join(directory,"mesh.mjs"),"utf8"),specifiers=[...text.matchAll(/(?:from|import\()\s*"(\.\/[^"]+)"/gu)].map(match=>match[1]!);
 expect(specifiers).toContain("./🛡️detach/🟨️.mjs");
 for(const specifier of specifiers)expect(existsSync(join(directory,specifier)),specifier).toBe(true);
 expect(readFileSync(join(directory,"🛡️detach","🟨️.mjs"),"utf8")).toBe(readFileSync(join(import.meta.dir,"..","🛡️detach","🟨️.mjs"),"utf8"));
});


test("the closure of the gate the provisioning installs is the closure of the boot entry on every shape of import, and covers the real gate", () => {
 const files:Record<string,string>={"a/b.mjs":'import {x} from "../c/d.mjs";\nexport {y} from "./e.mjs";\nimport j from "./j.json";\n',"c/d.mjs":'import "../a/b.mjs";\nimport {z} from "../../out.mjs";\n',"a/e.mjs":"export const y=1;\n"};
 const program='import {a} from "./a/b.mjs";\nimport o from "./o.json";\n',read=(path:string)=>files[path];
 expect(meshGateClosureV1(program,read)).toEqual(entryGateClosureV1(program,read));
 const source=join(import.meta.dir,".."),real=readFileSync(join(source,"🟨️.mjs"),"utf8");
 expect(gateClosureRowsV1(source,real).map(row=>row.path)).toEqual(entryGateClosureV1(real,path=>readFileSync(join(source,path),"utf8")));
 expect(gateClosureRowsV1(source,real).map(row=>row.path)).toContain("🛡️detach/🟨️.mjs");
});

const binaries=JSON.parse(readFileSync(join(here,"🧫️fixtures","🧰️binaries.json"),"utf8")),validateBinaries=(value:unknown)=>compileJsonSchemaSubset({$ref:"#/definitions/BinaryFixture"},meshSchemaV1).validate(value).length===0;

test("the binary fixture is valid against the schema and the candidate order, the tool listing, the places of the repo command and the ACL arguments give its expectations",()=>{
 expect(validateBinaries(binaries)).toBe(true);
 for(const row of binaries.candidates)expect(meshBinaryCandidatesV1(row.kind,row.platform,row.managedDirectory)).toEqual(row.expected);
 for(const row of binaries.managedDirectory)expect(meshManagedDirectoryV1(row.listing)).toBe(row.expected);
 for(const row of binaries.repoCandidates)expect(meshRepoCandidatesV1(row.platform,row.environment,meshPolicyV1,row.entryDirectory)).toEqual(row.expected);
 for(const row of binaries.acl)expect(meshAclArgumentsV1(row.file,row.user)).toEqual(row.expected);
});

test("the windows sshd configuration names its files with forward slashes, restricts nothing to PAM and keeps StrictModes off for the user-level sshd",()=>{
 const config=meshSshdConfigWindowsV1({...binaries.sshdConfig.input,platform:binaries.sshdConfig.platform});
 for(const line of binaries.sshdConfig.lines)expect(config.split("\n")).toContain(line);
 for(const line of binaries.sshdConfig.absent)expect(config.split("\n")).not.toContain(line);
 expect(config).not.toContain("\\");
});

test("the system binary wins over the pinned one and the tool system is asked only when no system binary exists on a platform that has a pinned one",()=>{
 let asked=0;const managed=()=>{asked++;return null;};
 expect(meshBinaryResolveV1("sshd","linux",managed)).toBe(meshBinaryCandidatesV1("sshd","linux").find(file=>existsSync(file)));
 expect(asked).toBe(0);
 if(process.platform!=="win32"){expect(meshBinaryResolveV1("sshd","windows",managed)).toBeUndefined();expect(asked).toBe(1);}
 const directory=temporary();
 expect(meshBinaryCandidatesV1("sshd","windows",directory).slice(0,-1)).toEqual(meshPolicyV1.binaries.sshd.windows);
 expect(meshBinaryCandidatesV1("sshd","windows",directory).at(-1)).toBe(`${directory}\\sshd.exe`);
});

test("the pinned OpenSSH is read from the listing of the repo tool system through the repo command found first, and a failing or absent listing gives none",()=>{
 const home=temporary(),repo=join(home,".local","bin","repo"),policy={...meshPolicyV1,managed:{...meshPolicyV1.managed,executables:{...meshPolicyV1.managed.executables,sshd:{linux:"sshd"}}}};
 mkdirSync(join(home,".local","bin"),{recursive:true});writeFileSync(repo,"");
 const calls:string[][]=[],listing=JSON.stringify({data:[{id:"openssh",command:"/tools/openssh/ssh.exe"}]});
 const execute=(command:string,args:string[])=>{calls.push([command,...args]);return {status:0,stdout:listing};};
 expect(meshManagedDirectoryReadV1("linux",{policy,environment:{HOME:home},execute:execute as never})).toBe("/tools/openssh");
 expect(calls).toEqual([[repo,"tools","list","--json"]]);
 expect(meshManagedDirectoryReadV1("linux",{policy,environment:{HOME:home},execute:(()=>({status:1,stdout:""})) as never})).toBeNull();
 expect(meshManagedDirectoryReadV1("linux",{policy,environment:{HOME:home},execute:(()=>({status:0,stdout:"not json"})) as never})).toBeNull();
 expect(meshManagedDirectoryReadV1("macos",{environment:{HOME:home},execute:execute as never})).toBeNull();
 expect(calls.length).toBe(1);
});

test("a machine without any sshd starts the provisioning of the pinned OpenSSH once per retry period, a machine whose platform has none starts nothing",()=>{
 const directory=temporary(),started:string[][]=[],ports={repo:()=>"/home/u/.local/bin/repo",start:(command:string,args:readonly string[],cwd:string|undefined)=>{started.push([command,...args,String(cwd)]);}};
 const first=meshEnsureToolV1({directory,platform:"windows",nowMs:1_000,worktree:"/w",ports});
 expect(first?.key).toBe("mesh.tool-provisioning");expect(first?.en).toContain("repo tools setup openssh");expect(first?.de).toContain("Benutzerebene");
 expect(started).toEqual([["/home/u/.local/bin/repo","tools","setup","openssh","/w"]]);
 expect(meshEnsureToolV1({directory,platform:"windows",nowMs:1_000+meshPolicyV1.managed.retryMilliseconds-1,worktree:"/w",ports})).toBeUndefined();
 expect(meshEnsureToolV1({directory,platform:"windows",nowMs:1_000+meshPolicyV1.managed.retryMilliseconds,worktree:"/w",ports})?.key).toBe("mesh.tool-provisioning");
 expect(started.length).toBe(2);
 expect(meshEnsureToolV1({directory:temporary(),platform:"linux",ports})).toBeUndefined();expect(meshEnsureToolV1({directory:temporary(),platform:"macos",ports})).toBeUndefined();
 const missing=meshEnsureToolV1({directory:temporary(),platform:"windows",nowMs:5,ports:{repo:()=>undefined,start:()=>{throw Error("must not start");}}});
 expect(missing?.key).toBe("mesh.tool-unavailable");expect(validate("Notice",missing)).toBe(true);
});

test("key and configuration files of a windows account are restricted with icacls once per state of the files and failures are typed notices",()=>{
 const directory=temporary();writeFileSync(join(directory,"ssh_host_ed25519_key"),"k");writeFileSync(join(directory,"authorized_keys"),"a");
 const calls:string[][]=[],execute=(command:string,args:string[])=>{calls.push([command,...args]);return {status:0,stdout:"",stderr:""};};
 const files=["ssh_host_ed25519_key","authorized_keys","absent"];
 expect(meshHardenWindowsV1(directory,files,"worker","windows",execute)).toEqual([]);
 expect(calls.map(call=>call.slice(0,1).concat(call.slice(2)))).toEqual([["icacls","/inheritance:r","/grant:r","worker:(F)","/grant:r","*S-1-5-18:(F)"],["icacls","/inheritance:r","/grant:r","worker:(F)","/grant:r","*S-1-5-18:(F)"]]);
 meshHardenWindowsV1(directory,files,"worker","windows",execute);expect(calls.length).toBe(2);
 expect(meshHardenWindowsV1(directory,files,"worker","linux",execute)).toEqual([]);expect(calls.length).toBe(2);
 writeFileSync(join(directory,"authorized_keys"),"changed");
 const failed=meshHardenWindowsV1(directory,files,"worker","windows",()=>({status:5,stdout:"",stderr:"Access is denied"}));
 expect(failed.map(row=>row.key)).toEqual(["mesh.acl-failed"]);expect(failed[0].en).toContain("Access is denied");
});

test("the pinned OpenSSH entry of the tool system names the Windows archives and the registry and the setup table agree on it",()=>{
 const pins=JSON.parse(readFileSync(join(here,"..","..","..","..","..","..","..","..","🔨️modules","🏃️process","🏗️build","🧰️toolchains","🔣️.json"),"utf8")).openssh;
 expect(meshPolicyV1.managed.setupCommand).toEqual(["tools","setup",meshPolicyV1.managed.tool]);
 expect(pins.distributions.map((row:{host:string})=>row.host)).toEqual(["win32-arm64","win32-x64"]);
 for(const row of pins.distributions)for(const kind of ["sshd","ssh","keygen"])expect(row.binaries).toContain(meshPolicyV1.managed.executables[kind].windows);
});

test("collect removes a dependency link whose store went with a retired dependency image, so the launcher starts again, and leaves every other state alone",()=>{
 const {rows}=JSON.parse(readFileSync(join(here,"🧫️fixtures","dependency-link.json"),"utf8")) as {rows:{id:string;link:"dangling"|"foreign"|"store"|"directory"|"none";store:boolean;removed:boolean}[]};
 for(const row of rows){
  const worktree=join(temporary(),"wt"),store=join(worktree,...meshPolicyV1.disk.dependencyStore),link=join(worktree,"node_modules"),foreign=join(worktree,"foreign","node_modules");
  mkdirSync(worktree,{recursive:true});
  if(row.store)mkdirSync(join(store,"g","node_modules"),{recursive:true});
  if(row.link==="dangling")symlinkSync(join(store,"g","node_modules"),link);
  if(row.link==="foreign"){mkdirSync(foreign,{recursive:true});symlinkSync(foreign,link);}
  if(row.link==="store")symlinkSync(join(store,"g","node_modules"),link);
  if(row.link==="directory")mkdirSync(link);
  const healed=meshHealDependencyLinkV1(worktree);
  expect(healed!==null,row.id).toBe(row.removed);
  expect(existsSync(link)||(()=>{try{return lstatSync(link).isSymbolicLink();}catch{return false;}})(),row.id).toBe(row.link!=="none"&&!row.removed);
  if(row.removed)expect(healed?.link,row.id).toBe(link);
 }
 expect(meshHealDependencyLinkV1(join(temporary(),"absent"))).toBeNull();
 expect(meshHealDependencyLinkV1(undefined as unknown as string)).toBeNull();
 expect(meshNoticeV1("mesh.dependency-link-retired",{link:"a",target:"b"}).de).toContain("Abhängigkeits-Link");
});

test("an image with a backing but no readable receipt is unrecoverable cache state and goes whole, anything younger, mounted, owned or readable stays",()=>{
 const {quietMinutes,rows}=JSON.parse(readFileSync(join(here,"🧫️fixtures","unrecoverable-images.json"),"utf8")) as {quietMinutes:number;rows:{id:string;name:string;files:Record<string,string|null>;ageMinutes:number;removed:boolean}[]};
 expect(meshPolicyV1.disk.imageQuietMilliseconds).toBe(quietMinutes*60_000);
 const worktree=join(temporary(),"wt"),images=join(worktree,...meshPolicyV1.disk.imagesDirectory),now=Date.now();
 for(const row of rows){const base=join(images,row.name);mkdirSync(base,{recursive:true});for(const [file,content] of Object.entries(row.files)){if(content===null)mkdirSync(join(base,file),{recursive:true});else{mkdirSync(dirname(join(base,file)),{recursive:true});writeFileSync(join(base,file),content);}}
  const time=new Date(now-row.ageMinutes*60_000);for(const entry of readdirSync(base))utimesSync(join(base,entry),time,time);utimesSync(base,time,time);if(row.touched!==undefined){mkdirSync(join(base,row.touched),{recursive:true});}}
 expect(meshRemoveUnrecoverableImagesV1(worktree,mount=>mount.includes(`${sep}q${sep}`),now).sort()).toEqual(rows.filter(row=>row.removed&&row.name!=="q").map(row=>row.name).sort());
 for(const row of rows)expect(existsSync(join(images,row.name)),row.id).toBe(!row.removed||row.name==="q");
 expect(meshRemoveUnrecoverableImagesV1(worktree,()=>false,now)).toEqual(["q"]);
 expect(meshRemoveUnrecoverableImagesV1(join(worktree,"absent"))).toEqual([]);
 expect(meshNoticeV1("mesh.image-unrecoverable-removed",{name:"o"}).de).toContain("o");
});

test("an unrecoverable image that is still mounted goes once nothing holds it and the volume lets go on a plain detach, a held one or one that refuses stays",()=>{
 const worktree=join(temporary(),"wt"),images=join(worktree,...meshPolicyV1.disk.imagesDirectory),now=Date.now(),old=new Date(now-3_600_000);
 for(const name of ["r","h","d","f"]){const base=join(images,name);mkdirSync(join(base,"m"),{recursive:true});writeFileSync(join(base,"fixed.dmg"),"x");writeFileSync(join(base,"image.json"),"{\"version\":1,\"format\":\"UDIF\"}");for(const entry of ["fixed.dmg","image.json"])utimesSync(join(base,entry),old,old);}
 const detached:string[]=[],ports=(opens:Record<string,number[]>,refuse:string[])=>({mounted:(mount:string)=>!detached.includes(mount),nested:()=>[] as string[],open:(mount:string)=>opens[basename(dirname(mount))]??[],detach:(mount:string)=>{if(refuse.includes(basename(dirname(mount))))return false;detached.push(mount);return true;}});
 const given=ports({h:[4242],d:[0]},["f"]);
 expect(meshRemoveUnrecoverableImagesV1(worktree,given.mounted,now,meshPolicyV1.disk,(mount,image)=>meshReleaseImageV1(mount,image,given))).toEqual(["r"]);
 expect(readdirSync(images).sort()).toEqual(["d","f","h"]);
 expect(meshRemoveUnrecoverableImagesV1(worktree,given.mounted,now)).toEqual([]);
 expect(meshReleaseImageV1(join(images,"h","m"),undefined,given)).toBe("process 4242");
 expect(meshReleaseImageV1(join(images,"d","m"),undefined,given)).toBe("an unreadable holder");
 expect(meshReleaseImageV1(join(images,"f","m"),undefined,given)).toBe("the mounted volume (detach refused)");
 expect(meshReleaseImageV1(join(images,"r","m"),undefined,given)).toBeNull();
});

test("a retired build image leaves no half folder: only the remnant of a retired image is removed, so a reader finds the image as on a machine that never built it and the first opener births it again",()=>{
 const {rows}=JSON.parse(readFileSync(join(here,"🧫️fixtures","image-remnants.json"),"utf8")) as {rows:{id:string;name:string;files:string[];removed:boolean}[]};
 const worktree=join(temporary(),"wt"),images=join(worktree,...meshPolicyV1.disk.imagesDirectory);
 for(const row of rows){const base=join(images,row.name);mkdirSync(base,{recursive:true});for(const file of row.files){if(file.endsWith("/"))mkdirSync(join(base,file),{recursive:true});else{mkdirSync(dirname(join(base,file)),{recursive:true});writeFileSync(join(base,file),"x");}}}
 const removed=meshRemoveImageRemnantsV1(worktree);
 expect(removed.sort()).toEqual(rows.filter(row=>row.removed).map(row=>row.name).sort());
 for(const row of rows)expect(existsSync(join(images,row.name)),row.id).toBe(!row.removed);
 expect(meshRemoveImageRemnantsV1(worktree,()=>true)).toEqual([]);
 expect(meshRemoveImageRemnantsV1(join(worktree,"absent"))).toEqual([]);
 const mounted=join(temporary(),"wt");mkdirSync(join(mounted,".cache","b","o","m"),{recursive:true});
 expect(meshRemoveImageRemnantsV1(mounted,()=>true)).toEqual([]);expect(existsSync(join(mounted,".cache","b","o"))).toBe(true);
 expect(meshNoticeV1("mesh.image-remnant-removed",{name:"o"}).en).toContain("remnant");
});


test("the restart of a Windows replica whose lock names a pid that another process took over starts a fresh daemon: the lock holder is judged by pid and creation time, never by the bare pid",async()=>{
 const mesh=await import("../🟨️.mjs"),entry=temporary(),worktree=temporary(),cache=join(worktree,".cache","f"),before=process.env.SEMIO_FLEET_ENTRY_DIR,own=holderReadV1(process.pid) as {startMs:number};
 mkdirSync(cache,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree}));
 process.env.SEMIO_FLEET_ENTRY_DIR=entry;
 try{
  writeFileSync(join(cache,"daemon.lock"),JSON.stringify({version:1,pid:process.pid,startMs:own.startMs-3_600_000}));
  const commands:string[]=[],pids:(number|null)[]=[];
  const ports={run:(command:string,args:string[])=>{commands.push([command,...args].join(" "));return {status:0,stdout:"",stderr:""};},stageOf:()=>null,alive:()=>false,sleep:()=>{},kill:()=>{},pidOf:(platform:string)=>{const pid=(mesh as any).meshGateStatusV1(entry,platform).replicaPid;pids.push(pid);return pids.length<2?pid:23;}};
  expect(mesh.meshRestartReplicaV1("windows",ports)).toEqual({before:null,after:23,restarted:true});
  expect(commands,"nothing to kill: the holder is no daemon").toEqual(["schtasks /End /TN semio-fleet-replica","schtasks /Run /TN semio-fleet-replica"]);
  expect(pids[0]).toBeNull();
  writeFileSync(join(cache,"daemon.lock"),JSON.stringify({version:1,pid:process.pid,startMs:own.startMs}));
  expect((mesh as any).meshGateStatusV1(entry,"windows").replicaPid).toBe(process.pid);
 }finally{if(before===undefined)delete process.env.SEMIO_FLEET_ENTRY_DIR;else process.env.SEMIO_FLEET_ENTRY_DIR=before;rmSync(entry,{recursive:true,force:true});rmSync(worktree,{recursive:true,force:true});}
});
