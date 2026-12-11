import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const module="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars";
const mesh=await import(`${module}/🕸️mesh/🟨️.mjs`),heal=await import(`${module}/🚑️healer/🟨️.mjs`);
const scratch=mkdtempSync(join(tmpdir(),"mesh-fixture-")),DAY=86_400_000,now=1_796_900_000_000;
const key=name=>{spawnSync("/usr/bin/ssh-keygen",["-q","-t","ed25519","-N","","-C",name,"-f",join(scratch,name)]);const pub=readFileSync(join(scratch,`${name}.pub`),"utf8").trim().split(" ").slice(0,2).join(" ");const printed=spawnSync("/usr/bin/ssh-keygen",["-l","-f",join(scratch,`${name}.pub`)],{encoding:"utf8"}).stdout.split(" ")[1];if(printed!==mesh.meshFingerprintV1(pub))throw Error(`fingerprint differs for ${name}`);return pub;};
const row=(pub,createdMs,activeFromMs,retiresMs)=>({key:pub,fingerprint:mesh.meshFingerprintV1(pub),createdMs,activeFromMs,retiresMs});
const entry=(originId,platform,addresses,userKeys,hostKeys,wallMs)=>({version:1,originId,platform,user:"ueli",port:22977,addresses,macs:addresses.length?["aa:bb:cc:dd:ee:01"]:[],userKeys,hostKeys,sequence:3,wallMs});
const revokedKey=key("m05-user");
const roster=[
 entry("g1-server","macos",["192.168.178.70"],[row(key("server-user"),now-2*DAY,now-2*DAY,null)],[row(key("server-host"),now-2*DAY,now-2*DAY,null)],now-30_000),
 entry("g1-m02","macos",["192.168.178.80","10.0.0.2"],[row(key("m02-user-old"),now-40*DAY,now-40*DAY,now+DAY),row(key("m02-user-gone"),now-80*DAY,now-80*DAY,now-DAY),row(key("m02-user"),now-HOUR(),now-HOUR(),null)],[row(key("m02-host"),now-40*DAY,now-40*DAY,now+3*DAY),row(key("m02-host-next"),now-60_000,now+540_000,null)],now-60_000),
 entry("g1-m03","macos",["192.168.178.83"],[row(key("m03-user"),now-DAY,now-DAY,null)],[row(key("m03-host"),now-DAY,now-DAY,null)],now-60_000),
 entry("g1-m04","linux",["192.168.178.75"],[row(key("m04-user"),now-20*DAY,now-20*DAY,null)],[row(key("m04-host"),now-20*DAY,now-20*DAY,null)],now-15*DAY),
 entry("g1-m05","windows",[],[row(revokedKey,now-DAY,now-DAY,null),row(key("m05-user-next"),now-1000,now+60_000,null)],[row(key("m05-host"),now-DAY,now-DAY,null)],now-60_000),
];
function HOUR(){return 3_600_000;}
const revocations={version:1,entries:[{kind:"origin",value:"g1-m03",byOrigin:"g1-server",atMs:now-1000,reason:"machine retired"},{kind:"key",value:mesh.meshFingerprintV1(revokedKey),byOrigin:"g1-server",atMs:now-1000,reason:"key leaked"}]};
const gateCommand="/bin/sh \"/Users/ueli/Library/Application Support/semio/fleet/mesh/mesh.sh\" gate {peer}";
const gate=["status","  status  ","stopped","resume 123 456","resume","resume 0","resume abc","resume "+Array.from({length:65},(_,i)=>String(i+1)).join(" "),"restart-replica","restart-replica now","adopt "+"0".repeat(64),"adopt "+"G".repeat(64),"adopt","collect","reap","shell","shell rm -rf /","rm -rf /","toString","__proto__","constructor","status; id","status && id",""].map(command=>({command,expected:mesh.meshGateVerdictV1(command)}));
const rotation=[now,now-29*DAY,now-30*DAY+1,now-30*DAY,now-400*DAY].map(createdMs=>({createdMs,expected:mesh.meshRotationV1(createdMs,now)}));
const meshFixture={version:1,nowMs:now,self:"g1-server",gateCommand,gate,rotation,roster,revocations,authorized:mesh.meshAuthorizedKeysV1({roster,revocations,nowMs:now,gateCommand}),known:mesh.meshKnownHostsV1({roster,revocations,nowMs:now})};
writeFileSync(`${module}/🕸️mesh/🧪️tests/🧫️fixtures/🔣️.json`,`${JSON.stringify(meshFixture,null,1)}\n`);

