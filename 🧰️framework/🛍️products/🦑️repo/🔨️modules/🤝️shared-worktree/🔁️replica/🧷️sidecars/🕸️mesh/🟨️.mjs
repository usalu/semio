/** 🕸️ The fleet SSH mesh: per-machine fleet keys, the roster and revocations in the replica store, a user-level sshd that only runs the fleet gate, and the client every healer uses to reach a peer. Node built-ins only, so the same file runs as the sidecar of the daemon, as the OS service of the mesh and as the forced command of the sshd (copied as `mesh.mjs` into the per-account mesh directory, outside every worktree). Rust twin of the pure rules: `🦀️.rs`; oracle: `🧪️tests/🐍️oracle/🐍️.py`.
 * @see ./🧬️schema/🔣️.json
 * @see https://man.openbsd.org/sshd#AUTHORIZED_KEYS_FILE_FORMAT
 * @see https://man.openbsd.org/sshd#SSH_KNOWN_HOSTS_FILE_FORMAT
 */
import {spawn,spawnSync} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {appendFileSync,closeSync,existsSync,fstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,renameSync,rmSync,statfsSync,writeFileSync,chmodSync,ftruncateSync,writeSync} from "node:fs";
import {homedir,loadavg,networkInterfaces,uptime,userInfo} from "node:os";
import {basename,dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

import meshSchemaDocument from "./🧬️schema/🔣️.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),schemaSpecifier="./🧬️schema/🔣️.json",copySpecifier="./mesh-schema.json";

/** 🧬️ The mesh schema this file was shipped with. */
export const meshSchemaV1=meshSchemaDocument;

/** 📐️ The mesh policy (`Policy` of the schema). */
export const meshPolicyV1=Object.freeze(meshSchemaV1.definitions.Policy.const);

const DAY=86_400_000;

/** 🗣️ A typed notice: the message key, its parameters and both texts with the parameters filled in; a parameter that is itself a notice is filled in its own language (its key is the parameter). */
export function meshNoticeV1(key,params={}){
 const row=meshSchemaV1.definitions.Messages.const[key];
 if(row===undefined)throw Error(`unknown mesh notice ${key}`);
 const fill=(text,language)=>text.replace(/\{([a-z]+)\}/gu,(whole,name)=>{const value=params[name];return value===undefined?whole:typeof value==="object"?value[language]:String(value);});
 return {key,params:Object.fromEntries(Object.entries(params).map(([name,value])=>[name,typeof value==="object"?value.key:String(value)])),en:fill(row.en,"en"),de:fill(row.de,"de")};
}

/** 🖥️ The platform word of the schema for a Node platform. */
export const meshPlatformV1=(platform=process.platform)=>platform==="darwin"?"macos":platform==="win32"?"windows":"linux";

/** #️⃣ The fingerprint of a public key as `ssh-keygen -l` prints it: `SHA256:` and the unpadded base64 of the sha256 of the key blob. */
export function meshFingerprintV1(publicKey){
 return `SHA256:${createHash("sha256").update(Buffer.from(publicKey.split(" ")[1],"base64")).digest("base64").replace(/=+$/u,"")}`;
}

/** 🚪️ The verdict of the gate on a command a peer sent (`SSH_ORIGINAL_COMMAND`): the verb and its arguments when the verb is one of the policy, allowed, and its arguments are of the declared kind; else the refusal reason (`empty`, `verb-unknown`, `verb-refused`, `argument-invalid`). A pure function shared with the Rust twin through the fixture. */
export function meshGateVerdictV1(command,policy=meshPolicyV1){
 const words=command.trim().split(/\s+/u).filter(word=>word!=="");
 if(words.length===0)return {ok:false,verb:null,reason:"empty"};
 const [verb,...args]=words,rule=Object.hasOwn(policy.verbs,verb)?policy.verbs[verb]:undefined;
 if(rule===undefined)return {ok:false,verb:null,reason:"verb-unknown"};
 if(!rule.enabled)return {ok:false,verb,reason:"verb-refused"};
 const fits=rule.arguments==="none"?args.length===0:rule.arguments==="pids"?args.length>=1&&args.length<=64&&args.every(arg=>/^[1-9][0-9]{0,9}$/u.test(arg)):rule.arguments==="digest"?args.length===1&&/^[0-9a-f]{64}$/u.test(args[0]):true;
 return fits?{ok:true,verb,args}:{ok:false,verb,reason:"argument-invalid"};
}

/** 🔄️ Whether a key created at `createdMs` is due for rotation at `nowMs`. */
export const meshRotationV1=(createdMs,nowMs,policy=meshPolicyV1)=>nowMs-createdMs>=policy.rotateDays*DAY?"rotate":"keep";

const revokedSets=revocations=>({origins:new Set(revocations.entries.filter(row=>row.kind==="origin").map(row=>row.value)),keys:new Set(revocations.entries.filter(row=>row.kind==="key").map(row=>row.value))});

/** 📇️ The roster entries a machine uses at `nowMs`: refreshed within `rosterStaleDays`, origin not revoked, sorted by origin, each with only its keys that are not retired and not revoked (user keys only once active, host keys also before, so a peer knows a next host key before the sshd presents it). */
export function meshUsableRosterV1(roster,revocations,nowMs,policy=meshPolicyV1){
 const revoked=revokedSets(revocations),live=key=>!revoked.keys.has(key.fingerprint)&&(key.retiresMs===null||key.retiresMs>nowMs);
 return roster.filter(entry=>!revoked.origins.has(entry.originId)&&nowMs-entry.wallMs<=policy.rosterStaleDays*DAY).map(entry=>({...entry,userKeys:entry.userKeys.filter(key=>live(key)&&key.activeFromMs<=nowMs),hostKeys:entry.hostKeys.filter(live)})).sort((left,right)=>left.originId<right.originId?-1:left.originId>right.originId?1:0);
}

const quoteOption=text=>text.replace(/\\/gu,"\\\\").replace(/"/gu,"\\\"");

/** 🔐️ The `authorized_keys` text of a machine: one line per usable user key of every roster entry (itself included, so a machine can check its own mesh), each restricted (`restrict`: no pty, no forwarding), pinned to the peer's addresses (`from=`) and forced to the gate (`command=`, `{peer}` of `gateCommand` replaced by the peer's origin). A pure function shared with the Rust twin through the fixture. */
export function meshAuthorizedKeysV1(input){
 const lines=[];
 for(const entry of meshUsableRosterV1(input.roster,input.revocations,input.nowMs,input.policy))for(const key of entry.userKeys){
  const from=entry.addresses.length===0?"":`,from="${entry.addresses.join(",")}"`;
  lines.push(`restrict${from},command="${quoteOption(input.gateCommand.replaceAll("{peer}",entry.originId))}" ${key.key} semio-mesh:${entry.originId}`);
 }
 return lines.length===0?"":`${lines.join("\n")}\n`;
}

/** 🗝️ The `known_hosts` text of a machine: one line per usable host key of every roster entry under the alias `semio-mesh-<origin>` (the client connects with `HostKeyAlias`, so a changed address never breaks trust). A pure function shared with the Rust twin through the fixture. */
export function meshKnownHostsV1(input){
 const lines=[];
 for(const entry of meshUsableRosterV1(input.roster,input.revocations,input.nowMs,input.policy))for(const key of entry.hostKeys)lines.push(`semio-mesh-${entry.originId} ${key.key}`);
 return lines.length===0?"":`${lines.join("\n")}\n`;
}

/** 🏷️ The host key the sshd presents at `nowMs`: the newest active, not retired one. */
export function meshActiveHostKeyV1(keys,nowMs){
 return keys.filter(key=>key.activeFromMs<=nowMs&&(key.retiresMs===null||key.retiresMs>nowMs)).sort((left,right)=>right.activeFromMs-left.activeFromMs)[0];
}

/** 📂️ The per-account mesh directory: outside every worktree and every folder that asks for consent. `SEMIO_FLEET_MESH_DIR` overrides it (tests). */
export function meshDirectoryV1(environment=process.env,platform=meshPlatformV1()){
 return environment.SEMIO_FLEET_MESH_DIR??join(environment.HOME??environment.USERPROFILE??homedir(),...meshPolicyV1.directory[platform].split(/[\\/]/u));
}

/** 🥾️ The directory of the installed boot program (see `entryDirectoryV1` of `🔁️replica/🥾️entry`). */
export function meshEntryDirectoryV1(environment=process.env,platform=meshPlatformV1()){
 if(environment.SEMIO_FLEET_ENTRY_DIR)return environment.SEMIO_FLEET_ENTRY_DIR;
 const home=environment.HOME??environment.USERPROFILE??homedir();
 return platform==="macos"?join(home,"Library","Application Support","semio","fleet","entry"):platform==="windows"?join(environment.LOCALAPPDATA??join(home,"AppData","Local"),"semio","fleet","entry"):join(environment.XDG_DATA_HOME??join(home,".local","share"),"semio","fleet","entry");
}

/** 🔎️ The first existing binary of a kind (`sshd`, `ssh`, `keygen`) for the platform, else `undefined`. */
export const meshBinaryV1=(kind,platform=meshPlatformV1())=>meshPolicyV1.binaries[kind][platform].find(file=>existsSync(file));

const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
const writeAtomic=(file,text,mode)=>{
 mkdirSync(dirname(file),{recursive:true});
 const temporary=`${file}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;
 try{writeFileSync(temporary,text,mode===undefined?undefined:{mode});renameSync(temporary,file);}catch(error){rmSync(temporary,{force:true});throw error;}
};
const writeIfChanged=(file,text,mode)=>{let current;try{current=readFileSync(file,"utf8");}catch{}if(current===text)return false;writeAtomic(file,text,mode);return true;};
const say=notice=>{process.stdout.write(`${new Date().toISOString()} ${notice.en} / ${notice.de}\n`);};

/** 🗂️ The store paths of the mesh below `<store>/v1/fleet/mesh`. */
export function meshStorePathsV1(storeRoot){
 const root=join(storeRoot,"v1","fleet","mesh");
 return {root,roster:join(root,"roster"),revoked:join(root,"revoked.json"),entry:origin=>join(root,"roster",`${origin}.json`),state:origin=>join(storeRoot,"v1","origins",origin,"mesh.json")};
}

/** 📖️ Reads the roster and the revocations of the store; rows `validate` refuses are skipped. */
export function meshReadStoreV1(storeRoot,validate=()=>true){
 const paths=meshStorePathsV1(storeRoot),roster=[];
 let names=[];try{names=readdirSync(paths.roster).filter(name=>name.endsWith(".json"));}catch{}
 for(const name of names){const entry=readJson(join(paths.roster,name));if(entry!==undefined&&validate("RosterEntry",entry)&&`${entry.originId}.json`===name)roster.push(entry);}
 const revoked=readJson(paths.revoked),revocations=revoked!==undefined&&validate("Revocations",revoked)?revoked:{version:1,entries:[]};
 return {roster,revocations};
}

/** ⛔️ Adds a revocation to the store (read, append, write, read back until it holds, bounded). */
export function meshRevokeV1(storeRoot,row){
 const file=meshStorePathsV1(storeRoot).revoked;
 for(let attempt=0;attempt<5;attempt++){
  const current=readJson(file)??{version:1,entries:[]};
  if(current.entries.some(entry=>entry.kind===row.kind&&entry.value===row.value))return meshNoticeV1("mesh.revoked",{kind:row.kind,value:row.value,by:row.byOrigin,reason:row.reason});
  writeAtomic(file,`${JSON.stringify({version:1,entries:[...current.entries,row].slice(-512)})}\n`);
  if((readJson(file)?.entries??[]).some(entry=>entry.kind===row.kind&&entry.value===row.value))return meshNoticeV1("mesh.revoked",{kind:row.kind,value:row.value,by:row.byOrigin,reason:row.reason});
 }
 throw Error("revocation did not hold / Widerruf hielt nicht");
}

const keygen=(file,comment,platform)=>{
 const binary=meshBinaryV1("keygen",platform);
 if(binary===undefined)throw Error("ssh-keygen missing / ssh-keygen fehlt");
 rmSync(file,{force:true});rmSync(`${file}.pub`,{force:true});
 const run=spawnSync(binary,["-q","-t","ed25519","-N","","-C",comment,"-f",file],{encoding:"utf8",windowsHide:true});
 if(run.status!==0)throw Error(`ssh-keygen: ${run.stderr||run.status}`);
 return readFileSync(`${file}.pub`,"utf8").trim().split(" ").slice(0,2).join(" ");
};

/** 🔑️ Keeps the local keys of one kind (`user`, `host`) current in `<mesh>/keys.json`: makes the first, rotates the newest when due or revoked (the previous one retires after `overlapDays`; a next host key activates after `hostActivationMilliseconds`), drops retired ones and their files. Returns the keys and the notices of what changed. */
export function meshEnsureKeysV1(directory,origin,kind,nowMs,revokedKeys,platform=meshPlatformV1(),policy=meshPolicyV1){
 const state=readJson(join(directory,"keys.json"))??{version:1,user:[],host:[]},notices=[];
 let keys=state[kind].filter(key=>existsSync(join(directory,key.file)));
 const newest=keys.slice().sort((left,right)=>right.createdMs-left.createdMs)[0];
 const revoked=newest!==undefined&&revokedKeys.has(newest.fingerprint);
 if(newest===undefined||revoked||meshRotationV1(newest.createdMs,nowMs,policy)==="rotate"){
  if(revoked)notices.push(meshNoticeV1("mesh.key-revoked",{fingerprint:newest.fingerprint,origin}));
  const file=`${kind}-${nowMs}`,key=keygen(join(directory,file),`semio-mesh:${origin}:${kind}:${nowMs}`,platform);
  const activeFromMs=kind==="host"&&newest!==undefined&&!revoked?nowMs+policy.hostActivationMilliseconds:nowMs,until=revoked?nowMs:activeFromMs+policy.overlapDays*DAY;
  keys=keys.map(row=>row.retiresMs===null?{...row,retiresMs:until}:row);
  keys.push({file,key,fingerprint:meshFingerprintV1(key),createdMs:nowMs,activeFromMs,retiresMs:null});
  if(newest!==undefined)notices.push(meshNoticeV1("mesh.key-rotated",{kind,origin,fingerprint:meshFingerprintV1(key),until:new Date(until).toISOString()}));
 }
 for(const key of keys.filter(row=>row.retiresMs!==null&&row.retiresMs<=nowMs)){rmSync(join(directory,key.file),{force:true});rmSync(join(directory,`${key.file}.pub`),{force:true});}
 keys=keys.filter(row=>row.retiresMs===null||row.retiresMs>nowMs);
 writeAtomic(join(directory,"keys.json"),`${JSON.stringify({...state,[kind]:keys})}\n`);
 return {keys,notices};
}

const ipv4=()=>Object.values(networkInterfaces()).flat().filter(row=>row!==undefined&&row.family==="IPv4"&&!row.internal&&!row.address.startsWith("169.254."));
const shellQuote=text=>`"${text.replace(/(["\\$`])/gu,"\\$1")}"`;

/** 🧾️ The gate command of the forced `command=` option: the launch script of the mesh directory with the verb `gate` and the placeholder `{peer}`. */
export function meshGateCommandV1(directory,platform=meshPlatformV1()){
 return platform==="windows"?`${shellQuote(join(directory,"mesh.cmd"))} gate {peer}`:`/bin/sh ${shellQuote(join(directory,"mesh.sh"))} gate {peer}`;
}

/** 📜️ The launch scripts of the mesh directory: they find a runtime (the recorded one, a cached bun, bun or node on the PATH) and run `mesh.mjs` with the given verb. */
export function meshLaunchScriptsV1(){
 return {
  "mesh.sh":`#!/bin/sh\ndir=$(cd "$(dirname "$0")" && pwd)\nPATH="$HOME/.local/bin:$HOME/.bun/bin:/usr/local/bin:/opt/homebrew/bin:$PATH"\nexport PATH\nif [ "$1" = serve ]; then exec >>"$dir/service.log" 2>&1; fi\nrecorded=$(cat "$dir/runtime" 2>/dev/null)\nif [ -n "$recorded" ] && [ -x "$recorded" ]; then exec "$recorded" "$dir/mesh.mjs" "$@"; fi\nfor candidate in $(ls -td "$HOME/Library/Caches/semio/runtimes/bun"/*/bun "\${XDG_CACHE_HOME:-$HOME/.cache}/semio/runtimes/bun"/*/bun 2>/dev/null) "$(command -v bun)" "$(command -v node)"; do\n  if [ -n "$candidate" ] && [ -x "$candidate" ]; then exec "$candidate" "$dir/mesh.mjs" "$@"; fi\ndone\necho '{"ok":false,"notice":{"key":"mesh.runtime-missing","en":"no runtime for the mesh","de":"keine Laufzeit für das Netz"}}'\nexit 127\n`,
  "mesh.cmd":`@echo off\r\nset "dir=%~dp0"\r\nset /p runtime=<"%dir%runtime"\r\nif /i "%~1"=="serve" goto serve\r\n"%runtime%" "%dir%mesh.mjs" %*\r\nexit /b\r\n:serve\r\n"%runtime%" "%dir%mesh.mjs" %* >>"%dir%service.log" 2>&1\r\n`,
 };
}

/** 📄️ The sshd configuration of the mesh: the policy port on every IPv4 address, the active host key, the generated `authorized_keys`, keys only, no PAM, no forwarding, no tty, the account alone. */
export function meshSshdConfigV1(input){
 const q=text=>`"${text}"`;
 return [`Port ${input.port}`,"ListenAddress 0.0.0.0",`HostKey ${q(input.hostKey)}`,`PidFile ${q(input.pidFile)}`,`AuthorizedKeysFile ${q(input.authorizedKeys)}`,"PubkeyAuthentication yes","PasswordAuthentication no","KbdInteractiveAuthentication no","PermitRootLogin no","PermitEmptyPasswords no",...input.platform==="windows"?[]:["UsePAM no"],"StrictModes no",`AllowUsers ${input.user}`,"AllowTcpForwarding no","AllowAgentForwarding no","AllowStreamLocalForwarding no","X11Forwarding no","PermitTTY no","PermitTunnel no","GatewayPorts no","PermitUserEnvironment no","LoginGraceTime 20","MaxStartups 40:50:80","ClientAliveInterval 30","ClientAliveCountMax 4","LogLevel INFO",""].join("\n");
}

/** 🛠️ The service definition of the mesh per platform: a launchd agent (macOS), a systemd user unit (Linux) or a logon task (Windows) that runs `mesh.sh serve` / `mesh.cmd serve` and restarts it. */
export function meshServiceDefinitionV1(directory,platform=meshPlatformV1(),home=homedir()){
 const label=meshPolicyV1.service[platform],x=text=>text.replace(/&/gu,"&amp;").replace(/</gu,"&lt;");
 if(platform==="macos")return {file:join(home,"Library","LaunchAgents",`${label}.plist`),text:`<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n<plist version="1.0">\n<dict>\n <key>Label</key><string>${label}</string>\n <key>ProgramArguments</key><array><string>/bin/sh</string><string>${x(join(directory,"mesh.sh"))}</string><string>serve</string></array>\n <key>RunAtLoad</key><true/>\n <key>KeepAlive</key><true/>\n <key>ThrottleInterval</key><integer>10</integer>\n <key>ProcessType</key><string>Background</string>\n <key>StandardOutPath</key><string>${x(join(directory,"service.log"))}</string>\n <key>StandardErrorPath</key><string>${x(join(directory,"service.log"))}</string>\n</dict>\n</plist>\n`};
 if(platform==="linux")return {file:join(process.env.XDG_CONFIG_HOME??join(home,".config"),"systemd","user",label),text:`[Unit]\nDescription=semio fleet mesh (user-level sshd with the fleet gate)\n\n[Service]\nExecStart=/bin/sh "${join(directory,"mesh.sh")}" serve\nRestart=always\nRestartSec=10\n\n[Install]\nWantedBy=default.target\n`};
 return {file:join(directory,"service.task"),text:`"${join(directory,"mesh.cmd")}" serve\r\n`};
}

const run=(command,args,timeout=30_000)=>spawnSync(command,args,{encoding:"utf8",timeout,windowsHide:true});

/** 🩺️ The state of the mesh service of this account: `running`, `installed` (defined, not running), `missing` or `unsupported`. */
export function meshServiceStateV1(platform=meshPlatformV1()){
 const label=meshPolicyV1.service[platform];
 if(platform==="macos"){const out=run("launchctl",["print",`gui/${userInfo().uid}/${label}`]);return out.status!==0?"missing":/\bstate = running\b/u.test(out.stdout)?"running":"installed";}
 if(platform==="linux"){const out=run("systemctl",["--user","is-active",label]);if(out.error!==undefined)return "unsupported";return out.stdout.trim()==="active"?"running":run("systemctl",["--user","cat",label]).status===0?"installed":"missing";}
 const out=run("schtasks",["/Query","/TN",label,"/FO","CSV","/NH"]);return out.status!==0?"missing":/Running/u.test(out.stdout)?"running":"installed";
}

/** 📥️ Installs (or refreshes) the mesh service when its definition changed or it does not run; returns the notice. */
export function meshInstallServiceV1(directory,platform=meshPlatformV1()){
 const label=meshPolicyV1.service[platform],definition=meshServiceDefinitionV1(directory,platform),changed=writeIfChanged(definition.file,definition.text),state=meshServiceStateV1(platform);
 if(!changed&&state==="running")return undefined;
 try{
  if(platform==="macos"){const domain=`gui/${userInfo().uid}`;run("launchctl",["bootout",`${domain}/${label}`]);const out=run("launchctl",["bootstrap",domain,definition.file]);if(out.status!==0&&meshServiceStateV1(platform)!=="running")throw Error(out.stderr.trim()||`launchctl ${out.status}`);}
  else if(platform==="linux"){run("systemctl",["--user","daemon-reload"]);const out=run("systemctl",["--user","enable","--now",label]);if(out.status!==0)throw Error(out.stderr.trim()||`systemctl ${out.status}`);if(changed)run("systemctl",["--user","restart",label]);}
  else{const out=run("schtasks",["/Create","/F","/TN",label,"/SC","ONLOGON","/RL","LIMITED","/TR",definition.text.trim()]);if(out.status!==0)throw Error(out.stderr.trim()||`schtasks ${out.status}`);run("schtasks",["/End","/TN",label]);run("schtasks",["/Run","/TN",label]);}
  return meshNoticeV1("mesh.service-installed",{service:label});
 }catch(error){return meshNoticeV1("mesh.service-failed",{service:label,error:String(error.message??error).slice(0,200)});}
}

/** 🧭️ One provisioning round of the mesh on this machine (the sidecar runs it every `provisionMilliseconds`): keys (made, rotated, revoked keys replaced), the own roster entry (sequence grows with every change, refreshed at least every ten rounds), `authorized_keys`, `known_hosts`, the sshd configuration, the copy of this runtime and the launch scripts in the mesh directory, and the OS service. Returns what it did. */
export function meshProvisionV1(input){
 const platform=input.platform??meshPlatformV1(),nowMs=input.nowMs??Date.now(),policy=input.policy??meshPolicyV1,directory=input.directory??meshDirectoryV1(),paths=meshStorePathsV1(input.storeRoot),notices=[];
 mkdirSync(directory,{recursive:true});
 const sshd=meshBinaryV1("sshd",platform);
 const before=meshReadStoreV1(input.storeRoot,input.validate),revokedKeys=new Set(before.revocations.entries.filter(row=>row.kind==="key").map(row=>row.value));
 const user=meshEnsureKeysV1(directory,input.originId,"user",nowMs,revokedKeys,platform,policy),host=meshEnsureKeysV1(directory,input.originId,"host",nowMs,revokedKeys,platform,policy);
 notices.push(...user.notices,...host.notices);
 const strip=key=>({key:key.key,fingerprint:key.fingerprint,createdMs:key.createdMs,activeFromMs:key.activeFromMs,retiresMs:key.retiresMs});
 const interfaces=ipv4(),body={version:1,originId:input.originId,platform,user:userInfo().username,port:policy.port,addresses:[...new Set(interfaces.map(row=>row.address))].slice(0,8),macs:[...new Set(interfaces.map(row=>row.mac).filter(mac=>/^[0-9a-f]{2}(:[0-9a-f]{2}){5}$/u.test(mac)&&mac!=="00:00:00:00:00:00"))].slice(0,8),userKeys:user.keys.map(strip),hostKeys:host.keys.map(strip)};
 const previous=readJson(paths.entry(input.originId)),same=previous!==undefined&&JSON.stringify({...previous,sequence:0,wallMs:0})===JSON.stringify({...body,sequence:0,wallMs:0});
 if(!same||nowMs-previous.wallMs>=policy.provisionMilliseconds*10)writeAtomic(paths.entry(input.originId),`${JSON.stringify({...body,sequence:same?previous.sequence:(previous?.sequence??0)+1,wallMs:nowMs})}\n`);
 const after=meshReadStoreV1(input.storeRoot,input.validate),gateCommand=meshGateCommandV1(directory,platform);
 const authorized=meshAuthorizedKeysV1({roster:after.roster,revocations:after.revocations,nowMs,gateCommand,policy}),known=meshKnownHostsV1({roster:after.roster,revocations:after.revocations,nowMs,policy});
 writeIfChanged(join(directory,"authorized_keys"),authorized,0o600);writeIfChanged(join(directory,"known_hosts"),known,0o600);
 for(const [name,text] of Object.entries(meshLaunchScriptsV1()))writeIfChanged(join(directory,name),text,0o755);
 writeIfChanged(join(directory,"mesh.mjs"),readFileSync(fileURLToPath(import.meta.url),"utf8").replace(`"${schemaSpecifier}"`,`"${copySpecifier}"`));writeIfChanged(join(directory,"mesh-schema.json"),`${JSON.stringify(meshSchemaV1,null,1)}\n`);
 writeIfChanged(join(directory,"runtime"),process.execPath);
 writeIfChanged(join(directory,"origin.json"),`${JSON.stringify({version:1,originId:input.originId,storeRoot:input.storeRoot,worktree:input.worktree??null})}\n`);
 for(const key of user.keys)try{chmodSync(join(directory,key.file),0o600);}catch{}
 const active=meshActiveHostKeyV1(host.keys,nowMs);
 writeIfChanged(join(directory,"sshd_config"),meshSshdConfigV1({port:policy.port,hostKey:join(directory,active.file),pidFile:join(directory,"sshd.pid"),authorizedKeys:join(directory,"authorized_keys"),user:userInfo().username,platform}));
 let service="unsupported";
 if(sshd===undefined)notices.push(meshNoticeV1("mesh.sshd-missing",{platform,candidates:policy.binaries.sshd[platform].join(", ")}));
 else if(input.service!==false){const notice=meshInstallServiceV1(directory,platform);if(notice!==undefined)notices.push(notice);service=meshServiceStateV1(platform);}
 const accepted=authorized===""?0:authorized.trimEnd().split("\n").length,knownCount=known===""?0:known.trimEnd().split("\n").length;
 return {service,accepted,known:knownCount,notices,roster:after.roster,revocations:after.revocations,directory};
}

/** 🔌️ The client of the mesh: runs one gate verb on a peer with the local fleet keys, the fleet `known_hosts` (strict) and the peer's alias, trying each address of its roster entry; `stdin` is streamed to the gate (adopt). Resolves to the exit status, the parsed JSON answer and the error text. */
export function meshCallV1(input){
 const platform=meshPlatformV1(),directory=input.directory??meshDirectoryV1(),ssh=meshBinaryV1("ssh",platform),policy=input.policy??meshPolicyV1;
 if(ssh===undefined)return Promise.resolve({status:127,answer:undefined,error:"ssh missing / ssh fehlt"});
 const keys=(readJson(join(directory,"keys.json"))?.user??[]).slice().sort((left,right)=>right.createdMs-left.createdMs).map(key=>join(directory,key.file));
 const attempt=address=>new Promise(done=>{
  const args=["-F",platform==="windows"?"NUL":"/dev/null",...keys.flatMap(key=>["-i",key]),"-p",String(input.peer.port),"-l",input.peer.user,"-o",`HostKeyAlias=semio-mesh-${input.peer.originId}`,"-o",`UserKnownHostsFile="${join(directory,"known_hosts")}"`,"-o",`GlobalKnownHostsFile=${platform==="windows"?"NUL":"/dev/null"}`,"-o","StrictHostKeyChecking=yes","-o","BatchMode=yes","-o","IdentitiesOnly=yes","-o",`ConnectTimeout=${policy.connectTimeoutSeconds}`,"-o","ServerAliveInterval=15","-o","ServerAliveCountMax=4","-o","LogLevel=ERROR",address,input.verb,...input.args??[]];
  const child=spawn(ssh,args,{stdio:[input.stdin===undefined?"ignore":"pipe","pipe","pipe"],windowsHide:true}),out=[],err=[];
  const timer=setTimeout(()=>{child.kill("SIGKILL");},(input.timeoutSeconds??policy.commandTimeoutSeconds)*1000);
  child.stdout.on("data",chunk=>{out.push(chunk);});child.stderr.on("data",chunk=>{err.push(chunk);});
  if(input.stdin!==undefined){child.stdin.on("error",()=>{});input.stdin(child.stdin);}
  child.on("error",error=>{clearTimeout(timer);done({status:127,answer:undefined,error:error.message});});
  child.on("close",status=>{clearTimeout(timer);const text=Buffer.concat(out).toString("utf8").trim();let answer;try{answer=JSON.parse(text.split("\n").at(-1)??"");}catch{}done({status:status??255,answer,error:Buffer.concat(err).toString("utf8").trim().slice(0,300)});});
 });
 return (async()=>{let last={status:255,answer:undefined,error:"no address / keine Adresse"};for(const address of input.peer.addresses){last=await attempt(address);if(last.status!==255)return last;}return last;})();
}

const psRows=platform=>{
 if(platform==="windows")return [];
 const out=run("ps",platform==="macos"?["-axo","pid=,ppid=,stat=,comm="]:["-eo","pid=,ppid=,stat=,comm="]);
 return out.stdout.split("\n").map(line=>line.trim().match(/^(\d+)\s+(\d+)\s+(\S+)\s+(.+)$/u)).filter(Boolean).map(match=>({pid:Number(match[1]),ppid:Number(match[2]),stat:match[3],comm:basename(match[4]).slice(0,128)}));
};
const agentLike=(comm,names)=>names.includes(comm);

/** ⏸️ The stopped (`T`) processes of this machine with how long each has been seen stopped (tracked in `<mesh>/stopped-seen.json`, keyed by pid and name) and the zombie (`Z`) processes. */
export function meshProcessCensusV1(directory,nowMs=Date.now(),platform=meshPlatformV1()){
 const rows=psRows(platform),seenFile=join(directory,"stopped-seen.json"),seen=readJson(seenFile)??{},next={};
 const stopped=rows.filter(row=>row.stat.startsWith("T")&&row.pid!==process.pid).map(row=>{const key=`${row.pid}:${row.comm}`;next[key]=seen[key]??nowMs;return {pid:row.pid,ppid:row.ppid,comm:row.comm,stoppedForMs:nowMs-next[key]};});
 try{writeAtomic(seenFile,JSON.stringify(next));}catch{}
 return {stopped,zombies:rows.filter(row=>row.stat.startsWith("Z")).map(row=>({pid:row.pid,ppid:row.ppid,comm:row.comm}))};
}

const entryManifest=platform=>readJson(join(meshEntryDirectoryV1(process.env,platform),"entry.json"));
const replicaPid=platform=>{
 if(platform==="macos"){const out=run("launchctl",["print",`gui/${userInfo().uid}/${meshPolicyV1.replica.macos}`]);const match=out.stdout.match(/\bpid = (\d+)/u);return match===null?null:Number(match[1]);}
 const worktree=entryManifest(platform)?.worktree,lock=worktree===undefined?undefined:readJson(join(worktree,".cache","f","daemon.lock"));
 return Number.isInteger(lock?.pid)?lock.pid:null;
};

/** 📊️ The answer of the gate verb `status`. */
export function meshGateStatusV1(directory,platform=meshPlatformV1(),nowMs=Date.now()){
 let diskFreeBytes=null;try{const stats=statfsSync(homedir());diskFreeBytes=Number(stats.bavail)*Number(stats.bsize);}catch{}
 return {version:1,platform,wallMs:nowMs,uptimeSeconds:Math.floor(uptime()),load:Math.round(loadavg()[0]*100)/100,diskFreeBytes,bootVersion:entryManifest(platform)?.bootVersion??null,replicaPid:replicaPid(platform),...meshProcessCensusV1(directory,nowMs,platform)};
}

const sleep=milliseconds=>new Promise(done=>{setTimeout(done,milliseconds);});

/** ▶️ Resumes the named processes that are stopped and look like agents (`agentNames`, exact names); others are listed as refused. */
export function meshResumeV1(directory,pids,platform=meshPlatformV1(),policy=meshPolicyV1){
 const census=meshProcessCensusV1(directory,Date.now(),platform),resumed=[],refused=[];
 for(const pid of pids.map(Number)){const row=census.stopped.find(item=>item.pid===pid);if(row===undefined||!agentLike(row.comm,policy.agentNames)){refused.push(pid);continue;}try{process.kill(pid,"SIGCONT");resumed.push({pid,comm:row.comm});}catch{refused.push(pid);}}
 return {resumed,refused};
}

/** 🧟️ Reaps zombies: SIGCHLD to every parent of at least `reapMinimum` zombies; a parent of the reapable kind (`reapParentNames`) that still holds them after two seconds is ended (SIGTERM). */
export async function meshReapV1(directory,platform=meshPlatformV1(),policy=meshPolicyV1){
 const parents=counts=>Object.entries(counts).filter(([,count])=>count>=policy.reapMinimum).map(([pid])=>Number(pid));
 const count=()=>meshProcessCensusV1(directory,Date.now(),platform).zombies.reduce((sum,row)=>({...sum,[row.ppid]:(sum[row.ppid]??0)+1}),{});
 const first=parents(count()),signalled=[],ended=[];
 for(const pid of first)if(pid>1)try{process.kill(pid,"SIGCHLD");signalled.push(pid);}catch{}
 await sleep(2000);
 const rows=psRows(platform);
 for(const pid of parents(count()))if(pid>1&&signalled.includes(pid)){const parent=rows.find(row=>row.pid===pid);if(parent!==undefined&&agentLike(parent.comm,policy.reapParentNames))try{process.kill(pid,"SIGTERM");ended.push({pid,comm:parent.comm});}catch{}}
 return {signalled,ended};
}

/** 🔁️ Restarts the replica service of this account: `launchctl kickstart -k` (macOS), the end of the daemon process for systemd to start again (Linux), end and run of the logon task (Windows). */
export function meshRestartReplicaV1(platform=meshPlatformV1()){
 const before=replicaPid(platform);
 if(platform==="macos"){const out=run("launchctl",["kickstart","-k",`gui/${userInfo().uid}/${meshPolicyV1.replica.macos}`]);if(out.status!==0)throw Error(out.stderr.trim()||`launchctl ${out.status}`);}
 else if(platform==="linux"){if(before===null)throw Error("no replica daemon pid / keine Replika-Daemon-PID");process.kill(before,"SIGTERM");}
 else{run("schtasks",["/End","/TN",meshPolicyV1.replica.windows]);const out=run("schtasks",["/Run","/TN",meshPolicyV1.replica.windows]);if(out.status!==0)throw Error(out.stderr.trim()||`schtasks ${out.status}`);}
 return {before,after:replicaPid(platform)};
}

/** 📦️ The adopt stream of a sealed code snapshot directory (`sealed.json` and `files/...`): per file one header line `F <bytes> <sha256> <base64url path>` and the bytes, then `E <digest>`. */
export function* meshAdoptStreamV1(directory){
 const sealed=JSON.parse(readFileSync(join(directory,"sealed.json"),"utf8"));
 const frame=(path,data)=>[Buffer.from(`F ${data.length} ${createHash("sha256").update(data).digest("hex")} ${Buffer.from(path).toString("base64url")}\n`),data];
 yield* frame("sealed.json",readFileSync(join(directory,"sealed.json")));
 for(const file of sealed.files)yield* frame(`files/${file.path}`,readFileSync(join(directory,"files",...file.path.split("/"))));
 yield Buffer.from(`E ${sealed.digest}\n`);
}

/** 📥️ Unpacks an adopt stream into `<entry>/code/<digest>` (a temporary folder renamed when every file matched its header and the `sealed.json` manifest), installs the boot program it carries and restarts the replica service, so the boot loop finds the complete sealed code next to the worktree. */
export async function meshAdoptV1(digest,stream,platform=meshPlatformV1()){
 const chunks=[];for await(const chunk of stream)chunks.push(chunk);
 const data=Buffer.concat(chunks),entry=meshEntryDirectoryV1(process.env,platform),target=join(entry,"code",digest),temporary=join(entry,"code",`.adopt-${process.pid}-${randomBytes(4).toString("hex")}`);
 let offset=0,end=false,count=0;
 try{
  while(offset<data.length){
   const newline=data.indexOf(10,offset),line=data.subarray(offset,newline).toString("utf8");offset=newline+1;
   if(line===`E ${digest}`){end=true;break;}
   const match=line.match(/^F (\d+) ([0-9a-f]{64}) ([A-Za-z0-9_-]+)$/u);
   if(match===null)throw Error(`bad frame / fehlerhafter Rahmen: ${line.slice(0,80)}`);
   const path=Buffer.from(match[3],"base64url").toString("utf8"),bytes=data.subarray(offset,offset+Number(match[1]));offset+=Number(match[1]);
   if(path.split("/").some(part=>part===".."||part==="")||createHash("sha256").update(bytes).digest("hex")!==match[2])throw Error(`file refused / Datei abgelehnt: ${path}`);
   const file=join(temporary,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,bytes);count++;
  }
  if(!end)throw Error("stream ended early / Strom endete vorzeitig");
  const sealed=JSON.parse(readFileSync(join(temporary,"sealed.json"),"utf8"));
  if(sealed.digest!==digest)throw Error("digest differs / Digest weicht ab");
  for(const file of sealed.files){const bytes=readFileSync(join(temporary,"files",...file.path.split("/")));if(createHash("sha256").update(bytes).digest("hex")!==file.sha256)throw Error(`manifest differs / Manifest weicht ab: ${file.path}`);}
  rmSync(target,{recursive:true,force:true});renameSync(temporary,target);
 }catch(error){rmSync(temporary,{recursive:true,force:true});throw error;}
 const manifest=entryManifest(platform),module=manifest?.module,boot=module===undefined?undefined:join(target,"files",...module.split("/"),"🔁️replica","🥾️entry","🟨️.mjs");
 let install=null;
 if(boot!==undefined&&existsSync(boot)&&manifest?.worktree!==undefined){const out=run(process.execPath,[boot,"install","--worktree",manifest.worktree,...manifest.store?["--store",manifest.store]:[]],600_000);install=(out.stdout.trim().split("\n").at(-1)??"").slice(0,300)||`exit ${out.status}`;}
 return {files:count,target,install,restart:meshRestartReplicaV1(platform)};
}

/** 🧹️ Asks the consented launcher of this account to collect its own caches (`repo fleet collect <origin>`), the same closed classes the store request would run. */
export function meshCollectV1(directory,platform=meshPlatformV1()){
 const origin=readJson(join(directory,"origin.json"))?.originId,home=homedir(),worktree=entryManifest(platform)?.worktree;
 const launcher=[join(process.env.XDG_DATA_HOME??join(home,".local","share"),"semio","launcher","bin",platform==="windows"?"repo.exe":"repo"),join(process.env.LOCALAPPDATA??join(home,"AppData","Local"),"semio","launcher","bin","repo.exe")].find(file=>existsSync(file));
 if(launcher===undefined||origin===undefined)throw Error("no launcher or origin / kein Starter oder keine Herkunft");
 const out=spawnSync(launcher,["fleet","collect",origin,"--wait=600","--json"],{cwd:worktree,encoding:"utf8",timeout:700_000,windowsHide:true,env:{...process.env,SEMIO_LANGUAGE:process.env.SEMIO_LANGUAGE??"en"}});
 return {status:out.status,tail:(out.stdout||out.stderr).trim().split("\n").slice(-3).join(" ").slice(0,600)};
}

const appendLine=(file,row)=>{try{mkdirSync(dirname(file),{recursive:true});appendFileSync(file,`${JSON.stringify(row)}\n`);}catch{}};

/** 🚪️ The forced command of the mesh sshd: judges `SSH_ORIGINAL_COMMAND`, refuses with a typed notice (exit 77) or runs the verb and prints one JSON line; every call is appended to `<mesh>/gate.jsonl`. */
export async function meshGateV1(peer,command,directory=meshDirectoryV1(),platform=meshPlatformV1()){
 const verdict=meshGateVerdictV1(command??""),atMs=Date.now(),log=join(directory,"gate.jsonl");
 if(!verdict.ok){const notice=meshNoticeV1("gate.refused",{verb:verdict.verb??String(command??"").split(" ")[0].slice(0,40),peer,reason:meshNoticeV1(`reason.${verdict.reason}`)});appendLine(log,{atMs,peer,command:String(command??"").slice(0,200),ok:false,reason:verdict.reason});return {status:77,answer:{ok:false,reason:verdict.reason,notice}};}
 try{
  const args=verdict.args,result=verdict.verb==="status"?meshGateStatusV1(directory,platform):verdict.verb==="stopped"?meshProcessCensusV1(directory,Date.now(),platform):verdict.verb==="resume"?meshResumeV1(directory,args,platform):verdict.verb==="restart-replica"?meshRestartReplicaV1(platform):verdict.verb==="adopt"?await meshAdoptV1(args[0],process.stdin,platform):verdict.verb==="reap"?await meshReapV1(directory,platform):verdict.verb==="collect"?meshCollectV1(directory,platform):undefined;
  const notice=meshNoticeV1("gate.done",{verb:verdict.verb,peer,result:JSON.stringify(result).slice(0,160)});
  appendLine(log,{atMs,peer,verb:verdict.verb,args,ok:true});
  return {status:0,answer:{ok:true,verb:verdict.verb,result,notice}};
 }catch(error){const notice=meshNoticeV1("gate.failed",{verb:verdict.verb,peer,error:String(error.message??error).slice(0,200)});appendLine(log,{atMs,peer,verb:verdict.verb,ok:false,error:notice.en});return {status:1,answer:{ok:false,verb:verdict.verb,notice}};}
}

const boundLog=(file,maximum=4*1048576,keep=1048576)=>{
 try{const handle=openSync(file,"r+");try{const size=fstatSync(handle).size;if(size<=maximum)return;const tail=Buffer.alloc(keep);readSync(handle,tail,0,keep,size-keep);ftruncateSync(handle,0);writeSync(handle,tail,0,keep,0);}finally{closeSync(handle);}}catch{}
};

/** 🩻️ What the mesh service of `directory` reports about its sshd at `nowMs`, for peers that cannot reach it: the pid of the running sshd (`null` when none runs), the age of `serve.json` (`null` without one), the last whole lines of `sshd.log` and of `service.log` (at most 500 bytes each; `service.log` holds what the service printed before or instead of serving, such as a missing runtime or sshd, and is bounded here too). */
export function meshServeReportV1(directory,nowMs=Date.now()){
 const serve=readJson(join(directory,"serve.json"));
 const tail=file=>{try{const handle=openSync(file,"r");try{const size=fstatSync(handle).size,length=Math.min(size,500),buffer=Buffer.alloc(length);readSync(handle,buffer,0,length,size-length);const text=buffer.toString("utf8");return length<size?text.slice(text.indexOf("\n")+1):text;}finally{closeSync(handle);}}catch{return "";}};
 boundLog(join(directory,"service.log"));
 return {pid:Number.isInteger(serve?.sshdPid)?serve.sshdPid:null,ageMs:Number.isInteger(serve?.atMs)?Math.max(0,nowMs-serve.atMs):null,logTail:tail(join(directory,"sshd.log")),serviceTail:tail(join(directory,"service.log"))};
}

/** 🛡️ The mesh service: keeps the sshd of `<mesh>/sshd_config` running (restart after an exit with a back-off of 1 s doubling to 60 s), restarts it when the configuration or its host key changed, bounds its log and writes `<mesh>/serve.json` every 5 s. Touches nothing outside the mesh directory. */
export async function meshServeV1(directory=meshDirectoryV1(),platform=meshPlatformV1()){
 const sshd=meshBinaryV1("sshd",platform),config=join(directory,"sshd_config"),logFile=join(directory,"sshd.log");
 if(sshd===undefined){say(meshNoticeV1("mesh.sshd-missing",{platform,candidates:meshPolicyV1.binaries.sshd[platform].join(", ")}));await sleep(3_600_000);return 1;}
 let child,stopping=false,delay=1000,started=0;
 const fingerprint=()=>{try{const text=readFileSync(config,"utf8"),key=text.match(/^HostKey "(.+)"$/mu)?.[1];return createHash("sha256").update(text).update(key===undefined?"":readFileSync(key)).digest("hex");}catch{return "";}};
 let seen=fingerprint();
 const start=()=>{const log=openSync(logFile,"a");child=spawn(sshd,["-D","-e","-f",config],{stdio:["ignore",log,log],windowsHide:true});closeSync(log);started=Date.now();child.on("exit",()=>{child=undefined;});};
 for(const signal of ["SIGTERM","SIGINT"])process.once(signal,()=>{stopping=true;child?.kill("SIGTERM");});
 while(!stopping){
  if(child===undefined){if(started!==0){delay=Date.now()-started>60_000?1000:Math.min(60_000,delay*2);await sleep(delay);}if(stopping)break;start();}
  await sleep(5000);
  const now=fingerprint();
  if(now!==seen&&now!==""){seen=now;child?.kill("SIGTERM");await sleep(500);}
  boundLog(logFile);boundLog(join(directory,"service.log"));
  try{writeAtomic(join(directory,"serve.json"),JSON.stringify({version:1,pid:process.pid,sshdPid:child?.pid??null,atMs:Date.now()}));}catch{}
 }
 return 0;
}

const option=(argv,name)=>{const index=argv.indexOf(`--${name}`);return index>=0?argv[index+1]:argv.find(arg=>arg.startsWith(`--${name}=`))?.slice(name.length+3);};

async function main(argv){
 const [command,...rest]=argv,directory=basename(fileURLToPath(import.meta.url))==="mesh.mjs"?here:meshDirectoryV1(),platform=meshPlatformV1();
 if(command==="gate"){const outcome=await meshGateV1(rest[0]??"unknown",process.env.SSH_ORIGINAL_COMMAND,directory,platform);process.stdout.write(`${JSON.stringify(outcome.answer)}\n`);return outcome.status;}
 if(command==="serve")return meshServeV1(directory,platform);
 const origin=readJson(join(directory,"origin.json")),storeRoot=option(rest,"store")??origin?.storeRoot;
 if(command==="call"){
  const [peer,verb,...args]=rest.filter(arg=>!arg.startsWith("--store")),entry=meshReadStoreV1(storeRoot).roster.find(row=>row.originId===peer);
  if(entry===undefined){process.stdout.write(`${JSON.stringify({ok:false,notice:meshNoticeV1("mesh.peer-unreachable",{peer,error:"not in the roster / nicht im Verzeichnis"})})}\n`);return 2;}
  const outcome=await meshCallV1({peer:entry,verb,args,directory});process.stdout.write(`${JSON.stringify(outcome.answer??{ok:false,status:outcome.status,error:outcome.error})}\n`);return outcome.status;
 }
 if(command==="revoke"){const [kind,value]=rest;const notice=meshRevokeV1(storeRoot,{kind,value,byOrigin:origin?.originId??"unknown",atMs:Date.now(),reason:option(rest,"reason")??""});say(notice);return 0;}
 if(command==="provision"){const result=meshProvisionV1({storeRoot,originId:option(rest,"origin")??origin?.originId,worktree:option(rest,"worktree")??origin?.worktree});for(const notice of result.notices)say(notice);say(meshNoticeV1("mesh.provisioned",{origin:option(rest,"origin")??origin?.originId,port:String(meshPolicyV1.port),accepted:String(result.accepted),known:String(result.known)}));return 0;}
 process.stderr.write("usage: mesh.mjs gate <peer> | serve | call <peer> <verb> [args] | provision --store <root> --origin <id> | revoke origin|key <value> --reason <text>\n");
 return 2;
}

const entryFile=process.argv[1];
if(entryFile!==undefined&&(()=>{try{return fileURLToPath(import.meta.url)===entryFile||basename(entryFile)==="mesh.mjs"&&dirname(entryFile)===here;}catch{return false;}})()){
 process.exitCode=await main(process.argv.slice(2));
}
