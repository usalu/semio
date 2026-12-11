import {afterEach,expect,setDefaultTimeout,test} from "bun:test";
setDefaultTimeout(120_000);
import {spawn,spawnSync,type ChildProcess} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {networkInterfaces,tmpdir} from "node:os";
import {basename,join} from "node:path";
import {meshAuthorizedKeysV1,meshBinaryV1,meshCallV1,meshEnsureKeysV1,meshFingerprintV1,meshGateVerdictV1,meshKnownHostsV1,meshNoticeV1,meshPlatformV1,meshPolicyV1,meshProvisionV1,meshReadStoreV1,meshRevokeV1,meshRotationV1,meshSchemaV1,meshServeReportV1} from "../🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const here=import.meta.dir,fixture=JSON.parse(readFileSync(join(here,"🧫️fixtures","🔣️.json"),"utf8")),scratch:string[]=[],children:ChildProcess[]=[];
afterEach(()=>{for(const child of children.splice(0))try{child.kill("SIGKILL");}catch{}for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-mesh-"));scratch.push(path);return path;};
const sleep=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1).validate(value).length===0;
const DAY=86_400_000;

test("the fixture is valid against the schema and the gate, the rotation, authorized_keys and known_hosts give its expectations",()=>{
 expect(validate("Fixture",fixture)).toBe(true);
 for(const row of fixture.gate)expect(meshGateVerdictV1(row.command)).toEqual(row.expected);
 for(const row of fixture.rotation)expect(meshRotationV1(row.createdMs,fixture.nowMs)).toBe(row.expected);
 const input={roster:fixture.roster,revocations:fixture.revocations,nowMs:fixture.nowMs,gateCommand:fixture.gateCommand,policy:meshPolicyV1};
 expect(meshAuthorizedKeysV1(input)).toBe(fixture.authorized);
 expect(meshKnownHostsV1(input)).toBe(fixture.known);
 for(const entry of fixture.roster)for(const key of [...entry.userKeys,...entry.hostKeys])expect(meshFingerprintV1(key.key)).toBe(key.fingerprint);
});

test("the python oracle plays the same fixture without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️oracle","🐍️.py")],{encoding:"utf8"});
 expect(run.stdout).toBe("");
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
 const notice=meshNoticeV1("gate.refused",{verb:"shell",peer:"g1-m02",reason:meshNoticeV1("reason.verb-refused")});
 expect(notice.en).toContain(meshNoticeV1("reason.verb-refused").en);
 expect(notice.de).toContain(meshNoticeV1("reason.verb-refused").de);
 expect(notice.de).not.toContain(meshNoticeV1("reason.verb-refused").en);
 expect(notice.params.reason).toBe("reason.verb-refused");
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
 meshProvisionV1({storeRoot:store,originId:"g1-one",directory:one,service:false,validate});
 meshProvisionV1({storeRoot:store,originId:"g1-two",directory:two,service:false,validate});
 const both=meshProvisionV1({storeRoot:store,originId:"g1-one",directory:one,service:false,validate});
 expect(both.roster.map(row=>row.originId)).toEqual(["g1-one","g1-two"]);
 expect(readFileSync(join(one,"known_hosts"),"utf8")).toContain("semio-mesh-g1-two ");
 meshRevokeV1(store,{kind:"origin",value:"g1-two",byOrigin:"g1-one",atMs:Date.now(),reason:"test"});
 expect(meshReadStoreV1(store,validate).revocations.entries.length).toBe(1);
 meshProvisionV1({storeRoot:store,originId:"g1-one",directory:one,service:false,validate});
 expect(readFileSync(join(one,"known_hosts"),"utf8")).not.toContain("g1-two");
 expect(readFileSync(join(one,"authorized_keys"),"utf8")).not.toContain("g1-two");
 expect(readFileSync(join(one,"authorized_keys"),"utf8")).toContain("command=");
});

const address=()=>Object.values(networkInterfaces()).flat().find(row=>row!==undefined&&row.family==="IPv4"&&!row.internal&&!row.address.startsWith("169.254."))?.address;

test("end to end over a real sshd: status answers, a shell and an unknown verb are refused with typed notices, a stopped agent is found and resumed, a stopped stranger is not",async()=>{
 const sshd=meshBinaryV1("sshd");
 if(sshd===undefined||meshPlatformV1()==="windows"||address()===undefined)return;
 const store=temporary(),directory=temporary(),port=30_000+Math.floor(Math.random()*20_000),policy={...meshPolicyV1,port};
 const provisioned=meshProvisionV1({storeRoot:store,originId:"g1-e2e",directory,service:false,validate,policy});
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
 expect(shell.answer.reason).toBe("verb-refused");
 expect(shell.answer.notice.de).toContain(meshNoticeV1("reason.verb-refused").de);
 const unknown=await call("rm",["-rf","/"]);
 expect(unknown.answer.reason).toBe("verb-unknown");
 const bad=await call("resume",["1;id"]);
 expect(bad.answer.reason).toBe("argument-invalid");
 const agentName=basename(process.execPath);
 expect(meshPolicyV1.agentNames).toContain(agentName);
 const paused=spawn(process.execPath,["-e","setTimeout(()=>{},300000)"],{stdio:"ignore"}),other=spawn("/bin/sleep",["300"],{stdio:"ignore"});children.push(paused,other);
 await sleep(200);
 paused.kill("SIGSTOP");other.kill("SIGSTOP");
 await sleep(200);
 const state=(pid:number)=>spawnSync("ps",["-o","stat=","-p",String(pid)],{encoding:"utf8"}).stdout.trim();
 for(let attempt=0;attempt<40&&!(state(paused.pid!).startsWith("T")&&state(other.pid!).startsWith("T"));attempt++)await sleep(50);
 const stopped=await call("stopped");
 if(stopped.answer?.result?.stopped?.find((row:{pid:number})=>row.pid===paused.pid)===undefined)throw Error(`agent ${paused.pid} (${state(paused.pid!)}) not in ${JSON.stringify(stopped).slice(0,1500)} / ps ${spawnSync("ps",["-o","pid=,stat=,comm=","-p",String(paused.pid)],{encoding:"utf8"}).stdout}`);
 expect(stopped.answer.result.stopped.find((row:{pid:number})=>row.pid===paused.pid)?.comm).toBe(agentName);
 expect(stopped.answer.result.stopped.find((row:{pid:number})=>row.pid===other.pid)?.comm).toBe("sleep");
 const resumed=await call("resume",[String(paused.pid),String(other.pid)]);
 expect(resumed.status).toBe(0);
 expect(resumed.answer.result).toEqual({resumed:[{pid:paused.pid,comm:agentName}],refused:[other.pid]});
 expect(state(paused.pid!)).not.toMatch(/^T/u);
 expect(state(other.pid!)).toMatch(/^T/u);
 const log=readFileSync(join(directory,"gate.jsonl"),"utf8").trimEnd().split("\n").map(line=>JSON.parse(line));
 expect(log.map(row=>row.ok)).toEqual([true,false,false,false,true,true]);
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