const status=(over={})=>({version:1,platform:"macos",wallMs:now,uptimeSeconds:1000,load:1.5,diskFreeBytes:100*1073741824,bootVersion:14,replicaPid:42,stopped:[],zombies:[],...over});
const target=(origin,over={})=>({origin,attest:{ageMs:30_000,digest:"a".repeat(64)},newerCode:null,reachable:true,status:status(),macs:["aa:bb:cc:dd:ee:01"],...over});
const pinned="a".repeat(64),other="b".repeat(64);
const cases=[
 ["healthy peers need nothing",{targets:[target("g1-m02"),target("g1-m03")]}],
 ["a claude stopped for two minutes is resumed, a stopped vim and a fresh stop are left",{targets:[target("g1-m02",{status:status({stopped:[{pid:11,ppid:1,comm:"claude",stoppedForMs:120_000},{pid:12,ppid:1,comm:"vim",stoppedForMs:900_000},{pid:13,ppid:1,comm:"codex",stoppedForMs:5_000},{pid:14,ppid:1,comm:"codex",stoppedForMs:60_000}]})})]}],
 ["six zombies of one parent are reaped, four are not",{targets:[target("g1-m02",{status:status({zombies:Array.from({length:6},(_,i)=>({pid:100+i,ppid:77,comm:"bun"}))})}),target("g1-m03",{status:status({zombies:Array.from({length:4},(_,i)=>({pid:200+i,ppid:78,comm:"bun"}))})})]}],
 ["a replica silent for 21 minutes is restarted, one silent for 19 is not",{targets:[target("g1-m02",{attest:{ageMs:21*60_000,digest:pinned}}),target("g1-m03",{attest:{ageMs:19*60_000,digest:pinned}})]}],
 ["a peer without attestation is restarted",{targets:[target("g1-m02",{attest:null})]}],
 ["old code with an upgrade stuck for over an hour adopts, a fresh upgrade waits, an old daemon without digest adopts",{targets:[target("g1-m02",{attest:{ageMs:1000,digest:other},newerCode:{state:"recovering",ageMs:61*60_000}}),target("g1-m03",{attest:{ageMs:1000,digest:other},newerCode:{state:"recovering",ageMs:10*60_000}}),target("g1-m04",{attest:{ageMs:1000,digest:""}})]}],
 ["no pin, no adoption",{pinned:null,targets:[target("g1-m04",{attest:{ageMs:1000,digest:""}})]}],
 ["a disk below the floor is collected",{targets:[target("g1-m02",{status:status({diskFreeBytes:10*1073741824})})]}],
 ["an unreachable silent peer with a MAC is woken, a fresh one or one without MAC is not",{targets:[target("g1-m02",{reachable:false,status:null,attest:{ageMs:3_600_000,digest:pinned}}),target("g1-m03",{reachable:false,status:null}),target("g1-m04",{reachable:false,status:null,attest:null,macs:[]})]}],
 ["resume wins over restart on the same peer",{targets:[target("g1-m02",{attest:null,status:status({stopped:[{pid:11,ppid:1,comm:"claude",stoppedForMs:120_000}]})})]}],
 ["a cooled-down action is skipped for the next applicable one",{history:{"g1-m02|resume-agents":now-60_000},targets:[target("g1-m02",{attest:null,status:status({stopped:[{pid:11,ppid:1,comm:"claude",stoppedForMs:120_000}]})})]}],
 ["a cool-down that ran out allows the action again",{history:{"g1-m02|restart-replica":now-3_600_000},targets:[target("g1-m02",{attest:null})]}],
 ["the hourly budget caps the plan",{hourCount:11,targets:[target("g1-m02",{attest:null}),target("g1-m03",{attest:null})]}],
 ["an exhausted budget plans nothing",{hourCount:12,targets:[target("g1-m02",{attest:null})]}],
];
const plan=cases.map(([name,over])=>{const input={nowMs:now,pinned,hourCount:0,history:{},...over};return {name,...input,expected:heal.healPlanV1(input)};});
const lease=[[null,"g1-m01"],[{version:1,holder:"g1-m01",token:"0".repeat(32),action:"wake",untilMs:now+1},"g1-m01"],[{version:1,holder:"g1-m01",token:"0".repeat(32),action:"wake",untilMs:now+1},"g1-m02"],[{version:1,holder:"g1-m01",token:"0".repeat(32),action:"wake",untilMs:now},"g1-m02"]].map(([value,self])=>({lease:value,nowMs:now,self,expected:heal.healLeaseVerdictV1(value,now,self)}));
const healers=["g1-server",...Array.from({length:19},(_,i)=>`g1-m${String(i+1).padStart(2,"0")}`)];
const assign=[["g1-m02",healers,2],["g1-server",healers,2],["g1-m07",healers,3],["g1-m07",["g1-m07"],2],["g1-m07",["g1-m07","g1-m01"],2]].map(([peer,list,count])=>({target:peer,healers:list,count,expected:heal.healAssigneesV1(peer,list,count)}));
writeFileSync(`${module}/🚑️healer/🧪️tests/🧫️fixtures/🔣️.json`,`${JSON.stringify({version:1,plan,lease,assign},null,1)}\n`);
rmSync(scratch,{recursive:true,force:true});
console.log("mesh gate",gate.length,"rotation",rotation.length,"authorized lines",meshFixture.authorized.split("\n").length-1,"known lines",meshFixture.known.split("\n").length-1,"| heal plan",plan.length,"lease",lease.length,"assign",assign.length);
