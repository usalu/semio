/** 🕸️ The fleet SSH mesh: per-machine fleet keys, the roster and revocations in the replica store, a user-level sshd that only runs the fleet gate, and the client every healer uses to reach a peer. Node built-ins only, so the same file runs as the sidecar of the daemon, as the OS service of the mesh and as the forced command of the sshd (copied as `mesh.mjs` into the per-account mesh directory, outside every worktree). Rust twin of the pure rules: `🦀️.rs`; oracle: `🧪️tests/🐍️oracle/🐍️.py`.
 * @see ./🧬️schema/🔣️.json
 * @see https://man.openbsd.org/sshd#AUTHORIZED_KEYS_FILE_FORMAT
 * @see https://man.openbsd.org/sshd#SSH_KNOWN_HOSTS_FILE_FORMAT
 */
import {spawn,spawnSync} from "node:child_process";
import {detachDiskImageV1,listDiskImagesV1,realPathV1} from "./🛡️detach/🟨️.mjs";
import {buildOutputsCollectV1,buildOutputsListV1,buildOutputsPortsV1} from "./🧹️build-outputs/🟨️.mjs";
import {emergencyCacheVerdictV1,emergencyCollectV1,emergencyHoldersV1,emergencyPortsV1} from "./🚨️emergency/🟨️.mjs";
import {reclaimCachesV1,reclaimLeftoversV1,reclaimOverlayVolumeV1,reclaimPortsV1,reclaimRustContentsV1,reclaimSnapshotsV1} from "./🚨️emergency/🧽️reclaim/🟨️.mjs";
import {censusPortsV1,censusRunV1} from "./🔭️census/🟨️.mjs";
import {holderAliveV1,holderOfLockV1} from "./🫀️holder/🟨️.mjs";
import {lostEntriesV1,lostFilesReadV1,lostListV1,lostReadJsonV1,lostReadV1,lostRoundReadV1,lostRoundsV1,lostSweepV1,lostTreeV1} from "./🧺️lost/🟨️.mjs";
import {gateClosureRowsV1,gateClosureV1,healGateClosureV1,installGateClosureV1} from "./🧩️gate-closure/🟨️.mjs";
import {serviceReportV1} from "./🩺️service/🟨️.mjs";
import {meshAddressUnionV1,meshBannerOkV1,meshClosureMissingPathsV1,meshConnectTimeoutV1,meshEnrolPlanV1,meshEntryAdmittedV1,meshEntryBodyV1,meshEntrySignV1,meshEntryVerifyV1,meshProbeNextV1,meshReachCauseV1,meshReachMatrixV1,meshSelfCheckStepV1,meshServicePriorityV1} from "./🧭️reach/🟨️.mjs";
import {connect as netConnect} from "node:net";
import {createHash,createPrivateKey,createPublicKey,randomBytes} from "node:crypto";
import {appendFileSync,closeSync,constants as fsConstants,existsSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,rmdirSync,statSync,writeFileSync,chmodSync,ftruncateSync,truncateSync,writeSync} from "node:fs";
import {homedir,loadavg,networkInterfaces,uptime,userInfo} from "node:os";
import {basename,dirname,isAbsolute,join,normalize,sep} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const {statfsFreeBytesSyncV1,statfsVolumeBytesSyncV1,statfsReaderFileV1}=await import("./💽️statfs/🟨️.mjs").catch(error=>import("../../../../../../../🔨️modules/🏃️process/🆓️free-space/📖️statfs-reader/🟨️.mjs").catch(()=>{throw error;}));

import meshSchemaDocument from "./mesh-schema.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),schemaSpecifier="./🧬️schema/🔣️.json",copySpecifier="./mesh-schema.json";

/** 🧬️ The mesh schema this file was shipped with. */
export const meshSchemaV1=meshSchemaDocument;

/** 📐️ The mesh policy (`Policy` of the schema). */
export const meshPolicyV1=Object.freeze(meshSchemaV1.definitions.Policy.const);

export {meshAddressUnionV1,meshBannerOkV1,meshClosureMissingPathsV1,meshConnectTimeoutV1,meshEnrolPlanV1,meshEntryAdmittedV1,meshEntryBodyV1,meshEntrySignV1,meshEntryVerifyV1,meshProbeNextV1,meshReachCauseV1,meshReachMatrixV1,meshSelfCheckStepV1,meshServicePriorityV1};

/** 🩹️ Gives the gate of `directory` the companions of its import closure that it lacks from the synced tree `source` (see `healGateClosureV1` of the closure module). */
export const meshClosureHealV1=healGateClosureV1;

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

/** 🚪️ The verdict of the gate on a command a peer sent (`SSH_ORIGINAL_COMMAND`): the verb and its arguments when the verb is one of the policy, enabled, and its arguments are of the declared kind; else the refusal reason (`empty`, `verb-unknown` for any word outside the closed set, `shell` included, `verb-refused` for a verb the kill switch `enabled: false` turned off, `argument-invalid`). A pure function shared with the Rust twin through the fixture. */
export function meshGateVerdictV1(command,policy=meshPolicyV1){
 const words=command.trim().split(/\s+/u).filter(word=>word!=="");
 if(words.length===0)return {ok:false,verb:null,reason:"empty"};
 const [verb,...args]=words,rule=Object.hasOwn(policy.verbs,verb)?policy.verbs[verb]:undefined;
 if(rule===undefined)return {ok:false,verb:null,reason:"verb-unknown"};
 if(!rule.enabled)return {ok:false,verb,reason:"verb-refused"};
 const fits=rule.arguments==="none"?args.length===0:rule.arguments==="pids"?args.length>=1&&args.length<=64&&args.every(arg=>/^[1-9][0-9]{0,9}$/u.test(arg)):rule.arguments==="digest"?args.length===1&&/^[0-9a-f]{64}$/u.test(args[0]):rule.arguments==="cancel-word"?args.length===0||args.length===1&&args[0]===policy.rebaseline.cancelWord:false;
 return fits?{ok:true,verb,args}:{ok:false,verb,reason:"argument-invalid"};
}

/** 🔄️ Whether a key created at `createdMs` is due for rotation at `nowMs`. */
export const meshRotationV1=(createdMs,nowMs,policy=meshPolicyV1)=>nowMs-createdMs>=policy.rotateDays*DAY?"rotate":"keep";

const revokedSets=revocations=>({origins:new Set(revocations.entries.filter(row=>row.kind==="origin").map(row=>row.value)),keys:new Set(revocations.entries.filter(row=>row.kind==="key").map(row=>row.value))});

/** 📇️ The roster entries a machine uses at `nowMs`: refreshed within `rosterStaleDays`, origin not revoked, admitted by their signature (`meshEntryAdmittedV1`: signed with the origin key of `originKeys[origin]`, or unsigned before `signature.requiredFromMs`), sorted by origin, each with only its keys that are not retired and not revoked (user keys only once active, host keys also before, so a peer knows a next host key before the sshd presents it). */
export function meshUsableRosterV1(roster,revocations,nowMs,policy=meshPolicyV1,originKeys={}){
 const revoked=revokedSets(revocations),live=key=>!revoked.keys.has(key.fingerprint)&&(key.retiresMs===null||key.retiresMs>nowMs);
 return roster.filter(entry=>!revoked.origins.has(entry.originId)&&nowMs-entry.wallMs<=policy.rosterStaleDays*DAY&&meshEntryAdmittedV1({signed:entry.signature!==undefined,verified:meshEntryVerifyV1(entry,originKeys[entry.originId])})).map(entry=>({...entry,userKeys:entry.userKeys.filter(key=>live(key)&&key.activeFromMs<=nowMs),hostKeys:entry.hostKeys.filter(live)})).sort((left,right)=>left.originId<right.originId?-1:left.originId>right.originId?1:0);
}

/** 🔬️ Why each roster entry is used or not at `nowMs`, in the order of the checks of `meshUsableRosterV1`: `revoked` (origin revoked), `stale` (not refreshed within `rosterStaleDays`), `unsigned`, `no-origin-key` (the store has no `fleet-auth.json` origin key of that origin, so nothing can verify it), `bad-signature` (the signature does not verify with that key) or `usable`. A pure function, one row `{originId,verdict}` per entry sorted by origin; the `usable` rows are exactly those of `meshUsableRosterV1`. */
export function meshRosterVerdictsV1(roster,revocations,nowMs,policy=meshPolicyV1,originKeys={}){
 const revoked=revokedSets(revocations);
 return roster.map(entry=>({originId:entry.originId,verdict:revoked.origins.has(entry.originId)?"revoked":nowMs-entry.wallMs>policy.rosterStaleDays*DAY?"stale":entry.signature===undefined?"unsigned":typeof originKeys[entry.originId]!=="string"?"no-origin-key":meshEntryAdmittedV1({signed:true,verified:meshEntryVerifyV1(entry,originKeys[entry.originId])})?"usable":"bad-signature"})).sort((left,right)=>left.originId<right.originId?-1:left.originId>right.originId?1:0);
}

/** 🧮️ How many rows have each reason, as `reason count` words in order of first appearance (`unsigned 2, bad-signature 9`), `none` for no rows. A pure function. */
export function meshReasonSummaryV1(reasons){
 const counts=new Map();for(const reason of reasons)counts.set(reason,(counts.get(reason)??0)+1);
 return counts.size===0?"none":[...counts].map(([reason,count])=>`${reason} ${count}`).join(", ");
}

const quoteOption=text=>text.replace(/\\/gu,"\\\\").replace(/"/gu,"\\\"");

/** 🔐️ The `authorized_keys` text of a machine: one line per usable user key of every roster entry (itself included, so a machine can check its own mesh), each restricted (`restrict`: no pty, no forwarding), pinned to the peer's addresses (`from=`) and forced to the gate (`command=`, `{peer}` of `gateCommand` replaced by the peer's origin). A pure function shared with the Rust twin through the fixture. */
export function meshAuthorizedKeysV1(input){
 const lines=[];
 for(const entry of meshUsableRosterV1(input.roster,input.revocations,input.nowMs,input.policy,input.originKeys))for(const key of entry.userKeys){
  const from=entry.addresses.length===0?"":`,from="${entry.addresses.join(",")}"`;
  lines.push(`restrict${from},command="${quoteOption(input.gateCommand.replaceAll("{peer}",entry.originId))}" ${key.key} semio-mesh:${entry.originId}`);
 }
 return lines.length===0?"":`${lines.join("\n")}\n`;
}

/** 🗝️ The `known_hosts` text of a machine: one line per usable host key of every roster entry under the alias `semio-mesh-<origin>` (the client connects with `HostKeyAlias`, so a changed address never breaks trust). A pure function shared with the Rust twin through the fixture. */
export function meshKnownHostsV1(input){
 const lines=[];
 for(const entry of meshUsableRosterV1(input.roster,input.revocations,input.nowMs,input.policy,input.originKeys))for(const key of entry.hostKeys)lines.push(`semio-mesh-${entry.originId} ${key.key}`);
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

/** 🧰️ The file name of the managed tool's executable of `kind` for `platform`, `undefined` when the policy has no managed tool for it or carries no `managed` block at all (a schema copy older than the program, as a machine whose tree lags can hold one): every caller then keeps to the system candidates instead of failing the whole provisioning round. */
export function meshManagedExecutableV1(policy,kind,platform){return policy?.managed?.executables?.[kind]?.[platform];}

/** 🔎️ The candidate files of a binary kind (`sshd`, `ssh`, `keygen`) for the platform in the order they are tried: the system ones of the policy first, then the executable of the pinned user-level OpenSSH below `managedDirectory` (the directory of the tool `managed.tool` of the repo tool system, `null` when it is not provisioned or the platform has none). */
export function meshBinaryCandidatesV1(kind,platform=meshPlatformV1(),managedDirectory=null,policy=meshPolicyV1){
 const executable=meshManagedExecutableV1(policy,kind,platform);
 return [...policy.binaries[kind][platform],...managedDirectory===null||executable===undefined?[]:[`${managedDirectory.replace(/[\\/]+$/u,"")}${platform==="windows"?"\\":"/"}${executable}`]];
}

/** 🧰️ The directory of the pinned OpenSSH in the answer of `repo tools list --json` (a list of tools or an object with it as `data`): the directory of the command the tool system found for `managed.tool`, `null` without one. */
export function meshManagedDirectoryV1(listing,policy=meshPolicyV1){
 const rows=Array.isArray(listing)?listing:listing?.data,command=Array.isArray(rows)?rows.find(row=>row?.id===policy.managed.tool)?.command:undefined,cut=typeof command==="string"?Math.max(command.lastIndexOf("/"),command.lastIndexOf("\\")):-1;
 return cut>0?command.slice(0,cut):null;
}

/** 🧭️ The files the repo command of this account is looked for, in order: the places of the policy (below the home folder or the local application data), the native binary of the installed boot program and finally the bare name `repo` for the search path. */
export function meshRepoCandidatesV1(platform=meshPlatformV1(),environment=process.env,policy=meshPolicyV1,entryDirectory=meshEntryDirectoryV1(environment,platform)){
 const bases={home:environment.HOME??environment.USERPROFILE??homedir(),localAppData:environment.LOCALAPPDATA},separator=platform==="windows"?"\\":"/";
 return [...policy.managed.repoCandidates[platform].filter(row=>bases[row.base]!==undefined).map(row=>[bases[row.base].replace(/[\\/]+$/u,""),...row.segments].join(separator)),[entryDirectory.replace(/[\\/]+$/u,""),"native",platform==="windows"?"repo.exe":"repo"].join(separator),"repo"];
}

/** 🔐️ The `icacls` arguments that leave a key or configuration file to the account alone and `SYSTEM`: no inherited entries, full control for exactly these two (the host key of a user-level Windows sshd is refused with any other principal on it). */
export function meshAclArgumentsV1(file,user){
 return [file,"/inheritance:r","/grant:r",`${user}:(F)`,"/grant:r","*S-1-5-18:(F)"];
}

const meshManagedMemoryV1={directory:null,atMs:0};

/** 🧰️ Asks the repo tool system where the pinned OpenSSH lives (`repo tools list --json` run in the worktree, found as `meshRepoCandidatesV1` says): the directory, or `null` without the repo command or without the tool. Remembers a found directory for a minute. `execute` is the process call (replaceable for a test). */
export function meshManagedDirectoryReadV1(platform=meshPlatformV1(),input={}){
 const policy=input.policy??meshPolicyV1,environment=input.environment??process.env,nowMs=input.nowMs??Date.now();
 if(meshManagedExecutableV1(policy,"sshd",platform)===undefined)return null;
 if(input.execute===undefined&&meshManagedMemoryV1.directory!==null&&nowMs-meshManagedMemoryV1.atMs<60_000)return meshManagedMemoryV1.directory;
 const origin=readJson(join(meshDirectoryV1(environment,platform),"origin.json")),cwd=input.worktree??environment.SEMIO_WORKSPACE_ROOT??origin?.worktree??undefined,execute=input.execute??((command,args)=>spawnSync(command,args,{encoding:"utf8",timeout:policy.managed.timeoutSeconds*1000,maxBuffer:64*1024*1024,windowsHide:true,cwd,env:{...environment,...policy.managed.environment}}));
 for(const repo of meshRepoCandidatesV1(platform,environment,policy)){
  if(/[\\/]/u.test(repo)&&!existsSync(repo))continue;
  try{const out=execute(repo,policy.managed.listCommand);if(out.status===0){const directory=meshManagedDirectoryV1(JSON.parse(String(out.stdout)),policy);if(directory!==null){if(input.execute===undefined)Object.assign(meshManagedMemoryV1,{directory,atMs:nowMs});return directory;}}}catch{}
 }
 return null;
}

/** 🔎️ The first existing binary of a kind (`sshd`, `ssh`, `keygen`) for the platform, else `undefined`: the system candidates first, then the pinned user-level OpenSSH, which `managed` (replaceable for a test) asks the repo tool system for only when no system one exists. */
export function meshBinaryV1(kind,platform=meshPlatformV1(),managed=()=>meshManagedDirectoryReadV1(platform)){
 return meshBinaryCandidatesV1(kind,platform).find(file=>existsSync(file))??(meshManagedExecutableV1(meshPolicyV1,kind,platform)===undefined?undefined:meshBinaryCandidatesV1(kind,platform,managed()).find(file=>existsSync(file)));
}

let meshTraceV1=()=>{};
/** 🔒️ Reads a `daemon.lock` record without ever blocking: opened non-blocking, and only a regular file is read (a FIFO or a device answers `undefined`). */
const readLockV1=file=>{
 meshTraceV1(file,true);let handle;
 try{handle=openSync(file,fsConstants.O_RDONLY|(fsConstants.O_NONBLOCK??0));return fstatSync(handle).isFile()?JSON.parse(readFileSync(handle,"utf8")):undefined;}catch{return undefined;}
 finally{if(handle!==undefined)try{closeSync(handle);}catch{}}
};
const readJson=file=>{meshTraceV1(file,true);try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
const writeAtomic=(file,text,mode)=>{
 mkdirSync(dirname(file),{recursive:true});
 const temporary=`${file}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`;
 try{writeFileSync(temporary,text,mode===undefined?undefined:{mode});renameSync(temporary,file);}catch(error){rmSync(temporary,{force:true});throw error;}
};
/** 🔢️ The version of the gate program (the `mesh.mjs` copy of the mesh directory): the provisioning of an older program never replaces a newer installed one, and the boot program restores the gate it was installed with. */
export const meshGateVersionV1=40;

/** 🔢️ The `meshGateVersionV1` of an installed gate text; 0 for a gate without one (older than this rule). */
export const meshGateVersionOfV1=text=>{const match=/export const meshGateVersionV1=(\d+);/u.exec(typeof text==="string"?text:"");return match===null?0:Number(match[1]);};

const writeIfChanged=(file,text,mode)=>{let current;try{current=readFileSync(file,"utf8");}catch{}if(current===text)return false;writeAtomic(file,text,mode);return true;};
const say=notice=>{process.stdout.write(`${new Date().toISOString()} ${notice.en} / ${notice.de}\n`);};

/** 🗂️ The store paths of the mesh below `<store>/v1/fleet/mesh`. */
export function meshStorePathsV1(storeRoot){
 const root=join(storeRoot,"v1","fleet","mesh");
 return {root,roster:join(root,"roster"),revoked:join(root,"revoked.json"),entry:origin=>join(root,"roster",`${origin}.json`),state:origin=>join(storeRoot,"v1","origins",origin,"mesh.json")};
}

/** 📖️ Reads the roster and the revocations of the store; rows `validate` refuses are skipped and named in `refused` (`{name,reason}` with `unreadable` for a file that is no JSON, `schema` for a row `validate` refuses, with the first error text when `validate.lastError` names one, and `name` for a row stored under another origin's file name). */
export function meshReadStoreV1(storeRoot,validate=()=>true){
 const paths=meshStorePathsV1(storeRoot),roster=[],refused=[];
 let names=[];try{names=readdirSync(paths.roster).filter(name=>name.endsWith(".json")&&!name.startsWith("._"));}catch{}
 for(const name of names){
  const entry=readJson(join(paths.roster,name));
  if(entry===undefined)refused.push({name,reason:"unreadable"});
  else if(!validate("RosterEntry",entry))refused.push({name,reason:"schema",...typeof validate.lastError==="string"?{error:validate.lastError.slice(0,200)}:{}});
  else if(`${entry.originId}.json`!==name)refused.push({name,reason:"name"});
  else roster.push(entry);
 }
 const revoked=readJson(paths.revoked),revocations=revoked!==undefined&&validate("Revocations",revoked)?revoked:{version:1,entries:[]},originKeys={};
 for(const entry of roster){const key=readJson(join(storeRoot,"v1","origins",entry.originId,"fleet-auth.json"))?.origin;if(typeof key==="string")originKeys[entry.originId]=key;}
 return {roster,revocations,originKeys,refused};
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

/** 🔎️ The verdict on a hardware address as a wake-on-LAN target: `usable`, or why not: `malformed` (not six lowercase hexadecimal pairs), `zero`, `placeholder` (the address an operating system reports instead of the real one, `Policy.mac.placeholders`), `multicast` or `locally-administered` (the first octet carries the bit of `Policy.mac`). A pure function shared with the Rust twin through the fixture. */
export function meshMacVerdictV1(mac,policy=meshPolicyV1){
 if(typeof mac!=="string"||!/^[0-9a-f]{2}(:[0-9a-f]{2}){5}$/u.test(mac))return "malformed";
 if(mac==="00:00:00:00:00:00")return "zero";
 if(policy.mac.placeholders.includes(mac))return "placeholder";
 const first=Number.parseInt(mac.slice(0,2),16);
 return (first&policy.mac.multicastBit)!==0?"multicast":(first&policy.mac.locallyAdministeredBit)!==0?"locally-administered":"usable";
}

/** 🛣️ The device that carries the default route from the output of the platform's route command (`route -n get default` on macOS, `ip -o route show default` on Linux, the interface index printed by `Get-NetRoute` on Windows): on Linux the route of the lowest metric; `null` without a default route. A pure function played by the fixture. */
export function meshRouteDeviceV1(platform,text){
 if(platform==="macos")return text.match(/^\s*interface:\s*(\S+)\s*$/mu)?.[1]??null;
 if(platform==="linux"){
  const rows=text.split("\n").map(line=>({device:line.match(/^default\b.*?\bdev\s+(\S+)/u)?.[1],metric:Number(line.match(/\bmetric\s+(\d+)/u)?.[1]??0)})).filter(row=>row.device!==undefined).sort((left,right)=>left.metric-right.metric);
  return rows[0]?.device??null;
 }
 return text.match(/^\s*(\d+)\s*$/mu)?.[1]??null;
}

/** 🏷️ The hardware address of a device from the platform's address listing (`networksetup -listallhardwareports` on macOS: the hardware port of that device, never a randomised Wi-Fi address; the text of `/sys/class/net/<device>/address` on Linux; the `MacAddress` of `Get-NetAdapter` on Windows), lowercase with colons; `null` when the listing has none. A pure function played by the fixture. */
export function meshHardwareAddressV1(platform,text,device){
 const clean=value=>{const mac=value.trim().toLowerCase().replaceAll("-",":");return /^[0-9a-f]{2}(:[0-9a-f]{2}){5}$/u.test(mac)?mac:null;};
 if(platform==="macos"){
  for(const block of text.split(/\n\s*\n/u))if(block.match(/^Device:\s*(\S+)\s*$/mu)?.[1]===device)return clean(block.match(/^Ethernet Address:\s*(\S+)\s*$/mu)?.[1]??"");
  return null;
 }
 return clean(text.split("\n")[0]??"");
}

/** 🧲️ The hardware address of the interface that carries the default route of this machine (never the first interface Node lists: macOS reports the placeholder `02:00:00:00:00:00` for every interface there), or `null` when the route or the address cannot be read. Runs the platform commands. */
export function meshDefaultRouteMacV1(platform=meshPlatformV1(),execute=(command,args)=>spawnSync(command,args,{encoding:"utf8",timeout:10_000,windowsHide:true})){
 const read=(command,args)=>{try{const out=execute(command,args);return out.status===0?String(out.stdout):"";}catch{return "";}};
 if(platform==="macos"){const device=meshRouteDeviceV1(platform,read("/sbin/route",["-n","get","default"]));return device===null?null:meshHardwareAddressV1(platform,read("/usr/sbin/networksetup",["-listallhardwareports"]),device);}
 if(platform==="linux"){const device=meshRouteDeviceV1(platform,read("ip",["-o","route","show","default"]));return device===null||!/^[A-Za-z0-9_.:-]+$/u.test(device)?null:meshHardwareAddressV1(platform,read("cat",[`/sys/class/net/${device}/address`]),device);}
 const shell=(script)=>read("powershell.exe",["-NoProfile","-NonInteractive","-Command",script]),index=meshRouteDeviceV1(platform,shell("(Get-NetRoute -DestinationPrefix '0.0.0.0/0' | Sort-Object RouteMetric | Select-Object -First 1).InterfaceIndex"));
 return index===null?null:meshHardwareAddressV1(platform,shell(`(Get-NetAdapter -InterfaceIndex ${index}).MacAddress`),index);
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
  "mesh.sh":`#!/bin/sh\ndir=$(cd "$(dirname "$0")" && pwd)\nPATH="$HOME/.local/bin:$HOME/.bun/bin:/usr/local/bin:/opt/homebrew/bin:$PATH"\nexport PATH\nif [ "$1" = serve ]; then exec >>"$dir/service.log" 2>&1; fi\nsource=$(sed -n 's/.*"source":"\\([^"]*\\)".*/\\1/p' "$dir/origin.json" 2>/dev/null)\nheal() { if [ "$1" = serve ] && [ -n "$source" ] && [ -f "$source/🧩️gate-closure/🟨️.mjs" ]; then "$2" "$source/🧩️gate-closure/🟨️.mjs" heal "$dir" "$source" >/dev/null 2>&1; fi; }\nrecorded=$(cat "$dir/runtime" 2>/dev/null)\nif [ -n "$recorded" ] && [ -x "$recorded" ]; then heal "$1" "$recorded"; exec "$recorded" "$dir/mesh.mjs" "$@"; fi\nfor candidate in $(ls -td "$HOME/Library/Caches/semio/runtimes/bun"/*/bun "\${XDG_CACHE_HOME:-$HOME/.cache}/semio/runtimes/bun"/*/bun 2>/dev/null) "$(command -v bun)" "$(command -v node)"; do\n  if [ -n "$candidate" ] && [ -x "$candidate" ]; then heal "$1" "$candidate"; exec "$candidate" "$dir/mesh.mjs" "$@"; fi\ndone\necho '{"ok":false,"notice":{"key":"mesh.runtime-missing","en":"no runtime for the mesh","de":"keine Laufzeit für das Netz"}}'\nexit 127\n`,
  "mesh.cmd":`@echo off\r\nset "dir=%~dp0"\r\nset /p runtime=<"%dir%runtime"\r\nif /i "%~1"=="serve" goto serve\r\n"%runtime%" "%dir%mesh.mjs" %*\r\nexit /b\r\n:serve\r\n"%runtime%" "%dir%mesh.mjs" %* >>"%dir%service.log" 2>&1\r\n`,
 };
}

/** 📄️ The sshd configuration of the mesh: the policy port on every IPv4 address, the active host key, the generated `authorized_keys`, keys only, no PAM, no forwarding, no tty, the account alone. */
export function meshSshdConfigV1(input){
 const q=text=>`"${input.platform==="windows"?text.replace(/\\/gu,"/"):text}"`;
 return [`Port ${input.port}`,"ListenAddress 0.0.0.0",`HostKey ${q(input.hostKey)}`,`PidFile ${q(input.pidFile)}`,`AuthorizedKeysFile ${q(input.authorizedKeys)}`,"PubkeyAuthentication yes","PasswordAuthentication no","KbdInteractiveAuthentication no","PermitRootLogin no","PermitEmptyPasswords no",...input.platform==="windows"?[]:["UsePAM no"],"StrictModes no",`AllowUsers ${input.user}`,"AllowTcpForwarding no","AllowAgentForwarding no","AllowStreamLocalForwarding no","X11Forwarding no","PermitTTY no","PermitTunnel no","GatewayPorts no","PermitUserEnvironment no","LoginGraceTime 20","MaxStartups 40:50:80","ClientAliveInterval 30","ClientAliveCountMax 4","LogLevel INFO",""].join("\n");
}

/** 🛠️ The service definition of the mesh per platform: a launchd agent (macOS), a systemd user unit (Linux) or a logon task (Windows) that runs `mesh.sh serve` / `mesh.cmd serve` and restarts it. */
export function meshServiceDefinitionV1(directory,platform=meshPlatformV1(),home=homedir()){
 const label=meshPolicyV1.service[platform],x=text=>text.replace(/&/gu,"&amp;").replace(/</gu,"&lt;");
 if(platform==="macos")return {file:join(home,"Library","LaunchAgents",`${label}.plist`),text:`<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n<plist version="1.0">\n<dict>\n <key>Label</key><string>${label}</string>\n <key>ProgramArguments</key><array><string>/bin/sh</string><string>${x(join(directory,"mesh.sh"))}</string><string>serve</string></array>\n <key>RunAtLoad</key><true/>\n <key>KeepAlive</key><true/>\n <key>ThrottleInterval</key><integer>10</integer>\n${meshServicePriorityV1(platform,meshPolicyV1)} <key>StandardOutPath</key><string>${x(join(directory,"service.log"))}</string>\n <key>StandardErrorPath</key><string>${x(join(directory,"service.log"))}</string>\n</dict>\n</plist>\n`};
 if(platform==="linux")return {file:join(process.env.XDG_CONFIG_HOME??join(home,".config"),"systemd","user",label),text:`[Unit]\nDescription=semio fleet mesh (user-level sshd with the fleet gate)\n\n[Service]\nExecStart=/bin/sh "${join(directory,"mesh.sh")}" serve\nRestart=always\nRestartSec=10\n${meshServicePriorityV1(platform,meshPolicyV1)}\n[Install]\nWantedBy=default.target\n`};
 return {file:join(directory,"service.task"),text:`"${join(directory,"mesh.cmd")}" serve\r\n`};
}

const run=(command,args,timeout=30_000,env=process.env)=>spawnSync(command,args,{encoding:"utf8",timeout,windowsHide:true,env});

/** 🚌️ The environment in which `systemctl --user` reaches the user manager of this account: a daemon started by a system unit has neither `XDG_RUNTIME_DIR` nor `DBUS_SESSION_BUS_ADDRESS`, so both are derived from `/run/user/<uid>` when its bus socket exists; `undefined` when the account has no running user manager.
 * @see https://www.freedesktop.org/software/systemd/man/latest/systemctl.html#--user */
export function meshUserBusEnvironmentV1(environment=process.env,uid=userInfo().uid,exists=existsSync){
 const runtime=environment.XDG_RUNTIME_DIR??`/run/user/${uid}`,bus=join(runtime,"bus");
 return exists(bus)?{...environment,XDG_RUNTIME_DIR:runtime,DBUS_SESSION_BUS_ADDRESS:environment.DBUS_SESSION_BUS_ADDRESS??`unix:path=${bus}`}:undefined;
}

/** 🪢️ Whether the serve loop of the mesh directory runs as a detached process (the Linux fallback without a user manager): the pid of its `serve.json` lives. */
function meshDetachedServeAliveV1(directory){
 const pid=readJson(join(directory,"serve.json"))?.pid;
 if(!Number.isInteger(pid)||pid<=0)return false;
 try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}
}

/** 🩺️ The state of the mesh service of this account: `running`, `installed` (defined, not running), `missing` or `unsupported`. */
export function meshServiceStateV1(platform=meshPlatformV1()){
 const label=meshPolicyV1.service[platform];
 if(platform==="macos"){const out=run("launchctl",["print",`gui/${userInfo().uid}/${label}`]);return out.status!==0?"missing":/\bstate = running\b/u.test(out.stdout)?"running":"installed";}
 if(platform==="linux"){const env=meshUserBusEnvironmentV1();if(env===undefined)return meshDetachedServeAliveV1(meshDirectoryV1())?"running":"missing";const out=run("systemctl",["--user","is-active",label],30_000,env);if(out.error!==undefined)return "unsupported";return out.stdout.trim()==="active"?"running":run("systemctl",["--user","cat",label],30_000,env).status===0?"installed":"missing";}
 const out=run("schtasks",["/Query","/TN",label,"/FO","CSV","/NH"]);return out.status!==0?"missing":/Running/u.test(out.stdout)?"running":"installed";
}

/** 📥️ Installs (or refreshes) the mesh service when its definition changed or it does not run; returns the notice. On macOS a loaded job is booted out only when its definition changed, and every install ends with a demand `kickstart`: launchd defers the non-demand spawn of a fresh `bootstrap` (`pended nondemand spawn`), which left the job loaded and never running.
 * @see https://keith.github.io/xcode-man-pages/launchctl.1.html */
export function meshInstallServiceV1(directory,platform=meshPlatformV1()){
 const label=meshPolicyV1.service[platform],definition=meshServiceDefinitionV1(directory,platform),changed=writeIfChanged(definition.file,definition.text),state=meshServiceStateV1(platform);
 if(!changed&&state==="running")return undefined;
 try{
  if(platform==="macos"){const domain=`gui/${userInfo().uid}`,target=`${domain}/${label}`;if(changed||state==="missing"){if(state!=="missing")run("launchctl",["bootout",target]);run("launchctl",["enable",target]);const out=run("launchctl",["bootstrap",domain,definition.file]);if(out.status!==0&&meshServiceStateV1(platform)==="missing")throw Error(out.stderr.trim()||`launchctl ${out.status}`);}const kick=run("launchctl",["kickstart",target]);if(kick.status!==0&&meshServiceStateV1(platform)!=="running")throw Error(kick.stderr.trim()||`launchctl kickstart ${kick.status}`);}
  else if(platform==="linux"){let env=meshUserBusEnvironmentV1();if(env===undefined){run("loginctl",["enable-linger",userInfo().username]);for(let tries=0;tries<10&&env===undefined;tries++){Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,500);env=meshUserBusEnvironmentV1();}}if(env===undefined){if(!meshDetachedServeAliveV1(directory)){const child=spawn("/bin/sh",[join(directory,"mesh.sh"),"serve"],{detached:true,stdio:"ignore"});child.on("error",()=>{});child.unref();}return meshNoticeV1("mesh.service-detached",{service:label});}run("systemctl",["--user","daemon-reload"],30_000,env);const out=run("systemctl",["--user","enable","--now",label],30_000,env);if(out.status!==0)throw Error(out.stderr.trim()||`systemctl ${out.status}`);if(changed)run("systemctl",["--user","restart",label],30_000,env);}
  else{const out=run("schtasks",["/Create","/F","/TN",label,"/SC","ONLOGON","/RL","LIMITED","/TR",definition.text.trim()]);if(out.status!==0)throw Error(out.stderr.trim()||`schtasks ${out.status}`);run("schtasks",["/End","/TN",label]);run("schtasks",["/Run","/TN",label]);}
  return meshNoticeV1("mesh.service-installed",{service:label});
 }catch(error){return meshNoticeV1("mesh.service-failed",{service:label,error:String(error.message??error).slice(0,200)});}
}

/** 🧭️ Where the private origin key of the fleet identity of `worktree` lies for a process with `environment`, spelled exactly as `machinePathV1(worktree,".cache","f","identity","origin.key")` of the machine state does: below `<worktree>/.cache`, or, when the machine declares its state directory (`SEMIO_MACHINE_STATE_DIRECTORY`, absolute, at most 120 characters; a worktree inside it or whose own `.cache` it names keeps its own), below that directory (the `.cache` prefix moves to it). A pure function; `undefined` without a worktree.
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts */
export function meshIdentityPathV1(worktree,environment=process.env){
 if(typeof worktree!=="string"||worktree==="")return undefined;
 const own=join(worktree,".cache","f","identity","origin.key"),named=environment.SEMIO_MACHINE_STATE_DIRECTORY;
 if(typeof named!=="string"||named===""||!isAbsolute(named)||named.length>120)return own;
 const declared=normalize(named),base=declared.replace(/[\\/]+$/u,""),root=normalize(worktree);
 return root===base||base===join(root,".cache")||root.startsWith(base+sep)?own:join(declared,"f","identity","origin.key");
}

/** 🪪️ The places the origin key of `worktree` is looked for, in order: `meshIdentityPathV1` for the process, then the checkout's own `.cache` (the state was relocated after the identity was made, or the process has no declaration the machine's other tools have). Without duplicates. */
export function meshIdentityPathsV1(worktree,environment=process.env){
 const paths=[meshIdentityPathV1(worktree,environment),meshIdentityPathV1(worktree,{})].filter(path=>path!==undefined);
 return [...new Set(paths)];
}

/** 🪪️ The private origin key (PKCS8, base64url) of the fleet identity of the worktree `worktree` found at the first of `meshIdentityPathsV1` that holds one (whose public half is `expectedPublic`, the origin key the store registers for this machine, when given), or `undefined` without a worktree or an identity: the key with which this machine signs its roster entry. */
export function meshIdentityKeyV1(worktree,environment=process.env,expectedPublic=undefined){
 for(const path of meshIdentityPathsV1(worktree,environment)){
  let text;try{text=readFileSync(path,"utf8").trim();}catch{continue;}
  if(text==="")continue;
  if(typeof expectedPublic!=="string")return text;
  try{if(createPublicKey(createPrivateKey({key:Buffer.from(text,"base64url"),format:"der",type:"pkcs8"})).export({format:"der",type:"spki"}).toString("base64url")===expectedPublic)return text;}catch{}
 }
 return undefined;
}

/** 🧰️ Starts the provisioning of the pinned user-level OpenSSH (`repo tools setup openssh`, detached, in the worktree) when this platform has one and no sshd exists, at most every `managed.retryMilliseconds` (the start is recorded in the `managed.stamp` file of the mesh directory); the next mesh round then finds the sshd through the tool system. Returns the notice of what it did or `undefined`. `ports.start` (replaceable for a test) starts the command and `ports.repo` finds the repo command. */
export function meshEnsureToolV1(input){
 const platform=input.platform??meshPlatformV1(),policy=input.policy??meshPolicyV1,nowMs=input.nowMs??Date.now(),ports=input.ports??{};
 if(meshManagedExecutableV1(policy,"sshd",platform)===undefined)return undefined;
 const stampFile=join(input.directory,policy.managed.stamp),stamp=readJson(stampFile);
 if(stamp!==undefined&&nowMs-stamp.atMs<policy.managed.retryMilliseconds)return undefined;
 const candidates=meshRepoCandidatesV1(platform,input.environment??process.env,policy),repo=(ports.repo??(()=>candidates.find(file=>!/[\\/]/u.test(file)||existsSync(file))))(candidates);
 writeAtomic(stampFile,`${JSON.stringify({version:1,atMs:nowMs,repo:repo??null})}\n`);
 if(repo===undefined)return meshNoticeV1("mesh.tool-unavailable",{platform,candidates:candidates.join(", ")});
 const worktree=input.worktree??readJson(join(input.directory,"origin.json"))?.worktree??undefined;
 (ports.start??((command,args,cwd)=>{const child=spawn(command,args,{cwd,detached:true,stdio:"ignore",windowsHide:true,env:{...process.env,...policy.managed.environment}});child.on("error",()=>{});child.unref();}))(repo,policy.managed.setupCommand,worktree);
 return meshNoticeV1("mesh.tool-provisioning",{platform,command:`${basename(repo)} ${policy.managed.setupCommand.join(" ")}`});
}

/** 🔐️ Restricts key and configuration files of the mesh directory to the account on Windows (`icacls`, see `meshAclArgumentsV1`), once per state of the files: a stamp `acl.json` records their sizes and times, so an unchanged directory runs nothing. `execute` is the process call (replaceable for a test). Returns the notices of the files it could not restrict. */
export function meshHardenWindowsV1(directory,files,user,platform=meshPlatformV1(),execute=(command,args)=>spawnSync(command,args,{encoding:"utf8",timeout:30_000,windowsHide:true})){
 if(platform!=="windows")return [];
 const present=files.filter(name=>existsSync(join(directory,name))),state=Object.fromEntries(present.map(name=>{const info=statSync(join(directory,name));return [name,`${info.size}:${info.mtimeMs}`];})),stampFile=join(directory,"acl.json"),previous=readJson(stampFile)?.files??{},notices=[],done={};
 for(const name of present){
  if(previous[name]===state[name]){done[name]=state[name];continue;}
  const file=join(directory,name);let error;
  try{const out=execute("icacls",meshAclArgumentsV1(file,user));if(out.status!==0)error=String(out.stderr||out.stdout||out.status).trim().slice(0,200);}catch(failure){error=String(failure.message??failure).slice(0,200);}
  if(error===undefined)done[name]=state[name];else notices.push(meshNoticeV1("mesh.acl-failed",{file:name,error}));
 }
 writeAtomic(stampFile,`${JSON.stringify({version:1,files:done})}\n`);
 return notices;
}

/** 📥️ Installs this gate locally with its import closure, preserving any newer installed version. */
export function meshInstallLocalGateV1(directory){
 const gate=join(directory,"mesh.mjs");
 let installed;try{installed=readFileSync(gate,"utf8");}catch{}
 if(meshGateVersionOfV1(installed)>meshGateVersionV1)return false;
 const source=readFileSync(fileURLToPath(import.meta.url),"utf8");
 const companions=gateClosureRowsV1(here,source);
 writeIfChanged(join(directory,"mesh-schema.json"),`${JSON.stringify(JSON.parse(readFileSync(join(here,"🧬️schema","🔣️.json"),"utf8")),null,1)}\n`);
 writeIfChanged(join(directory,"💽️statfs","🟨️.mjs"),readFileSync(statfsReaderFileV1,"utf8"));
 installGateClosureV1(directory,companions);
 return writeIfChanged(gate,source.replace(`"${schemaSpecifier}"`,`"${copySpecifier}"`));
}

/** 🧭️ One provisioning round of the mesh on this machine (the sidecar runs it every `provisionMilliseconds`): keys (made, rotated, revoked keys replaced), the own roster entry (sequence grows with every change, refreshed at least every ten rounds), `authorized_keys`, `known_hosts`, the sshd configuration, the copy of this runtime and the launch scripts in the mesh directory, and the OS service. Returns what it did. */
export function meshProvisionV1(input){
 const platform=input.platform??meshPlatformV1(),nowMs=input.nowMs??Date.now(),policy=input.policy??meshPolicyV1,directory=input.directory??meshDirectoryV1(),paths=meshStorePathsV1(input.storeRoot),notices=[];
 mkdirSync(directory,{recursive:true});
 const sshd=meshBinaryV1("sshd",platform,input.managed);
 if(sshd===undefined){const ensured=meshEnsureToolV1({directory,platform,policy,nowMs,worktree:input.worktree,ports:input.toolPorts});if(ensured!==undefined)notices.push(ensured);}
 const before=meshReadStoreV1(input.storeRoot,input.validate),revokedKeys=new Set(before.revocations.entries.filter(row=>row.kind==="key").map(row=>row.value));
 const user=meshEnsureKeysV1(directory,input.originId,"user",nowMs,revokedKeys,platform,policy),host=meshEnsureKeysV1(directory,input.originId,"host",nowMs,revokedKeys,platform,policy);
 notices.push(...user.notices,...host.notices);
 const strip=key=>({key:key.key,fingerprint:key.fingerprint,createdMs:key.createdMs,activeFromMs:key.activeFromMs,retiresMs:key.retiresMs});
 const interfaces=ipv4(),hardware=(input.hardwareAddress??meshDefaultRouteMacV1)(platform),body={version:1,originId:input.originId,platform,user:userInfo().username,port:policy.port,addresses:meshPublishedAddressesV1(networkInterfaces()).slice(0,8),macs:hardware!==null&&meshMacVerdictV1(hardware,policy)==="usable"?[hardware]:[],userKeys:user.keys.map(strip),hostKeys:host.keys.map(strip)};
 const previous=readJson(paths.entry(input.originId)),identityPaths=meshIdentityPathsV1(input.worktree,input.environment),identity=input.identityKey??meshIdentityKeyV1(input.worktree,input.environment,readJson(join(input.storeRoot,"v1","origins",input.originId,"fleet-auth.json"))?.origin),withoutSignature=previous===undefined?undefined:Object.fromEntries(Object.entries(previous).filter(([key])=>key!=="signature")),same=previous!==undefined&&JSON.stringify({...withoutSignature,sequence:0,wallMs:0})===JSON.stringify({...body,sequence:0,wallMs:0})&&(identity===undefined||previous.signature!==undefined);
 if(!same||nowMs-previous.wallMs>=policy.reach.entryRefreshMilliseconds){const entry={...body,sequence:same?previous.sequence:(previous?.sequence??0)+1,wallMs:nowMs};writeAtomic(paths.entry(input.originId),`${JSON.stringify(identity===undefined?entry:{...entry,signature:meshEntrySignV1(entry,identity)})}\n`);}
 if(!same&&body.macs.length===0){const reason=hardware===null?"none":meshMacVerdictV1(hardware,policy);notices.push(meshNoticeV1("mesh.mac-unusable",{mac:hardware??"-",origin:input.originId,reason:meshNoticeV1(`mac.${reason}`)}));}
 const after=meshReadStoreV1(input.storeRoot,input.validate),gateCommand=meshGateCommandV1(directory,platform);
 const authorized=meshAuthorizedKeysV1({roster:after.roster,revocations:after.revocations,originKeys:after.originKeys,nowMs,gateCommand,policy}),known=meshKnownHostsV1({roster:after.roster,revocations:after.revocations,originKeys:after.originKeys,nowMs,policy});
 writeIfChanged(join(directory,"authorized_keys"),authorized,0o600);writeIfChanged(join(directory,"known_hosts"),known,0o600);
 for(const [name,text] of Object.entries(meshLaunchScriptsV1()))writeIfChanged(join(directory,name),text,0o755);
 {const healed=meshClosureHealV1({directory,source:here});if(healed.action==="healed")notices.push(meshNoticeV1("mesh.closure-healed",{origin:input.originId,count:String(healed.installed.length),files:healed.installed.join(", ")}));else if(healed.action==="source-incomplete")notices.push(meshNoticeV1("mesh.closure-incomplete",{origin:input.originId}));}
 meshInstallLocalGateV1(directory);
 writeIfChanged(join(directory,"runtime"),process.execPath);
 writeIfChanged(join(directory,"origin.json"),`${JSON.stringify({version:1,originId:input.originId,storeRoot:input.storeRoot,worktree:input.worktree??null,source:here})}\n`);
 for(const key of user.keys)try{chmodSync(join(directory,key.file),0o600);}catch{}
 const active=meshActiveHostKeyV1(host.keys,nowMs);
 writeIfChanged(join(directory,"sshd_config"),meshSshdConfigV1({port:policy.port,hostKey:join(directory,active.file),pidFile:join(directory,"sshd.pid"),authorizedKeys:join(directory,"authorized_keys"),user:userInfo().username,platform}));
 notices.push(...meshHardenWindowsV1(directory,[...user.keys,...host.keys].map(key=>key.file).concat(["authorized_keys","known_hosts","sshd_config"]),userInfo().username,platform,input.execute));
 let service="unsupported";
 if(sshd===undefined)notices.push(meshNoticeV1("mesh.sshd-missing",{platform,candidates:meshBinaryCandidatesV1("sshd",platform,null,policy).join(", ")}));
 else if(input.service!==false){const notice=meshInstallServiceV1(directory,platform);if(notice!==undefined)notices.push(notice);service=meshServiceStateV1(platform);}
 const accepted=authorized===""?0:authorized.trimEnd().split("\n").length,knownCount=known===""?0:known.trimEnd().split("\n").length;
 const diagnosis=meshDiagnosisV1({originId:input.originId,identityKey:identity,identityPaths,store:after,nowMs,policy,accepted});
 notices.push(...diagnosis);
 return {service,accepted,known:knownCount,notices,diagnosis,roster:after.roster,revocations:after.revocations,originKeys:after.originKeys,directory};
}

/** 🩻️ The typed notices that say why a machine is out of the mesh, so it is never a guess: `mesh.entry-unsigned` when no identity key exists (naming the path it looked at), `mesh.store-rejected` for roster rows the schema check refused, and `mesh.roster-unusable` when the machine accepts no peer although the store holds roster rows (counting the verdict of every row: `unsigned`, `no-origin-key`, `bad-signature`, `stale`, `revoked`). Empty while the mesh is healthy. */
export function meshDiagnosisV1(input){
 const notices=[],verdicts=meshRosterVerdictsV1(input.store.roster,input.store.revocations,input.nowMs,input.policy,input.store.originKeys),refused=input.store.refused??[];
 if(input.identityKey===undefined)notices.push(meshNoticeV1("mesh.entry-unsigned",{origin:input.originId,path:(input.identityPaths??[]).join(", ")||"-"}));
 if(refused.length>0)notices.push(meshNoticeV1("mesh.store-rejected",{origin:input.originId,count:String(refused.length),reasons:meshReasonSummaryV1(refused.map(row=>row.reason)),first:`${refused[0].name}${refused[0].error===undefined?"":`: ${refused[0].error}`}`}));
 if(input.accepted===0&&(input.store.roster.length>0||refused.length>0))notices.push(meshNoticeV1("mesh.roster-unusable",{origin:input.originId,rows:String(input.store.roster.length),reasons:meshReasonSummaryV1(verdicts.map(row=>row.verdict))}));
 return notices;
}

/** 📮️ The addresses a peer published in its own store row (`origins/<origin>/addresses.json`, carried by the attest path): the IPv4 addresses of its real adapters (not those of the virtual adapter names of the policy) with the time they were observed, or `undefined` without a readable row. */
export function meshStoreAddressesV1(storeRoot,originId,policy=meshPolicyV1){
 const row=readJson(join(storeRoot,"v1","origins",originId,"addresses.json"));
 if(row===undefined||!Array.isArray(row.addresses)||!Number.isInteger(row.observedAtMs))return undefined;
 const virtual=policy.virtualInterfaces.names.map(name=>new RegExp(name,"iu"));
 return {observedAtMs:row.observedAtMs,addresses:row.addresses.filter(item=>item.family==="IPv4"&&typeof item.address==="string"&&/^[0-9.]{7,15}$/u.test(item.address)&&!item.address.startsWith("169.254.")&&!virtual.some(pattern=>pattern.test(String(item.interface??"")))).map(item=>item.address)};
}

/** 🔎️ What holds of the mesh on this machine, read only, as the facts `meshEnrolPlanV1` plans from: the gate is installed, its closure is complete, the keys exist, the own roster entry is fresh, names the keys and the addresses of the adapters and is signed (when an identity key exists), `authorized_keys` and `known_hosts` equal what the roster gives and the service runs. */
export function meshEnrolFactsV1(input){
 const platform=input.platform??meshPlatformV1(),policy=input.policy??meshPolicyV1,nowMs=input.nowMs??Date.now(),directory=input.directory,paths=meshStorePathsV1(input.storeRoot),keys=readJson(join(directory,"keys.json")),entry=readJson(paths.entry(input.originId)),store=meshReadStoreV1(input.storeRoot);
 let text;try{text=readFileSync(join(directory,"mesh.mjs"),"utf8");}catch{}
 let closureComplete=false;
 if(text!==undefined)try{const wanted=gateClosureV1(text,path=>readFileSync(join(directory,...path.split("/")),"utf8"));closureComplete=meshClosureMissingPathsV1(wanted,wanted.filter(path=>existsSync(join(directory,...path.split("/"))))).length===0;}catch{closureComplete=false;}
 const fingerprints=list=>(list??[]).map(key=>key.fingerprint).sort().join(","),current=(file,expected)=>{try{return readFileSync(join(directory,file),"utf8")===expected;}catch{return false;}};
 const gateCommand=meshGateCommandV1(directory,platform),roster={roster:store.roster,revocations:store.revocations,originKeys:store.originKeys,nowMs,policy};
 return {directoryReady:text!==undefined,closureComplete,keysReady:keys!==undefined&&keys.user?.length>0&&keys.host?.length>0,entryFresh:entry!==undefined&&nowMs-entry.wallMs<policy.reach.entryRefreshMilliseconds,entryMatchesKeys:entry!==undefined&&keys!==undefined&&fingerprints(entry.userKeys)===fingerprints(keys.user)&&fingerprints(entry.hostKeys)===fingerprints(keys.host),addressesMatch:entry!==undefined&&JSON.stringify(entry.addresses)===JSON.stringify(meshPublishedAddressesV1(networkInterfaces()).slice(0,8)),authorizedCurrent:current("authorized_keys",meshAuthorizedKeysV1({...roster,gateCommand})),knownHostsCurrent:current("known_hosts",meshKnownHostsV1(roster)),serviceRunning:meshServiceStateV1(platform)==="running",entrySigned:entry?.signature!==undefined||meshIdentityKeyV1(input.worktree)===undefined};
}

/** 🗺️ The reach matrix of `self` read from the store: the roster, the parked origins (`parked.json`), the age of every attestation, and the last probes of `self` (`mesh.json`), through `meshReachMatrixV1`. */
export function meshReachReadV1(input){
 const nowMs=input.nowMs??Date.now(),policy=input.policy??meshPolicyV1,root=join(input.storeRoot,"v1","origins");
 let origins=[];try{origins=readdirSync(root).filter(name=>/^[a-z0-9][a-z0-9-]{0,39}$/u.test(name));}catch{}
 const parked=origins.filter(name=>readJson(join(root,name,"parked.json"))!==undefined),attestAgeMs={};
 for(const name of origins){const attest=readJson(join(root,name,"attest.json"));if(Number.isInteger(attest?.wallMs))attestAgeMs[name]=Math.max(0,nowMs-attest.wallMs);}
 const store=meshReadStoreV1(input.storeRoot);
 return meshReachMatrixV1({self:input.self,origins,roster:store.roster,parked,attestAgeMs,probes:readJson(meshStorePathsV1(input.storeRoot).state(input.self))?.probes??{},nowMs,policy});
}

/** 🔌️ The client of the mesh: runs one gate verb on a peer with the local fleet keys, the fleet `known_hosts` (strict) and the peer's alias, trying the addresses of `meshAddressUnionV1` (the last good one first) in rounds with a doubling connect timeout (`meshConnectTimeoutV1`); `stdin` is streamed to the gate (adopt). Resolves to the exit status, the parsed JSON answer and the error text. */
export function meshCallV1(input){
 const platform=meshPlatformV1(),directory=input.directory??meshDirectoryV1(),ssh=meshBinaryV1("ssh",platform),policy=input.policy??meshPolicyV1;
 if(ssh===undefined)return Promise.resolve({status:127,answer:undefined,error:"ssh missing / ssh fehlt"});
 const keys=(readJson(join(directory,"keys.json"))?.user??[]).slice().sort((left,right)=>right.createdMs-left.createdMs).map(key=>join(directory,key.file));
 const attempt=(address,connectSeconds)=>new Promise(done=>{
  const args=["-F",platform==="windows"?"NUL":"/dev/null",...keys.flatMap(key=>["-i",key]),"-p",String(input.peer.port),"-l",input.peer.user,"-o",`HostKeyAlias=semio-mesh-${input.peer.originId}`,"-o",`UserKnownHostsFile="${join(directory,"known_hosts")}"`,"-o",`GlobalKnownHostsFile=${platform==="windows"?"NUL":"/dev/null"}`,"-o","StrictHostKeyChecking=yes","-o","BatchMode=yes","-o","IdentitiesOnly=yes","-o",`ConnectTimeout=${connectSeconds}`,"-o","ServerAliveInterval=15","-o","ServerAliveCountMax=4","-o","LogLevel=ERROR",address,input.verb,...input.args??[]];
  const child=spawn(ssh,args,{stdio:[input.stdin===undefined?"ignore":"pipe","pipe","pipe"],windowsHide:true}),out=[],err=[];
  const timer=setTimeout(()=>{child.kill("SIGKILL");},(input.timeoutSeconds??policy.commandTimeoutSeconds)*1000),stop=()=>{child.kill("SIGKILL");};
  if(input.signal?.aborted)stop();else input.signal?.addEventListener("abort",stop,{once:true});
  child.stdout.on("data",chunk=>{out.push(chunk);});child.stderr.on("data",chunk=>{err.push(chunk);});
  if(input.stdin!==undefined){child.stdin.on("error",()=>{});input.stdin(child.stdin);}
  child.on("error",error=>{clearTimeout(timer);done({status:127,answer:undefined,error:error.message});});
  child.on("close",status=>{clearTimeout(timer);input.signal?.removeEventListener("abort",stop);const text=Buffer.concat(out).toString("utf8").trim();let answer;try{answer=JSON.parse(text.split("\n").at(-1)??"");}catch{}done({status:status??255,answer,address,error:Buffer.concat(err).toString("utf8").trim().slice(0,300)});});
 });
 const lastFile=join(directory,policy.lastGoodFile),origin=readJson(join(directory,"origin.json")),lastOk=readJson(lastFile)?.[input.peer.originId],addresses=meshAddressUnionV1(input.peer,origin?.storeRoot===undefined?undefined:meshStoreAddressesV1(origin.storeRoot,input.peer.originId,policy),policy,lastOk);
 return (async()=>{
  let last={status:255,answer:undefined,error:"no address / keine Adresse"};
  for(let round=0;round<policy.reach.rounds;round++)for(const address of addresses){
   if(input.signal?.aborted)return last;
   last=await attempt(address,meshConnectTimeoutV1(round,policy));
   if(last.status!==255){if(address!==lastOk)try{writeAtomic(lastFile,`${JSON.stringify({...readJson(lastFile),[input.peer.originId]:address})}\n`);}catch{}return last;}
  }
  return last;
 })();
}

/** 🪪️ The addresses a machine publishes in the roster: the IPv4 addresses of its real adapters (not loopback, not link-local), leaving out virtual adapters (a hypervisor's host-only or switch adapter, a container bridge, a tunnel) by their name or by the hardware address prefix of a virtualization vendor (`virtualInterfaces` of the policy), so no peer is sent to an address that belongs to the machine's own virtual network; a machine that has only virtual adapters publishes those rather than nothing. */
export function meshPublishedAddressesV1(table,policy=meshPolicyV1){
 const names=policy.virtualInterfaces.names.map(pattern=>new RegExp(pattern,"iu")),prefixes=policy.virtualInterfaces.macPrefixes,kept=[],every=[];
 for(const [name,rows] of Object.entries(table)){
  const virtual=names.some(pattern=>pattern.test(name))||(rows??[]).some(row=>typeof row.mac==="string"&&prefixes.some(prefix=>row.mac.toLowerCase().startsWith(prefix)));
  for(const row of rows??[]){
   if(row.family!=="IPv4"||row.internal||row.address.startsWith("169.254."))continue;
   every.push(row.address);if(!virtual)kept.push(row.address);
  }
 }
 const pick=kept.length>0?kept:every;
 return [...new Set(pick)];
}

/** 🔬️ What a login probe says: `ok` when the gate of the peer answered (the key was accepted, whatever the gate said to the verb), else the reason from the failure text of the client: `refused` (nothing listens on the port), `timeout` (no answer or no text), `no-route`, `denied` (the key is not accepted), `host-key`, `no-ssh`, `no-address` or `error`. */
export function meshProbeReasonV1(outcome){
 if(outcome.answer!==undefined)return {ok:true,reason:"login"};
 const error=String(outcome.error??"");
 if(outcome.status===127||/ssh missing/iu.test(error))return {ok:false,reason:"no-ssh"};
 for(const [pattern,reason] of [[/Connection refused/iu,"refused"],[/No route to host|Network is unreachable|Host is down/iu,"no-route"],[/Permission denied/iu,"denied"],[/Host key verification failed|REMOTE HOST IDENTIFICATION/iu,"host-key"],[/no address/iu,"no-address"],[/timed out|timeout/iu,"timeout"]])if(pattern.test(error))return {ok:false,reason};
 return {ok:false,reason:error===""?"timeout":"error"};
}

/** 🗓️ The peers whose login probe is due: every other roster peer never probed, last probed `everyMs` ago or more, or whose back-off (`nextMs` of a failed probe) has run out, the never probed first, then the oldest, at most `batch` of them, so a round of the whole roster is spread over many sidecar rounds. */
export function meshProbeDueV1(input){
 return input.roster.filter(entry=>entry.originId!==input.self).map(entry=>({originId:entry.originId,atMs:input.probes[entry.originId]?.atMs,nextMs:input.probes[entry.originId]?.nextMs})).filter(row=>row.atMs===undefined||(row.nextMs===undefined?input.nowMs-row.atMs>=input.everyMs:input.nowMs>=row.nextMs)).sort((left,right)=>(left.atMs??-1)-(right.atMs??-1)||(left.originId<right.originId?-1:1)).slice(0,input.batch).map(row=>row.originId);
}

/** 📡️ One probe round of this machine: the due peers (`meshProbeDueV1`) get one light `ping` call each, one after the other, no status and no census, stopped at once by `signal`; answers the probes of the roster peers only (a peer that left the roster is dropped) with the time, the verdict and, when it failed, the address tried and the error text. */
export async function meshProbeRoundV1(input){
 const policy=input.policy??meshPolicyV1,call=input.call??meshCallV1,roster=input.roster.filter(entry=>entry.originId!==input.self),next={};
 for(const entry of roster)if(input.probes[entry.originId]!==undefined)next[entry.originId]=input.probes[entry.originId];
 for(const originId of meshProbeDueV1({self:input.self,roster,probes:input.probes,nowMs:input.nowMs,everyMs:policy.probe.everyMilliseconds,batch:policy.probe.batch})){
  if(input.signal?.aborted)break;
  const entry=roster.find(row=>row.originId===originId),outcome=await call({peer:entry,verb:"ping",args:[],directory:input.directory,timeoutSeconds:policy.probe.timeoutSeconds,signal:input.signal}),verdict=meshProbeReasonV1(outcome);
  if(input.signal?.aborted&&!verdict.ok)break;
  const failures=verdict.ok?0:(input.probes[originId]?.failures??0)+1;
  next[originId]={atMs:input.nowMs,ok:verdict.ok,reason:verdict.reason,failures,nextMs:meshProbeNextV1({atMs:input.nowMs,failures,policy}),...verdict.ok||outcome.address===undefined?{}:{address:String(outcome.address).slice(0,64)},...verdict.ok||!outcome.error?{}:{error:String(outcome.error).slice(0,300)}};
 }
 return next;
}

const psRows=platform=>{
 if(platform==="windows")return [];
 const out=run("ps",platform==="macos"?["-axo","pid=,ppid=,uid=,stat=,comm="]:["-eo","pid=,ppid=,uid=,stat=,comm="]);
 return out.stdout.split("\n").map(line=>line.trim().match(/^(\d+)\s+(\d+)\s+(\d+)\s+(\S+)\s+(.+)$/u)).filter(Boolean).map(match=>({pid:Number(match[1]),ppid:Number(match[2]),uid:Number(match[3]),stat:match[4],comm:basename(match[5]).slice(0,128)}));
};
const agentLike=(comm,names)=>names.includes(comm);

/** 📂️ The host capacity directory of the machine (`SEMIO_HOST_CAPACITY_DIRECTORY`, else the per-user cache directory of the platform below `semio/host-capacity`), where the warden keeps its state, suspension journals and pause receipts.
 * @see ../../../../📚️library/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts */
export function meshHostCapacityDirectoryV1(platform=meshPlatformV1(),environment=process.env){
 const home=environment.HOME??environment.USERPROFILE??homedir();
 return environment.SEMIO_HOST_CAPACITY_DIRECTORY??join(platform==="macos"?join(home,"Library","Caches"):platform==="windows"?environment.LOCALAPPDATA??join(home,"AppData","Local"):environment.XDG_CACHE_HOME?.startsWith("/")?environment.XDG_CACHE_HOME:join(home,".cache"),"semio","host-capacity");
}

/** 🪪️ The pids the warden of this machine holds stopped on purpose: every process recorded in the suspension journal (`warden/suspensions/<warden pid>.json`) or in an open pause receipt (`warden/pauses/<pid>.json`) of a warden that lives. The warden's stop is never undone from outside, a journal of a dead warden holds nothing (the next warden adopts it).
 * @see ../../../../📚️library/🏗️build/🌡️host-capacity/🛡️warden/🪪️hold/🟦️.ts */
export function meshWardenHeldV1(platform=meshPlatformV1(),environment=process.env,alive=meshProcessAliveV1){
 const root=join(meshHostCapacityDirectoryV1(platform,environment),"warden"),held=new Set(),list=folder=>{try{return readdirSync(folder).filter(name=>name.endsWith(".json")).map(name=>join(folder,name));}catch{return [];}};
 for(const file of list(join(root,"suspensions"))){
  const journal=readJson(file),owner=Number(basename(file).slice(0,-5));
  if(!Number.isInteger(owner)||owner<1||!alive(owner)||!Array.isArray(journal?.entries))continue;
  for(const entry of journal.entries){if(Number.isInteger(entry?.pid))held.add(entry.pid);for(const member of Array.isArray(entry?.members)?entry.members:[])if(Number.isInteger(member?.pid))held.add(member.pid);}
 }
 for(const file of list(join(root,"pauses"))){
  const receipt=readJson(file);
  if(receipt?.resumedAtMs===undefined&&Number.isInteger(receipt?.subject?.pid)&&Number.isInteger(receipt?.warden?.pid)&&alive(receipt.warden.pid))held.add(receipt.subject.pid);
 }
 return held;
}

/** ⏸️ Every stopped (`T`) process of the user this gate runs as, whatever it is (apps macOS paused under memory pressure, agents, terminal children, repo work): name, parent, how long it has been seen stopped (tracked in `<mesh>/stopped-seen.json`, keyed by pid and name) and whether the warden holds it on purpose (`heldByWarden`); longest stopped first, at most 256. The processes of other users are never listed. Also the zombie (`Z`) processes.
 * @see ./🧬️schema/🔣️.json Process */
export function meshProcessCensusV1(directory,nowMs=Date.now(),platform=meshPlatformV1(),environment=process.env){
 const rows=psRows(platform),seenFile=join(directory,"stopped-seen.json"),seen=readJson(seenFile)??{},next={},uid=process.getuid?.(),held=meshWardenHeldV1(platform,environment);
 const stopped=rows.filter(row=>row.stat.startsWith("T")&&row.pid!==process.pid&&row.pid>1&&row.uid===uid).map(row=>{const key=`${row.pid}:${row.comm}`;next[key]=seen[key]??nowMs;return {pid:row.pid,ppid:row.ppid,comm:row.comm,stoppedForMs:nowMs-next[key],heldByWarden:held.has(row.pid)};}).sort((left,right)=>right.stoppedForMs-left.stoppedForMs||left.pid-right.pid).slice(0,256);
 try{writeAtomic(seenFile,JSON.stringify(next));}catch{}
 return {stopped,zombies:rows.filter(row=>row.stat.startsWith("Z")).map(row=>({pid:row.pid,ppid:row.ppid,comm:row.comm})).slice(0,1024)};
}

/** 🌡️ The memory pressure of this machine, the worse of what the warden last measured (`warden/state.json`, `host.pressure`, when younger than `paused.stateStaleMilliseconds`) and what macOS says (`kern.memorystatus_vm_pressure_level`: 1 normal, 2 warn, 4 critical): `normal`, `warn`, `critical`, or `unknown` when neither answers.
 * @see ./🧬️schema/🔣️.json Policy.paused */
export function meshPressureV1(platform=meshPlatformV1(),nowMs=Date.now(),environment=process.env,policy=meshPolicyV1.paused){
 const order=["normal","warn","critical"],levels=[],state=readJson(join(meshHostCapacityDirectoryV1(platform,environment),"warden","state.json"));
 if(Number.isSafeInteger(state?.atMs)&&nowMs-state.atMs<=policy.stateStaleMilliseconds&&order.includes(state.host?.pressure))levels.push(state.host.pressure);
 if(platform==="macos"){const out=run("sysctl",["-n","kern.memorystatus_vm_pressure_level"],5000),level=Number(out.stdout.trim());if(out.status===0&&[1,2,4].includes(level))levels.push(order[level===1?0:level===2?1:2]);}
 return levels.length===0?"unknown":levels.reduce((worst,level)=>order.indexOf(level)>order.indexOf(worst)?level:worst);
}

/** 🩹️ What to do about the stopped processes of the user at one tick, a pure function shared with the Rust twin through the fixture: nothing is resumed unless the pressure has been `normal` or `warn` for `calmSeconds` (`calm`); a process the warden holds is only reported (`held`); one stopped for less than `minimumStoppedSeconds` is left alone; one resumed `maximumAttempts` times without effect is `exhausted`; between two attempts on one process the wait doubles from `backoffBaseMilliseconds` up to `backoffMaximumMilliseconds` (`waiting`). Answers the pids in the order of the input.
 * @see ./🧬️schema/🔣️.json Policy.paused */
export function meshPausedPlanV1(input,policy=meshPolicyV1.paused){
 const calm=policy.resumeLevels.includes(input.pressure)&&input.calmSinceMs!==null&&input.nowMs-input.calmSinceMs>=policy.calmSeconds*1000,plan={calm,resume:[],held:[],waiting:[],exhausted:[]};
 for(const row of input.stopped){
  if(row.heldByWarden){plan.held.push(row.pid);continue;}
  if(row.stoppedForMs<policy.minimumStoppedSeconds*1000)continue;
  const tried=input.attempts[`${row.pid}:${row.comm}`];
  if(tried!==undefined&&tried.count>=policy.maximumAttempts)plan.exhausted.push(row.pid);
  else if(!calm||tried!==undefined&&input.nowMs<tried.atMs+Math.min(policy.backoffMaximumMilliseconds,policy.backoffBaseMilliseconds*2**(tried.count-1)))plan.waiting.push(row.pid);
  else plan.resume.push(row.pid);
 }
 return plan;
}

/** 🛟️ One tick of the worker-local self-heal, which works without any coordinator: reads the pressure and the census, plans ({@link meshPausedPlanV1}), sends SIGCONT to the processes of the user macOS (or anyone) stopped that the warden does not hold, with back-off per process, and answers one typed event per resumed, failed or exhausted process (also appended to `<mesh>/paused-heal.jsonl`). `state` (`calmSinceMs`, `attempts`, `reported`) lives in the caller between ticks.
 * @see ./🧬️schema/🔣️.json Policy.paused */
export function meshPausedHealV1(directory,state,options={}){
 const policy=options.policy??meshPolicyV1.paused,platform=options.platform??meshPlatformV1(),nowMs=options.nowMs??Date.now(),environment=options.environment??process.env;
 const census=(options.census??(()=>meshProcessCensusV1(directory,nowMs,platform,environment)))(),pressure=(options.pressure??(()=>meshPressureV1(platform,nowMs,environment,policy)))(),kill=options.kill??((pid,signal)=>{try{process.kill(pid,signal);return true;}catch{return false;}});
 state.calmSinceMs=policy.resumeLevels.includes(pressure)?state.calmSinceMs??nowMs:null;
 state.attempts??={};state.reported??={};
 const live=new Set(census.stopped.map(row=>`${row.pid}:${row.comm}`));
 for(const key of Object.keys(state.attempts))if(!live.has(key))delete state.attempts[key];
 for(const key of Object.keys(state.reported))if(!live.has(key))delete state.reported[key];
 const plan=meshPausedPlanV1({nowMs,pressure,calmSinceMs:state.calmSinceMs,stopped:census.stopped,attempts:state.attempts},policy),row=pid=>census.stopped.find(item=>item.pid===pid),events=[];
 const say=(outcome,key,item,params)=>{const event={version:1,atMs:nowMs,outcome,pid:item.pid,comm:item.comm,pressure,notice:meshNoticeV1(key,{name:item.comm,pid:item.pid,pressure,...params})};events.push(event);appendLine(join(directory,"paused-heal.jsonl"),event);};
 for(const pid of plan.resume){
  const item=row(pid),key=`${pid}:${item.comm}`,count=(state.attempts[key]?.count??0)+1;
  state.attempts[key]={count,atMs:nowMs};
  if(kill(pid,"SIGCONT"))say("resumed","paused.resumed",item,{seconds:Math.floor(item.stoppedForMs/1000),attempt:count});
  else say("failed","paused.failed",item,{attempt:count});
 }
 for(const pid of plan.exhausted){const item=row(pid),key=`${pid}:${item.comm}`;if(state.reported[key]===undefined){state.reported[key]=nowMs;say("exhausted","paused.exhausted",item,{attempts:state.attempts[key].count});}}
 return {pressure,plan,events};
}

/** 🪦️ How many orphans of the allow-listed child scripts (`end-orphans` would end) this machine holds; 0 without a worktree or a process table. */
export function meshOrphanCountV1(platform=meshPlatformV1()){
 const worktree=entryManifest(platform)?.worktree;
 try{return typeof worktree==="string"?meshOrphanRowsV1(orphanCandidates(platform),worktree).length:0;}catch{return 0;}
}

const entryManifest=platform=>readJson(join(meshEntryDirectoryV1(process.env,platform),"entry.json"));
/** 🪪️ The pid of the replica daemon: macOS asks launchd; Linux and Windows read the single-instance lock of the worktree and answer only the pid of the process that wrote it (`holderAliveV1`: pid and creation time, never the bare pid), because the lock of a daemon that was killed stays behind and Windows gives its pid to another process, so a stale pid read as a daemon that a restart could not change.
 * @see ./🧬️schema/🔣️.json `Policy.restart` */
const replicaPid=platform=>{
 if(platform==="macos"){const out=run("launchctl",["print",`gui/${userInfo().uid}/${meshPolicyV1.replica.macos}`]);const match=out.stdout.match(/\bpid = (\d+)/u);return match===null?null:Number(match[1]);}
 return daemonPidV1(platform);
};

/** 🫀️ The pid of the daemon that holds the single-instance lock of the worktree and lives, `null` without one; on every platform (on macOS `replicaPid` is the pid of the launchd job, which a warm restart keeps). */
const daemonPidV1=platform=>{
 const worktree=entryManifest(platform)?.worktree,lock=worktree===undefined?undefined:holderOfLockV1(join(worktree,".cache","f","daemon.lock"));
 return lock?.alive===true?lock.pid:null;
};

const restartRequestFileV1=platform=>join(meshEntryDirectoryV1(process.env,platform),"restart-request.json");

/** 📨️ Asks the running daemon of this machine for a warm restart (`RestartRequest` of the supervisor schema, written by a rename); `false` without an installed entry directory or when it cannot be written.
 * @see ../../🛟️supervisor/🧬️schema/🔣️.json `RestartRequest` */
export function meshRequestRestartV1(platform=meshPlatformV1(),nowMs=Date.now()){
 try{
  if(!existsSync(join(meshEntryDirectoryV1(process.env,platform),"entry.json")))return false;
  writeAtomic(restartRequestFileV1(platform),`${JSON.stringify({version:1,atMs:nowMs,by:"fleet-gate",reason:"restart-replica"})}\n`);
  return true;
 }catch{return false;}
}

/** 🥾️ The pid of the boot stage that supervises the replica (`pid` of the `state.json` it rewrites every 10 s), answered only while that state is younger than `meshPolicyV1.restart.stageFreshMilliseconds` and the pid lives: the process a restart has to end when no daemon lives at all, because then the stage waits out its backoff and a restart of "the daemon" has nothing to end. */
const bootStagePid=(platform,nowMs=Date.now())=>{
 const state=readJson(join(meshEntryDirectoryV1(process.env,platform),"state.json")),pid=state?.pid;
 return Number.isInteger(pid)&&pid>0&&pid!==process.pid&&nowMs-Number(state.wallMs)<meshPolicyV1.restart.stageFreshMilliseconds&&meshProcessAliveV1(pid)?pid:null;
};

/** 🩺️ Why a restart brought no daemon up, from the state of the boot stage (phase, the last outcome and the reason), in both languages, so the operator reads the cause in the answer instead of an unchanged pid. */
export function meshRestartFailureV1(before,after,platform=meshPlatformV1(),windowSeconds=meshPolicyV1.restart.confirmAttempts*meshPolicyV1.restart.confirmIntervalMilliseconds/1000){
 const state=readJson(join(meshEntryDirectoryV1(process.env,platform),"state.json")),last=Array.isArray(state?.attempts)?state.attempts.at(-1)?.outcome:undefined,phase=String(state?.phase??"unknown"),reason=String(state?.reason??"").slice(0,300);
 const detail=`boot phase ${phase}${last===undefined?"":`, last outcome ${String(last).slice(0,120)}`}${reason===""?"":`, ${reason}`}`;
 return `no replica daemon lives ${windowSeconds} s after the restart (pid before ${before??"none"}, after ${after??"none"}): ${detail} / kein Replika-Daemon läuft ${windowSeconds} s nach dem Neustart (PID vorher ${before??"keine"}, nachher ${after??"keine"}): Boot-Phase ${phase}${last===undefined?"":`, letztes Ergebnis ${String(last).slice(0,120)}`}${reason===""?"":`, ${reason}`}`;
}

/** 🗄️ What a rebaseline kept of this worktree under `.cache/f/lost/<hlc>/...` (`Policy.lost`): rounds, files, bytes and the first `samples` paths with their size, walked breadth first and bounded by `maximumEntries`; `null` without the directory.
 * @see ./🧬️schema/🔣️.json `DaemonFacts.lost` */
export function meshLostFactsV1(worktree,policy=meshPolicyV1.lost){
 if(typeof worktree!=="string")return null;
 const root=join(worktree,...policy.directory.split("/"));let rounds;
 try{rounds=readdirSync(root,{withFileTypes:true}).filter(entry=>entry.isDirectory());}catch{return null;}
 const sample=[];let files=0,bytes=0,seen=0,truncated=false;
 const queue=rounds.map(entry=>[join(root,entry.name),entry.name]);
 while(queue.length>0&&!truncated){
  const [directory,relative]=queue.shift();let entries;
  try{entries=readdirSync(directory,{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   if(++seen>policy.maximumEntries){truncated=true;break;}
   const path=join(directory,entry.name),shown=`${relative}/${entry.name}`;
   if(entry.isDirectory()){queue.push([path,shown]);continue;}
   let size=0;try{size=lstatSync(path).size;}catch{}
   files++;bytes+=size;if(sample.length<policy.samples)sample.push({path:shown.slice(0,240),bytes:size});
  }
 }
 return {rounds:rounds.length,files,bytes,truncated,sample};
}

/** 🔌️ Turns the replica of this worktree on again (`sync-on`): removes the pause switch `.cache/f/sync.json` (`Policy.sync`), which the running daemon notices on its next pass; answers whether it was paused.
 * @see ../../🟦️.ts `setSyncEnabledV1` */
export function meshSyncOnV1(platform=meshPlatformV1()){
 const worktree=entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const file=join(worktree,...meshPolicyV1.sync.file.split("/")),switchFile=readJson(file);
 if(switchFile===undefined)return {was:"on"};
 rmSync(file,{force:true});
 return {was:switchFile.enabled===false?"off":"on"};
}

/** 🔇️ Pauses the replica of this worktree (`sync-off`): writes the pause switch `.cache/f/sync.json` (`Policy.sync`) the way `setSyncEnabledV1` does, so the running daemon neither follows nor publishes from its next pass; answers whether it was paused already. The twin of `sync-on`.
 * @see ../../🟦️.ts `setSyncEnabledV1` */
export function meshSyncOffV1(platform=meshPlatformV1()){
 const worktree=entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const file=join(worktree,...meshPolicyV1.sync.file.split("/")),was=readJson(file)?.enabled===false?"off":"on";
 if(was==="off")return {was};
 mkdirSync(dirname(file),{recursive:true});
 const temporary=`${file}.${process.pid}.tmp`;
 writeFileSync(temporary,JSON.stringify({version:1,enabled:false,intent:"deliberate"}));renameSync(temporary,file);
 return {was};
}

/** 🩻️ What the files of the worktree (`.cache/f`) say about the daemon child while it hangs or loads, structured and without any log text (`DaemonFacts` of the schema): the beat of the daemon (phase, activity, event-loop lag, turns, age), whether it declared itself ready, the single-instance lock (pid, alive), the age of the health and status records, the size and age of the state checkpoint and write-ahead log (a daemon that loads hundreds of megabytes is busy, not blocked), the markers of a resync (`rebaseline.json`, `resynced.json`). Every file is read locally and bounded; `null` while the machine has no worktree. */
export function meshDaemonFactsV1(worktree,nowMs=Date.now(),alive=holderAliveV1){
 if(typeof worktree!=="string")return null;
 const base=join(worktree,".cache","f"),age=at=>Number.isFinite(at)?Math.max(0,Math.floor(nowMs-at)):null,small=text=>typeof text==="string"?text.slice(0,64):null;
 const file=name=>{try{const info=statSync(join(base,name));return {bytes:info.size,ageMs:age(info.mtimeMs)};}catch{return null;}};
 const beat=readJson(join(base,"boot","beat.json")),ready=readJson(join(base,"boot","ready.json")),lock=readLockV1(join(base,"daemon.lock")),lockAge=file("daemon.lock")?.ageMs,health=readJson(join(base,"health.json")),sync=readJson(join(base,"sync.json"));
 return {
  beat:beat===undefined?null:{phase:small(beat.phase),activity:small(beat.activity),step:small(beat.step),lagMs:Number.isFinite(beat.lagMs)?Math.floor(beat.lagMs):null,turns:Number.isInteger(beat.turns)?beat.turns:null,pid:Number.isInteger(beat.pid)?beat.pid:null,ageMs:age(beat.wallMs),startedAgeMs:age(beat.startedMs)},
  ready:ready===undefined?null:{pid:Number.isInteger(ready.pid)?ready.pid:null,waiting:ready.waiting===true},
  lock:lock===undefined?null:{pid:Number.isInteger(lock.pid)?lock.pid:null,alive:Number.isInteger(lock.pid)&&alive({pid:lock.pid,startMs:lock.startMs},{ageMs:lockAge??undefined}),startedAgeMs:age(lock.startMs)},
  health:health===undefined?null:{pid:Number.isInteger(health.pid)?health.pid:null,code:small(health.code)?.slice(0,12)??null,failures:Array.isArray(health.failures)?health.failures.length:0,bytes:file("health.json")?.bytes??null,ageMs:file("health.json")?.ageMs??null},
  status:file("replica-status.json"),
  checkpoint:file("state.ckp"),
  journal:file("state.wal"),
  resync:{rebaseline:file(join("boot","rebaseline.json"))!==null,resynced:file(join("boot","resynced.json"))!==null},
  sync:sync===undefined?null:{enabled:typeof sync.enabled==="boolean"?sync.enabled:null,intent:sync.intent==="deliberate"||sync.intent==="temporary"?sync.intent:null,ageMs:file("sync.json")?.ageMs??null},
  lost:meshLostFactsV1(worktree)
 };
}

/** 🥾️ What the boot program of this machine knows about itself, as structured fields only (`BootStatus` of the schema): its own `state.json` (phase, source, digest, reason, attempts, next try, the step it is in, its age), the health gate of the native binary, the digest of the installed native sources and whether the daemon child it runs is alive with its age. */
export function meshBootStatusV1(platform=meshPlatformV1(),nowMs=Date.now()){
 const entry=meshEntryDirectoryV1(process.env,platform),state=readJson(join(entry,"state.json")),gate=readJson(join(entry,"native","gate.json")),file=join(entry,"native",platform==="windows"?"repo.exe":"repo");
 const age=at=>Number.isFinite(at)?Math.max(0,nowMs-at):null,limit=text=>typeof text==="string"?text.slice(0,200):"";
 let native=null;try{const info=statSync(file);let digest=null;try{const held=readFileSync(join(entry,"native","repo.digest"),"utf8").trim();digest=/^[a-f0-9]{64}$/u.test(held)?held:null;}catch{}native={bytes:info.size,mtimeMs:Math.floor(info.mtimeMs),sourceDigest:digest};}catch{}
 return {
  state:state===undefined?null:{phase:String(state.phase),source:state.source??null,digest:state.digest??null,reason:limit(state.reason),attempts:Array.isArray(state.attempts)?state.attempts.length:0,lastOutcome:Array.isArray(state.attempts)&&state.attempts.length>0?limit(state.attempts.at(-1).outcome):null,nextMs:state.nextMs??null,step:state.step??null,stepAgeMs:age(state.stepSinceMs),bootVersion:state.bootVersion??null,startedAgeMs:age(state.startedMs),ageMs:age(state.wallMs)},
  gate:gate===undefined?null:{ok:gate.ok===true,sha256:gate.sha256??null,reason:limit(gate.reason),ageMs:age(gate.atMs)},
  native,
  daemon:state?.child==null?null:{pid:state.child.pid??null,alive:holderAliveV1({pid:state.child.pid}),ageMs:age(state.child.startedMs),native:state.child.native===true},
  stall:(()=>{const row=readJson(join(entry,"stall.json"));return row===undefined?null:{pid:row.pid??null,stalledMs:row.stalledMs??null,step:row.step??null,stepAgeMs:row.stepAgeMs??null,ageMs:age(row.atMs)};})(),
  shim:(()=>{try{const file=join(entry,"shim.txt"),info=statSync(file);return {text:readFileSync(file,"utf8").trim().split("\n").at(-1).slice(0,400),ageMs:Math.floor(age(info.mtimeMs))};}catch{return null;}})(),
  engine:(()=>{try{return readFileSync(join(entry,"engine"),"utf8").trim()||"auto";}catch{return "auto";}})(),
  exits:Array.isArray(state?.attempts)?state.attempts.slice(-3).map(row=>limit(row.outcome).slice(0,120)):[],
  facts:meshDaemonFactsV1(entryManifest(platform)?.worktree,nowMs)
 };
}

/** 📜️ The answer of the read-only gate verb `log`: of every file of the closed list of `Policy.log` (the service log of the platform, the files of the entry directory, the small state files of `.cache/f` of the worktree) its size, age and last whole lines (`null` when missing or unreadable), read through one descriptor and bounded by `tailBytes`, `tailLines` and `lineCharacters`; nothing else is read and nothing is written.
 * @see ./🧬️schema/🔣️.json GateLog */
export function meshLogV1(platform=meshPlatformV1(),nowMs=Date.now(),policy=meshPolicyV1.log,home=homedir()){
 const entry=meshEntryDirectoryV1(process.env,platform),worktree=entryManifest(platform)?.worktree,service=policy.service[platform],status=policy.statusService?.[platform];
 const sources=[...service===undefined?[]:[["service",join(home,...service)]],...status===undefined?[]:[["worker-status",join(home,...status)]],...policy.entryFiles.map(name=>[name,join(entry,name)]),...(policy.meshFiles??[]).map(name=>[name,join(meshDirectoryV1(process.env,platform),name)]),...typeof worktree==="string"?policy.worktreeFiles.map(name=>[name,join(worktree,".cache","f",...name.split("/"))]):[]];
 const files=sources.map(([name,file])=>{
  let handle;
  try{
   handle=openSync(file,fsConstants.O_RDONLY|(fsConstants.O_NONBLOCK??0));
   const info=fstatSync(handle);if(!info.isFile())return {name,bytes:null,ageMs:null,tail:null};
   const length=Math.min(info.size,policy.tailBytes),buffer=Buffer.alloc(length);readSync(handle,buffer,0,length,info.size-length);
   const lines=buffer.toString("utf8").split("\n");if(length<info.size)lines.shift();
   while(lines.length>0&&lines.at(-1)==="")lines.pop();
   return {name,bytes:info.size,ageMs:Math.max(0,Math.floor(nowMs-info.mtimeMs)),tail:lines.slice(-policy.tailLines).map(line=>line.slice(0,policy.lineCharacters))};
  }catch{return {name,bytes:null,ageMs:null,tail:null};}
  finally{if(handle!==undefined)try{closeSync(handle);}catch{}}
 });
 return {version:1,platform,wallMs:nowMs,files};
}

/** 🛂️ The answer of the read-only gate verb `service` (`serviceReportV1` of `🩺️service`): the launchd jobs or systemd user units, the fleet host binaries and the TCC lines that `Policy.serviceReport` names, each read through the spawn helper of the gate with the timeout of its part, on Linux through the user bus of `meshUserBusEnvironmentV1`; no argument, no request, nothing written. `ports` replace the home folder, the spawn helper and the environment in tests.
 * @see ./🧬️schema/🔣️.json GateService */
export function meshServiceV1(platform=meshPlatformV1(),nowMs=Date.now(),ports={}){
 return serviceReportV1({platform,nowMs,policy:meshPolicyV1.serviceReport,home:ports.home??homedir(),uid:userInfo().uid,run:ports.run??run,environment:Object.hasOwn(ports,"environment")?ports.environment:platform==="linux"?meshUserBusEnvironmentV1():process.env});
}

/** 📂️ The answer of the gate verb `listing`: the children of the directories `{dirs}` of the stdin JSON below the worktree of this machine (`lostListV1`), bounded and resumable through `rest`; nothing is written.
 * @see ./🧬️schema/🔣️.json `Policy.lost` */
export async function meshListingV1(stream,platform=meshPlatformV1(),policy=meshPolicyV1.lost){
 const worktree=entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const input=await lostReadJsonV1(stream,policy.maximumInputBytes),dirs=Array.isArray(input.dirs)?input.dirs.filter(dir=>typeof dir==="string"):[""];
 const result=lostListV1(worktree,dirs,policy);
 return {...result,notice:meshNoticeV1("lost.listed",{directories:result.rows.length,entries:result.entries,rest:result.rest.length})};
}

/** 🧺️ The answer of the gate verb `sweep-lost`: moves the files `{rows}` of the stdin JSON under `<worktree>/.cache/f/lost/<stamp>/` (`lostSweepV1`, `stamp` defaults to the time and `sweep`), so a rebaseline finds none of them as a path the mesh never saw.
 * @see ./🧬️schema/🔣️.json `Policy.lost` */
export async function meshSweepLostV1(stream,platform=meshPlatformV1(),policy=meshPolicyV1.lost,nowMs=Date.now()){
 const worktree=entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const input=await lostReadJsonV1(stream,policy.maximumInputBytes),report=lostSweepV1(worktree,typeof input.stamp==="string"?input.stamp:`${nowMs}-sweep`,Array.isArray(input.rows)?input.rows:[],policy);
 return {...report,notice:meshNoticeV1("lost.swept",{moved:report.moved,bytes:report.bytes,directory:report.directory,missing:report.missing,changed:report.changed,exists:report.exists,refused:report.refused,failed:report.failed})};
}

/** 📖️ The answer of the gate verb `read`: the files `{paths}` of the stdin JSON below the worktree of this machine, whole and read-only (`lostReadV1`: path, size, modification time, sha256, base64), bounded per call, per file and in all, `rest` names the paths left; nothing is written.
 * @see ./🧬️schema/🔣️.json `Policy.lost` */
export async function meshReadV1(stream,platform=meshPlatformV1(),policy=meshPolicyV1.lost){
 const worktree=entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const input=await lostReadJsonV1(stream,policy.maximumInputBytes),result=lostReadV1(worktree,Array.isArray(input.paths)?input.paths.filter(path=>typeof path==="string"):[],policy);
 return {...result,notice:meshNoticeV1("lost.read",{files:result.rows.filter(row=>row.error===undefined).length,bytes:result.bytes,refused:result.rows.filter(row=>row.error!==undefined).length,rest:result.rest.length})};
}

/** 🗃️ The answer of the read-only gate verb `lost`: what the replica and `sweep-lost` set aside under `.cache/f/lost` of the worktree of this machine, the one place below the protected `.cache` the gate looks into. `{op:"list",sinceMs,after,limit}` (the default) lists the rounds (`lostRoundsV1`), `{op:"read",rounds}` reads named rounds (`lostRoundReadV1`), `{op:"entries",sinceMs,after,limit}` lists the older children that are no rounds (`lostEntriesV1`), `{op:"tree",entry}` the files below one of them (`lostTreeV1`) and `{op:"fetch",files:[{entry,path}]}` reads named files of them (`lostFilesReadV1`), all within the limits of `read`; nothing is written and no link is followed.
 * @see ./🧬️schema/🔣️.json `Policy.lost` */
export async function meshLostV1(stream,platform=meshPlatformV1(),policy=meshPolicyV1.lost){
 const worktree=entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const input=await lostReadJsonV1(stream,policy.maximumInputBytes),op=input.op??"list";
 if(!["list","read","entries","tree","fetch"].includes(op))throw Error(`op must be list, read, entries, tree or fetch / op muss list, read, entries, tree oder fetch sein: ${String(op).slice(0,40)}`);
 const page={sinceMs:input.sinceMs,after:input.after,limit:input.limit},count=rows=>rows.filter(row=>row.error===undefined).length;
 if(op==="read"){
  const result=lostRoundReadV1(worktree,Array.isArray(input.rounds)?input.rounds.filter(round=>typeof round==="string"):[],policy);
  return {...result,notice:meshNoticeV1("lost.rounds-read",{files:count(result.rows),bytes:result.bytes,refused:result.rows.length-count(result.rows),rest:result.rest.length})};
 }
 if(op==="entries"){
  const result=lostEntriesV1(worktree,page,policy);
  return {...result,notice:meshNoticeV1("lost.entries-listed",{entries:result.rows.length,directory:policy.directory})};
 }
 if(op==="tree"){
  const result=lostTreeV1(worktree,input.entry,policy);
  return {...result,notice:meshNoticeV1("lost.tree-listed",{files:result.rows.length,entry:result.entry,truncated:result.truncated?1:0})};
 }
 if(op==="fetch"){
  const result=lostFilesReadV1(worktree,Array.isArray(input.files)?input.files.filter(row=>row!==null&&typeof row==="object"):[],policy);
  return {...result,notice:meshNoticeV1("lost.files-read",{files:count(result.rows),bytes:result.bytes,refused:result.rows.length-count(result.rows),rest:result.rest.length})};
 }
 const result=lostRoundsV1(worktree,page,policy);
 return {...result,notice:meshNoticeV1("lost.rounds-listed",{rounds:result.rows.length,directory:policy.directory})};
}

/** 🧱️ The `boot` and `disk` blocks of `status`, computed in a child process of this program (`parts`) that is killed after `partsMilliseconds` (or `SEMIO_FLEET_MESH_PARTS_MS`): a file call that blocks for ever (a wedged mounted image, a dead volume) can never be interrupted from inside the process, so it must not take the answer of the gate, or the check of a new gate that the boot program runs on the spot, with it. A block the child did not deliver is null and `blocked` names its step and why; the blocks it delivered stay. */
export function meshStatusPartsV1(directory,platform,nowMs,partsMilliseconds=meshPolicyV1.disk.partsMilliseconds){
 const run=spawnSync(process.execPath,[fileURLToPath(import.meta.url),"parts",String(nowMs)],{encoding:"utf8",timeout:Number(process.env.SEMIO_FLEET_MESH_PARTS_MS)>0?Number(process.env.SEMIO_FLEET_MESH_PARTS_MS):partsMilliseconds,killSignal:"SIGKILL",windowsHide:true,maxBuffer:8*1024*1024,env:{...process.env,SEMIO_FLEET_MESH_DIR:directory}}),rows={};
 let at;for(const line of (run.stdout??"").split("\n"))try{const row=JSON.parse(line);if(row.part==="boot"||row.part==="disk")rows[row.part]=row.value;else if(row.part==="at")at=row.value;}catch{}
 const missing=["boot","disk"].find(part=>rows[part]===undefined);
 if(missing===undefined)return {boot:rows.boot,disk:rows.disk,blocked:null};
 const timedOut=run.error?.code==="ETIMEDOUT"||run.signal==="SIGKILL"||run.signal==="SIGTERM";
 return {boot:rows.boot??null,disk:rows.disk??null,blocked:{path:at??null,kind:at===undefined?null:meshPathKindV1(at),flags:at===undefined?null:meshPathFlagsV1(at,platform),open:at===undefined?null:meshPathOpenV1(at),step:missing,reason:(timedOut?`no answer within ${Math.round(partsMilliseconds/1000)} s (a blocking file call?)${at===undefined?"":`, last path ${at}`}`:`the child ended: exit ${run.status}${run.error?`, ${run.error.message}`:""}`).slice(0,200)}};
}

/** 🗂️ The mount table below the home folder, the worktree and `/Volumes`, from `mount` run in a killable child of its own (it reads the kernel table and never touches a mount); `null` when it did not answer in `mountsMilliseconds`, ended badly or the platform has no `mount`. */
export function meshMountsV1(platform=meshPlatformV1(),worktree){
 if(platform==="windows")return null;
 const run=spawnSync("mount",[],{encoding:"utf8",timeout:meshPolicyV1.disk.mountsMilliseconds,killSignal:"SIGKILL",windowsHide:true,maxBuffer:4*1024*1024});
 if(run.status!==0||typeof run.stdout!=="string")return null;
 const roots=[homedir(),"/Volumes","/",...worktree===undefined?[]:[worktree]],rows=[];
 for(const line of run.stdout.split("\n")){
  const match=/^(.+?) on (.+?) (?:\(([^,)]+)[,)]|type (\S+))/u.exec(line);if(match===null)continue;
  const path=match[2],type=(match[3]??match[4]??"").trim();
  if(path==="/"||roots.some(root=>root!=="/"&&(path===root||path.startsWith(`${root}/`))))rows.push({device:match[1].slice(0,120),path:path.slice(0,240),type:type.slice(0,40)});
 }
 return rows.slice(0,64);
}

/** 🔎️ What `lstat` of `path` answers, asked in a killable child of its own (`kind`): `file`, `directory`, `symlink`, `fifo`, `socket`, `device`, `missing`, `error`, or `no-answer` when the child had to be killed too. */
export function meshPathKindV1(path){
 const run=spawnSync(process.execPath,[fileURLToPath(import.meta.url),"kind",path],{encoding:"utf8",timeout:meshPolicyV1.disk.kindMilliseconds,killSignal:"SIGKILL",windowsHide:true});
 const answer=(run.stdout??"").trim();
 return run.status===0&&["file","directory","symlink","fifo","socket","device","missing","error"].includes(answer)?answer:"no-answer";
}

/** 🏷️ The BSD file flags of `path` (`stat -f %Sf`, asked in a killable child of its own; `dataless` names a file whose content lives only in iCloud, `none` no flags), `null` off macOS, when the child did not answer in `kindMilliseconds` or failed. */
export function meshPathFlagsV1(path,platform=meshPlatformV1()){
 if(platform!=="macos")return null;
 const run=spawnSync("stat",["-f","%Sf",path],{encoding:"utf8",timeout:meshPolicyV1.disk.kindMilliseconds,killSignal:"SIGKILL",windowsHide:true}),answer=(run.stdout??"").trim();
 return run.status===0&&answer!==""?(answer==="-"?"none":answer.slice(0,80)):null;
}

/** 🚪️ Whether the first byte of `path` can be read, asked in a killable child of its own (`open`) that is killed after `openMilliseconds`: `opens`, `denied` (EPERM or EACCES: a consent or permission refusal), `missing`, `error`, or `blocked` when the open or read did not return in time (a file that is fetched from the network, a FIFO, a dead mount). */
export function meshPathOpenV1(path){
 const run=spawnSync(process.execPath,[fileURLToPath(import.meta.url),"open",path],{encoding:"utf8",timeout:meshPolicyV1.disk.openMilliseconds,killSignal:"SIGKILL",windowsHide:true}),answer=(run.stdout??"").trim();
 if(run.error?.code==="ETIMEDOUT"||run.signal==="SIGKILL"||run.signal==="SIGTERM")return "blocked";
 return run.status===0&&["opens","denied","missing","error"].includes(answer)?answer:"error";
}

/** 📊️ The answer of the gate verb `status`. */
export function meshGateStatusV1(directory,platform=meshPlatformV1(),nowMs=Date.now(),partsMilliseconds=meshPolicyV1.disk.partsMilliseconds){
 let diskFreeBytes=null;try{diskFreeBytes=statfsFreeBytesSyncV1(homedir());}catch{}
 const parts=meshStatusPartsV1(directory,platform,nowMs,partsMilliseconds);
 return {version:1,platform,wallMs:nowMs,uptimeSeconds:Math.floor(uptime()),load:Math.round(loadavg()[0]*100)/100,diskFreeBytes,bootVersion:entryManifest(platform)?.bootVersion??null,replicaPid:replicaPid(platform),boot:parts.boot,disk:parts.disk,blocked:parts.blocked,mounts:meshMountsV1(platform,entryManifest(platform)?.worktree),orphans:meshOrphanCountV1(platform),...meshProcessCensusV1(directory,nowMs,platform)};
}

const sleep=milliseconds=>new Promise(done=>{setTimeout(done,milliseconds);});

/** 🧭️ The bytes of the rebaseline marker the replica reads (`markRebaselineAtV1`): `{version,sequence,atMs,by,reason}` as compact JSON.
 * @see ./🧬️schema/🔣️.json `Policy.rebaseline`
 * @see ../../🟦️.ts `markRebaselineAtV1` */
export const meshRebaselineMarkerV1=(atMs,policy=meshPolicyV1)=>JSON.stringify({version:1,sequence:0,atMs,by:policy.rebaseline.by,reason:policy.rebaseline.reason});

/** 🔄️ Makes this worktree receive-only until it caught up with the mesh (`rebaseline`), or takes the marker away again while no catch-up finished (`rebaseline cancel`): the marker is written atomically, then the replica restarts so the daemon boots receive-only; files differing from the mesh head are kept under `.cache/f/lost/` by the replica. */
export function meshRebaselineV1(cancel,platform=meshPlatformV1(),nowMs=Date.now(),restart=meshRestartReplicaV1){
 const worktree=entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const marker=join(worktree,...meshPolicyV1.rebaseline.file.split("/")),resynced=existsSync(join(worktree,...meshPolicyV1.rebaseline.resyncedFile.split("/"))),there=existsSync(marker);
 if(cancel){
  if(!there)return {cancelled:false,reason:resynced?"lifted":"absent"};
  rmSync(marker,{force:true});
  return {cancelled:true,restarted:restart(platform)};
 }
 if(there)return {marked:true,already:true,restarted:restart(platform)};
 mkdirSync(dirname(marker),{recursive:true});
 const temp=`${marker}.${process.pid}.tmp`;writeFileSync(temp,meshRebaselineMarkerV1(nowMs));renameSync(temp,marker);
 return {marked:true,already:false,restarted:restart(platform)};
}

/** ▶️ Resumes the named processes (SIGCONT) when they are stopped processes of the user of this gate that the warden does not hold on purpose: a pid that is not in the census (not stopped, gone or of another user) is `refused`, one the warden holds is listed as `held` and left stopped.
 * @see ./🧬️schema/🔣️.json Policy.paused */
export function meshResumeV1(directory,pids,platform=meshPlatformV1(),policy=meshPolicyV1,environment=process.env,kill=(pid,signal)=>process.kill(pid,signal)){
 const census=meshProcessCensusV1(directory,Date.now(),platform,environment),resumed=[],refused=[],held=[];
 for(const pid of pids.map(Number)){
  const row=census.stopped.find(item=>item.pid===pid);
  if(row===undefined){refused.push(pid);continue;}
  if(row.heldByWarden){held.push(pid);continue;}
  try{kill(pid,"SIGCONT");resumed.push({pid,comm:row.comm});}catch{refused.push(pid);}
 }
 return {resumed,refused,held};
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

/** 🪦️ The processes that are orphans of an allow-listed child script or of a unit-cache upload worker (`policy.uploader`: its `--parent` has ended, or it has no parent and outlived `maximumAgeSeconds`): reparented to init (`ppid` 1), older than `minimumAgeSeconds` and, for a child script, with exactly the arguments `<interpreter> <worktree>/<allowed path> <worktree>`; a prefix, a longer line or another script never matches. Pure.
 * @see ./🧬️schema/🔣️.json Policy.orphans */
export function meshOrphanRowsV1(rows,worktree,policy=meshPolicyV1.orphans,alive=meshProcessAliveV1){
 const scripts=new Set(policy.allowList.map(path=>join(worktree,...path.split("/")))),worker=policy.uploader;
 return rows.filter(row=>{
  if(row.ppid!==1||row.etimeSeconds<policy.minimumAgeSeconds)return false;
  const words=row.args.trim().split(/\s+/u);
  if(words.length===3&&scripts.has(words[1])&&words[2]===worktree)return true;
  if(worker===undefined||!` ${row.args} `.includes(` ${worker.marker} `))return false;
  const at=words.indexOf(worker.parentFlag),parent=at<0?NaN:Number(words[at+1]);
  return Number.isSafeInteger(parent)&&parent>0?!alive(parent):row.etimeSeconds>worker.maximumAgeSeconds;
 });
}

/** 👪️ Whether a process lives (signal 0 probes without sending). */
export function meshProcessAliveV1(pid){try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}}

const elapsedSeconds=text=>{
 const match=text.match(/^(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+)$/u);
 return match===null?0:Number(match[1]??0)*86400+Number(match[2]??0)*3600+Number(match[3])*60+Number(match[4]);
};
const orphanCandidates=platform=>{
 if(platform==="windows")return [];
 const out=run("ps",[platform==="macos"?"-axo":"-eo","pid=,ppid=,etime=,args="]);
 return out.stdout.split("\n").map(line=>line.trim().match(/^(\d+)\s+(\d+)\s+(\S+)\s+(.+)$/u)).filter(Boolean).map(match=>({pid:Number(match[1]),ppid:Number(match[2]),etimeSeconds:elapsedSeconds(match[3]),args:match[4]}));
};

/** 🪦️ Ends the orphans of the allow-listed child scripts (`end-orphans`): SIGTERM to each, then SIGKILL after `graceMilliseconds` to those that are still the same orphan (pid and arguments checked again); answers the pids ended, their count and the pids that needed the KILL.
 * @see ./🧬️schema/🔣️.json Policy.orphans */
export async function meshEndOrphansV1(platform=meshPlatformV1(),options={}){
 const policy=options.policy??meshPolicyV1.orphans,worktree=options.worktree??entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const read=options.rows??(()=>orphanCandidates(platform)),kill=options.kill??((pid,signal)=>{try{process.kill(pid,signal);return true;}catch{return false;}});
 const first=meshOrphanRowsV1(read(),worktree,policy),ended=first.filter(row=>kill(row.pid,"SIGTERM")).map(row=>({pid:row.pid}));
 if(ended.length>0)await(options.sleep??sleep)(policy.graceMilliseconds);
 const still=new Map(meshOrphanRowsV1(read(),worktree,{...policy,minimumAgeSeconds:0}).map(row=>[row.pid,row.args])),killed=first.filter(row=>still.get(row.pid)===row.args&&kill(row.pid,"SIGKILL")).map(row=>row.pid);
 return {ended,count:ended.length,killed};
}

/** 🧯️ The text of a failed command: its stderr, else its exit status, the signal that ended it (`SIGTERM` after the time bound) and the error code of the start (`ETIMEDOUT`), so that a killed `launchctl` never reads as `launchctl null`.
 * @see ./🧬️schema/🔣️.json Policy.restart */
export const meshCommandFailureV1=(out,command)=>(out.stderr??"").trim()||`${command} failed: status ${out.status??"none"}, signal ${out.signal??"none"}, error ${out.error?.code??out.error?.message??"none"}`;

/** 🆔️ Whether the replica service runs under another pid than `before` within the confirm window of the policy: `kickstart -k` blocks until the old daemon has exited, so a long drain may outlast the time bound while the restart still happened. */
export function meshReplicaChangedV1(before,platform,policy=meshPolicyV1.restart,pidOf=replicaPid,sleep=milliseconds=>Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds)){
 for(let attempt=0;attempt<policy.confirmAttempts;attempt++){
  const now=pidOf(platform);
  if(now!==null&&now!==before)return true;
  sleep(policy.confirmIntervalMilliseconds);
 }
 return false;
}

/** 🩹️ Loads the replica agent again when launchd does not know it any more (a reload that lost it, a logout) but its property list is still in `~/Library/LaunchAgents`: `enable` (a disabled label refuses `bootstrap`), then `bootstrap`, which starts it (`RunAtLoad`). `kickstart` cannot do it (`Could not find service`), so a machine whose agent vanished was never healable through the gate. Answers whether the agent is loaded now because of this call; macOS only, never throws.
 * @see https://keith.github.io/xcode-man-pages/launchctl.1.html */
export function meshRegisterReplicaV1(platform=meshPlatformV1(),home=homedir()){
 if(platform!=="macos")return false;
 const label=meshPolicyV1.replica.macos,target=`gui/${userInfo().uid}/${label}`,file=join(home,"Library","LaunchAgents",`${label}.plist`);
 if(!existsSync(file)||run("launchctl",["print",target]).status===0)return false;
 run("launchctl",["enable",target]);
 for(let attempt=0;attempt<meshPolicyV1.restart.confirmAttempts;attempt++){
  if(run("launchctl",["bootstrap",`gui/${userInfo().uid}`,file]).status===0||run("launchctl",["print",target]).status===0)return true;
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,meshPolicyV1.restart.confirmIntervalMilliseconds);
 }
 return false;
}

/** 🔥️ The warm restart of the living daemon `daemon` under a fresh boot stage: the request is written and the pid of a new lock holder is awaited for `warmConfirmMilliseconds`. Answers `{answer}` when confirmed, `{asked:true}` when it was asked and not confirmed (the request is taken away again), `{asked:false}` when there is nothing to ask. */
function meshWarmRestartV1(platform,daemon,daemonOf,stageOf,ports,sleep){
 if((daemon??null)===null||(stageOf(platform)??null)===null||!(ports.request??meshRequestRestartV1)(platform))return {asked:false};
 const policy=meshPolicyV1.restart;
 for(let attempt=0;attempt<Math.ceil(policy.warmConfirmMilliseconds/policy.confirmIntervalMilliseconds);attempt++){
  sleep(policy.confirmIntervalMilliseconds);
  const now=daemonOf(platform);
  if(now!==null&&now!==daemon)return {answer:{before:daemon,after:now,mode:"warm"}};
 }
 (ports.withdraw??(target=>rmSync(restartRequestFileV1(target),{force:true})))(platform);
 return {asked:true};
}

/** 🔁️ Restarts the replica daemon of this account. Warm first, on every platform: when a daemon holds the lock and the boot stage is fresh, the daemon is asked to restart (it exits 75 and the shell starts the entry again in place) and `{before,after,mode:"warm"}` names the daemon pids once a new one holds the lock. Without a living daemon, a fresh stage or that confirmation the service is restarted cold (`mode:"cold"`) and the answer names the service pid before and after: `launchctl kickstart -k` (macOS); on Linux the end of the daemon process, else of the boot stage when no daemon lives (the stage then waits out its backoff and a restart has nothing else to end), for systemd to start again; on Windows the end of the logon task, the end of the daemon tree and of the boot stage tree (they are no children of the task and outlive the end, so the new boot shim only found the live daemon holding the worktree lock, exit 74, and waited for it for ever), the wait until both are gone and the run of the task. Linux and Windows wait up to the confirm window of the policy for a pid of a live daemon that is not the old one and refuse to answer ok without it: a killed daemon (or a pid that another process took over) is no holder (`holderAliveV1`), so `before` is `null` and the restart starts a fresh daemon (on Linux without a stage too, through the user manager); an unchanged live pid is no restart but a boot stage that could not start any code, and the answer names that stage's phase and last outcome. `ports` replaces the command runner, the service pid reader, the daemon pid reader, the stage pid reader, the request writer and its removal, the agent registration, the liveness probe, the kill and the sleep for tests.
 * @see https://learn.microsoft.com/windows-server/administration/windows-commands/taskkill */
export function meshRestartReplicaV1(platform=meshPlatformV1(),ports={}){
 const pidOf=ports.pidOf??replicaPid,stageOf=ports.stageOf??bootStagePid,sleep=ports.sleep??(milliseconds=>Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds));
 const daemonOf=ports.daemonOf??(platform==="macos"?daemonPidV1:pidOf);
 let before=pidOf(platform);
 if(platform==="macos"&&(ports.register??meshRegisterReplicaV1)(platform)){meshReplicaChangedV1(before,platform,meshPolicyV1.restart,pidOf,sleep);return {before,after:pidOf(platform),mode:"cold"};}
 const warm=meshWarmRestartV1(platform,platform==="macos"?daemonOf(platform):before,daemonOf,stageOf,ports,sleep);
 if(warm.answer!==undefined)return warm.answer;
 if(warm.asked)before=pidOf(platform);
 return {...meshColdRestartV1(platform,before,pidOf,stageOf,sleep,ports),mode:"cold"};
}

/** 🧊️ The cold restart of the replica service (see `meshRestartReplicaV1`). */
function meshColdRestartV1(platform,before,pidOf,stageOf,sleep,ports){
 const execute=ports.run??run,alive=ports.alive??meshProcessAliveV1,kill=ports.kill??((pid,signal)=>process.kill(pid,signal));
 if(platform==="macos"){
  const out=execute("launchctl",["kickstart","-k",`gui/${userInfo().uid}/${meshPolicyV1.replica.macos}`],meshPolicyV1.restart.kickstartTimeoutMilliseconds);
  if(out.status!==0&&!meshReplicaChangedV1(before,platform,meshPolicyV1.restart,pidOf,sleep))throw Error(meshCommandFailureV1(out,"launchctl kickstart"));
  return {before,after:pidOf(platform)};
 }
 if(platform==="linux"){
  const target=before??stageOf(platform);
  if(target===null||target===undefined){
   const out=execute("systemctl",["--user","restart",meshPolicyV1.replica.linux],30_000,meshUserBusEnvironmentV1());
   if(out.status!==0)throw Error(meshCommandFailureV1(out,"systemctl --user restart"));
  }else kill(target,"SIGTERM");
 }else{
  const stage=stageOf(platform),doomed=[before,stage].filter(pid=>pid!==null&&pid!==undefined);
  execute("schtasks",["/End","/TN",meshPolicyV1.replica.windows]);
  for(const pid of doomed)execute("taskkill",["/PID",String(pid),"/T","/F"]);
  for(let attempt=0;attempt<meshPolicyV1.restart.confirmAttempts&&doomed.some(pid=>alive(pid));attempt++)sleep(meshPolicyV1.restart.confirmIntervalMilliseconds);
  const out=execute("schtasks",["/Run","/TN",meshPolicyV1.replica.windows]);
  if(out.status!==0)throw Error(meshCommandFailureV1(out,"schtasks /Run"));
 }
 const changed=meshReplicaChangedV1(before,platform,meshPolicyV1.restart,pidOf,sleep),after=pidOf(platform);
 if(!changed||after===null)throw Error(meshRestartFailureV1(before,after,platform));
 return {before,after,restarted:true};
}

/** 🔦️ What the role-state record `record` of the build agent says about its readiness role to a gate that restarted the agent: `{readyState, switch, failure}` with `readyState` `started`, `off` (with the `switch` of `Policy.restartReady.switches`), `failed` (with the `failure`, the reason of the record cut to `reasonCharacters`) or `unknown` while the record is not one of the agent `pid` that decided the role at or after `sinceMs` (a record of the agent before, a record without the role, a malformed one). A pure function; the record is `RoleState` of the role-state schema of the agent.
 * @see ../../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🎭️roles/🧬️schema/🔣️.json
 * @see ../../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🎭️roles/🧪️tests/🧫️cases.json `gate` */
export function meshReadyStateV1(record,pid,sinceMs,policy=meshPolicyV1.restartReady){
 const role=record!==null&&typeof record==="object"&&record.version===1&&record.pid===pid&&record.roles!==null&&typeof record.roles==="object"?record.roles.ready:undefined;
 const unknown={readyState:"unknown",switch:null,failure:null};
 if(role===null||typeof role!=="object"||!Number.isSafeInteger(role.atMs)||role.atMs<sinceMs)return unknown;
 if(role.state==="started")return {readyState:"started",switch:null,failure:null};
 if(role.state==="off"&&policy.switches.includes(role.switch))return {readyState:"off",switch:role.switch,failure:null};
 if(role.state==="failed"&&typeof role.reason==="string")return {readyState:"failed",switch:null,failure:Array.from(role.reason).slice(0,policy.reasonCharacters).join("")};
 return unknown;
}

/** 🚑️ Restarts the readiness role of this machine (`restart-ready`): the role is a child of the sidecar `build-agent`, so the gate ends the process tree of the agent named by its record (`Policy.restartReady.record`: SIGTERM to the process group, SIGKILL after `graceMilliseconds`; `taskkill /T` on Windows) and the readiness process that `ready.json` of the store names when it outlived the agent, and the sidecar supervisor of the replica daemon starts a fresh agent, which starts a fresh role. The gate waits up to `agentWaitMilliseconds` for a live agent of another pid (long enough for the restart back-off of the supervisor) and then up to `roleWaitMilliseconds` for the role-state record of that agent (`Policy.restartReady.roles`) to decide the readiness role ({@link meshReadyStateV1}). Answers the pid of the agent before and after, the pids it ended, the age of `ready.json` (`null` when unreadable), `readyState` (`started`, `off`, `failed` or `unknown`), the `switch` of an `off` role and the `failure` of a `failed` one. Without a live agent record nothing is ended (`restarted: false`, `reason: no-agent`): the daemon starts the agent itself. Refuses to answer `restarted` unless a live agent with another pid appears within the wait.
 * @see ../../🧷️sidecars/🟦️.ts `signalSidecarTreeV1`, the same end the sidecar supervisor performs
 * @see ./🧬️schema/🔣️.json `Policy.restartReady` */
export function meshRestartReadyV1(platform=meshPlatformV1(),ports={}){
 const policy=meshPolicyV1.restartReady,worktree=ports.worktree??entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const alive=ports.alive??meshProcessAliveV1,nowMs=ports.now?.()??Date.now(),sleep=ports.sleep??(milliseconds=>Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds));
 const signal=ports.signal??((pid,name)=>{
  if(platform==="windows"){run("taskkill",["/PID",String(pid),"/T",...name==="SIGKILL"?["/F"]:[]]);return;}
  try{process.kill(-pid,name);return;}catch{}
  try{process.kill(pid,name);}catch{}
 });
 const agentOf=()=>{const record=readJson(join(worktree,...policy.record.split("/")));return Number.isInteger(record?.pid)&&record.pid>0&&alive(record.pid)?record.pid:null;};
 const machine=readJson(join(worktree,...policy.machine.split("/"))),ready=typeof machine?.storeRoot==="string"&&typeof machine?.originId==="string"?readJson(join(machine.storeRoot,"v1","origins",machine.originId,policy.ready)):undefined;
 const recordAgeMs=Number.isFinite(ready?.updatedMs)?Math.max(0,nowMs-ready.updatedMs):null,before=agentOf(),orphan=Number.isInteger(ready?.pid)&&ready.pid>0&&ready.pid!==before&&ready.pid!==process.pid&&alive(ready.pid)?ready.pid:null;
 if(before===null&&orphan===null)return {before:null,after:null,ended:[],recordAgeMs,restarted:false,reason:"no-agent"};
 const doomed=[before,orphan].filter(pid=>pid!==null);
 for(const pid of doomed)signal(pid,"SIGTERM");
 for(let waited=0;waited<policy.graceMilliseconds&&doomed.some(pid=>alive(pid));waited+=policy.confirmIntervalMilliseconds)sleep(policy.confirmIntervalMilliseconds);
 for(const pid of doomed)if(alive(pid))signal(pid,"SIGKILL");
 let after=null;
 for(let waited=0;after===null;waited+=policy.confirmIntervalMilliseconds){
  const current=agentOf();
  if(current!==null&&current!==before)after=current;
  else if(waited>=policy.agentWaitMilliseconds)break;
  else sleep(policy.confirmIntervalMilliseconds);
 }
 const seconds=policy.agentWaitMilliseconds/1000;
 if(after===null)throw Error(`no new build agent lives ${seconds} s after the end of ${doomed.join(", ")} (agent before ${before??"none"}) / kein neuer Build-Agent läuft ${seconds} s nach dem Ende von ${doomed.join(", ")} (Agent vorher ${before??"keiner"})`);
 let state=meshReadyStateV1(readJson(join(worktree,...policy.roles.split("/"))),after,nowMs,policy);
 for(let waited=0;state.readyState==="unknown"&&waited<policy.roleWaitMilliseconds;waited+=policy.confirmIntervalMilliseconds){
  sleep(policy.confirmIntervalMilliseconds);
  state=meshReadyStateV1(readJson(join(worktree,...policy.roles.split("/"))),after,nowMs,policy);
 }
 return {before,after,ended:doomed,recordAgeMs,restarted:true,...state};
}

/** 🔒️ Pins the sealed code snapshot `<storeRoot>/v1/bootstrap/code/<digest>` against the pruner of the store for the length of a stream: writes the lease file `<prefix><digest>-<token>.json` (`CodeLease` of the resilience schema, `Policy.adoptLease`) with `expiresMs` of now plus the ttl and answers `{refresh,release}`; `refresh` pushes the expiry again (the stream calls it every `refreshMilliseconds`), `release` removes the file. A holder that dies leaves a lease that expires on its own after the ttl.
 * @see ../../../🛡️resilience/🧬️schema/🔣️.json `CodeLeasePolicy` */
export function meshAdoptLeaseV1(storeRoot,digest,now=Date.now,policy=meshPolicyV1.adoptLease){
 const token=randomBytes(6).toString("hex"),file=join(storeRoot,"v1","bootstrap","code",`${policy.prefix}${digest}-${token}.json`),write=()=>writeAtomic(file,JSON.stringify({version:1,digest,holder:`${userInfo().username}@${process.pid}`.slice(0,128),expiresMs:now()+policy.ttlMilliseconds}));
 write();
 return {file,refresh:write,release:()=>rmSync(file,{force:true})};
}

/** 📦️ The adopt stream of a sealed code snapshot directory (`sealed.json` and `files/...`): per file one header line `F <bytes> <sha256> <base64url path>` and the bytes, then `E <digest>`. Every file is looked at before the first byte (a snapshot that lost a file throws `snapshot incomplete`, nothing is sent); a file that vanishes while the stream runs ends it with the frame `X <base64url path>`, so the receiver names the file instead of seeing a stream that ended early. */
export function* meshAdoptStreamV1(directory){
 const sealed=JSON.parse(readFileSync(join(directory,"sealed.json"),"utf8")),frame=(path,data)=>[Buffer.from(`F ${data.length} ${createHash("sha256").update(data).digest("hex")} ${Buffer.from(path).toString("base64url")}\n`),data];
 const missing=sealed.files.find(file=>!existsSync(join(directory,"files",...file.path.split("/"))));
 if(missing!==undefined)throw Error(`snapshot incomplete, the file ${missing.path} is gone / Stand unvollständig, die Datei ${missing.path} fehlt`);
 yield* frame("sealed.json",readFileSync(join(directory,"sealed.json")));
 for(const file of sealed.files){
  let data;
  try{data=readFileSync(join(directory,"files",...file.path.split("/")));}catch{yield Buffer.from(`X ${Buffer.from(file.path).toString("base64url")}\n`);return;}
  yield* frame(`files/${file.path}`,data);
 }
 yield Buffer.from(`E ${sealed.digest}\n`);
}

/** 🚰️ The stdin writer of the client for the verb `adopt`: pins the sealed code snapshot `<storeRoot>/v1/bootstrap/code/<digest>` with a lease (`meshAdoptLeaseV1`, refreshed while the stream runs and released at its end, so the pruner of the store cannot remove it under a slow peer), checks that it is complete, then streams it (`meshAdoptStreamV1`) into the gate with back pressure and ends the stream; a digest that is not a sha256, has no sealed snapshot or an incomplete one throws before anything is sent (the lease is released), so the gate never sees an empty stream. */
export function meshAdoptStdinV1(storeRoot,digest){
 const directory=join(storeRoot,"v1","bootstrap","code",String(digest));
 if(!/^[0-9a-f]{64}$/u.test(String(digest))||!existsSync(join(directory,"sealed.json")))throw Error(`no sealed snapshot / kein versiegelter Stand: ${String(digest).slice(0,64)}`);
 const lease=meshAdoptLeaseV1(storeRoot,String(digest));
 let chunks;try{chunks=meshAdoptStreamV1(directory);}catch(error){lease.release();throw error;}
 let first;try{first=chunks.next();}catch(error){lease.release();throw error;}
 return stdin=>{
  const timer=setInterval(()=>{try{lease.refresh();}catch{}},meshPolicyV1.adoptLease.refreshMilliseconds);timer.unref?.();
  (async()=>{
   for(let step=first;!step.done;step=chunks.next())if(!stdin.write(step.value))await new Promise(done=>{stdin.once("drain",done);});
   stdin.end();
  })().catch(()=>{stdin.destroy();}).finally(()=>{clearInterval(timer);lease.release();});
 };
}

/** 🧩️ Installs the native binary a sealed snapshot carries (`bin/repo-<target>`) as the native daemon of this machine, without the store: through `stageNativeV1` of the installed boot program, so it passes the same self-check (it must report the sealed digest) and the same health gate as a binary fetched from the store. Resolves to `null` for a seal without a binary of this platform, else `{action,digest,reason}`; never throws. */
export async function meshAdoptNativeV1(entry,directory,digest,platform=meshPlatformV1()){
 const sealed=readJson(join(directory,"sealed.json")),name=`bin/repo-${{macos:"darwin",windows:"win32"}[platform]??"linux"}-${{arm64:"aarch64",x64:"x86_64",ia32:"x86"}[process.arch]??process.arch}${platform==="windows"?".exe":""}`,row=sealed?.files?.find(item=>item.path===name);
 if(row===undefined)return null;
 try{
  const boot=await import(pathToFileURL(join(entry,"boot.mjs")).href),result=await boot.stageNativeV1(entry,join(directory,"files",...name.split("/")),process.env,boot.limitsV1(process.env),()=>{},{sha256:row.sha256,sourceDigest:digest});
  return {action:result.action,digest:result.digest??null,reason:String(result.reason??"").slice(0,200)};
 }catch(error){return {action:"refused",digest:null,reason:String(error?.message??error).slice(0,200)};}
}

/** 📥️ Unpacks an adopt stream into `<entry>/code/<digest>` (a temporary folder renamed when every file matched its header and the `sealed.json` manifest), installs the boot program it carries and restarts the replica service (`restart`, the service call, replaceable for a test; not when the install answers `refused-downgrade` or `current` and no new native binary was staged: an older or equal seal changes nothing the daemon runs), so the boot loop finds the complete sealed code next to the worktree. */
export async function meshAdoptV1(digest,stream,platform=meshPlatformV1(),restart=meshRestartReplicaV1){
 const chunks=[];for await(const chunk of stream)chunks.push(chunk);
 const data=Buffer.concat(chunks),entry=meshEntryDirectoryV1(process.env,platform),target=join(entry,"code",digest),temporary=join(entry,"code",`.adopt-${process.pid}-${randomBytes(4).toString("hex")}`);
 let offset=0,end=false,count=0;
 try{
  while(offset<data.length){
   const newline=data.indexOf(10,offset),line=data.subarray(offset,newline).toString("utf8");offset=newline+1;
   if(line===`E ${digest}`){end=true;break;}
   if(/^X [A-Za-z0-9_-]+$/u.test(line))throw Error(`the sender lost a file of the snapshot while it streamed / der Sender verlor eine Datei des Stands während des Stroms: ${Buffer.from(line.slice(2),"base64url").toString("utf8").slice(0,200)}`);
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
 const native=await meshAdoptNativeV1(entry,target,digest,platform);
 const kept=/"action":"(refused-downgrade|current)"/u.exec(install??"")?.[1],staged=native?.action==="staged";
 return {files:count,target,install,native,restart:kept!==undefined&&!staged?{skipped:`the installed boot program is not older (${kept})`}:restart(platform)};
}

/** 📏️ The disk use of a tree (or of one file) in bytes (allocated blocks, links not followed) and files; it stops at `deadlineMs` and says `partial`. A directory on another device than the root (a mounted build image) and the paths of `skip` (directories and files) are not entered, so a mounted volume is counted once, by its image file. */
export function meshTreeSizeV1(root,deadlineMs=Date.now()+20_000,skip=[]){
 let bytes=0,files=0,partial=false;const stack=[root];let device;
 try{const info=lstatSync(root);device=info.dev;if(!info.isDirectory())return {bytes:info.blocks===undefined?info.size:info.blocks*512,files:1,partial:false};}catch{return {bytes,files,partial};}
 meshTraceV1(root,true);
 while(stack.length>0){
  if(Date.now()>deadlineMs){partial=true;break;}
  const directory=stack.pop();meshTraceV1(directory);let items;try{items=readdirSync(directory,{withFileTypes:true});}catch{continue;}
  for(const item of items){
   const path=join(directory,item.name);
   if(item.isDirectory()){if(skip.includes(path))continue;try{if(lstatSync(path).dev!==device)continue;}catch{continue;}stack.push(path);}
   else if(!skip.includes(path))try{const info=lstatSync(path);bytes+=info.blocks===undefined?info.size:info.blocks*512;files++;}catch{}
  }
 }
 return {bytes,files,partial};
}

/** 🖼️ The backing images (`fixed.dmg`) that the cache opener places outside `<worktree>/.cache/b`, one level below the short roots of the account: the rust partition `~/.sr/<hash>`, the build image partitions `~/.l/<hash>/x/<name>` and the compiler volumes `<launcher cache>/state/<hash>/rust-substrate/compiler-volume/<name>`. They are plain files whose allocated bytes grow with the high-water mark of their volume and never shrink, so they are the largest disk use no category named before; `meshRetireImagesV1` retires them under the rules of every build image (never a repository owned name, never one written lately, never one that a process holds open, never forced).
 * @see ../../../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🧬️placement.json */
export function meshPlacedImagesV1(home,cache,policy=meshPolicyV1.disk){
 const found=[],names=policy.imageBackingNames.filter(name=>name.endsWith(".dmg")),children=path=>{try{return readdirSync(path,{withFileTypes:true}).filter(item=>item.isDirectory()).map(item=>join(path,item.name));}catch{return [];}};
 const add=directory=>{for(const name of names){const image=join(directory,name);try{if(lstatSync(image).isFile())found.push(image);}catch{}}};
 for(const directory of children(join(home,".sr")))add(directory);
 for(const short of children(join(home,".l")))for(const directory of children(join(short,"x")))add(directory);
 for(const state of children(join(cache,"state")))for(const directory of children(join(state,"rust-substrate","compiler-volume")))add(directory);
 return found.sort();
}

/** 🗂️ The categories of disk use that the semio account of this machine owns (`DiskCategory` of the schema), cheapest to rebuild first (the build images and the placed images of `meshPlacedImagesV1`, tier 5, and the ledger trees of the worktree cache, tier 6, last): `run-logs` (tier 1), `entry-code` (old adopted code seals, tier 2), `rebuildable-caches` (files older than `cacheDays` in the rebuildable subdirectories of the launcher cache, tier 3), `build-views` (stale `~/.lv/o/*.checkout`, tier 4) and the census-only `replica-state`, `launcher-caches`, `entry` and `os-swap` (the swap files of macOS, which grow with the memory of a daemon that holds a large manifest) that nothing removes here. The worktree itself, the journal and unpublished changes are in no category. */
export function meshDiskPlanV1(platform=meshPlatformV1(),environment=process.env,outputPorts=undefined,discoverMs=meshPolicyV1.disk.buildOutputs?.discoverMilliseconds??0){
 const home=environment.HOME??environment.USERPROFILE??homedir(),entry=meshEntryDirectoryV1(environment,platform),worktree=readJson(join(entry,"entry.json"))?.worktree,cache=platform==="windows"?join(environment.LOCALAPPDATA??join(home,"AppData","Local"),"semio","cache"):platform==="macos"?join(home,"Library","Caches","semio"):join(environment.XDG_CACHE_HOME??join(home,".cache"),"semio");
 const state=typeof worktree==="string"?join(worktree,".cache","f"):null,data=platform==="windows"?join(environment.LOCALAPPDATA??join(home,"AppData","Local"),"semio","data"):join(environment.XDG_DATA_HOME??join(home,".local","share"),"semio");
 const images=[];if(typeof worktree==="string")try{for(const item of readdirSync(join(worktree,".cache","b"),{withFileTypes:true}))if(item.isDirectory()){const image=join(worktree,".cache","b",item.name,"fixed.dmg");if(existsSync(image))images.push(image);}}catch{}
 const placed=platform==="macos"?meshPlacedImagesV1(home,cache):[];
 const output=typeof worktree==="string"&&meshPolicyV1.disk.buildOutputs!==undefined?{...buildOutputsPortsV1(worktree,{platform:platform==="windows"?"win32":platform==="macos"?"darwin":"linux"}),...platform==="macos"?meshOutputImagePortsV1(environment):{},...outputPorts}:undefined,outputs=output===undefined?{rows:[],partial:false,unverified:false}:buildOutputsListV1(worktree,meshPolicyV1.disk.buildOutputs,output,{deadline:Date.now()+discoverMs});
 return [
  {name:"overlay-volume",tier:0,mode:"retired",roots:[],worktree,home},
  {name:"run-logs",tier:1,mode:"aged",roots:state===null?[]:[join(state,"runs"),join(state,"task-logs"),join(state,"tmp")]},
  {name:"entry-code",tier:2,mode:"seals",roots:[join(entry,"code"),...state===null?[]:[join(state,"code")]]},
  {name:"rebuildable-caches",tier:3,mode:"files-aged",roots:["agent-sessions","execution-targets","graph-manifest-verdicts","graph-mount-witness","inference-conformance","land","nx-engine-references","registry-observations","source-observations","t","typecheck"].map(name=>join(cache,name))},
  {name:"build-views",tier:4,mode:"aged",roots:[join(home,".l")],suffix:".checkout"},
  {name:"launcher-caches",tier:null,mode:"census",roots:[cache]},
  {name:"replica-state",tier:null,mode:"census",roots:state===null?[]:[state]},
  {name:"entry",tier:null,mode:"census",roots:[entry]},
  {name:"os-swap",tier:null,mode:"census",roots:platform==="macos"?["/private/var/vm"]:[]},
  {name:"retained-births",tier:5,mode:"births",roots:typeof worktree==="string"?[join(worktree,".cache","b")]:[]},
  {name:"build-images",tier:5,mode:"images",roots:images},
  {name:"placed-images",tier:5,mode:"images",roots:placed},
  {name:"worktree-cache",tier:6,mode:"ledger",roots:typeof worktree==="string"?[join(worktree,".cache")]:[],skip:[...images,...state===null?[]:[state]],worktree},
  {name:"build-outputs",tier:7,mode:"build-outputs",roots:outputs.rows.map(row=>row.path),outputs:outputs.rows,excluded:outputs.excluded,unverified:outputs.unverified,partial:outputs.partial,ports:output,worktree},
  {name:"local-snapshots",tier:8,mode:"reclaim",roots:[],worktree,home},
  {name:"tool-caches",tier:9,mode:"reclaim",roots:[],worktree,home},
  {name:"replica-leftovers",tier:10,mode:"reclaim",roots:[],worktree,home},
  {name:"repository-partitions",tier:11,mode:"emergency",roots:[],worktree},
  {name:"rust-contents",tier:12,mode:"reclaim",roots:[],worktree,home},
  {name:"worktree-source",tier:null,mode:"census",roots:typeof worktree==="string"?[worktree]:[],skip:typeof worktree==="string"?[join(worktree,".cache"),...outputs.rows.map(row=>row.path)]:[]},
  {name:"user-data",tier:null,mode:"census",roots:[data]},
  {name:"install-generations",tier:null,mode:"census",roots:[join(data,"repo","g")]},
  ...[join(home,".cache","semio")].filter(path=>path!==cache).map(path=>({name:"user-cache",tier:null,mode:"census",roots:[path]}))
 ];
}

/** 📊️ The sizes of the categories of `meshDiskPlanV1`, largest first, those that were not reached last. `os-swap` is measured first (a handful of files); every other category gets an equal share of the time that is left (what a small category does not use goes to the later ones). A walk that ends at its share answers the bytes it counted with `partial` true; a category that the budget never reached answers `bytes` and `files` `null` (never 0), so a zero is always a real zero. */
export function meshDiskCensusV1(platform=meshPlatformV1(),environment=process.env,budgetMs=meshPolicyV1.disk.censusMilliseconds,outputPorts=undefined){
 const end=Date.now()+budgetMs,plan=meshDiskPlanV1(platform,environment,outputPorts,Math.min(meshPolicyV1.disk.buildOutputs?.discoverMilliseconds??0,Math.floor(budgetMs/4))).sort((left,right)=>(left.name==="os-swap"?0:1)-(right.name==="os-swap"?0:1)),rows=[];
 for(const [index,category] of plan.entries()){
  const left=end-Date.now();
  if(left<=0){rows.push({name:category.name,tier:category.tier,bytes:null,files:null,partial:true});continue;}
  const deadline=Date.now()+left/(plan.length-index),sizes=category.roots.map(root=>meshTreeSizeV1(root,deadline,category.skip));
  rows.push({name:category.name,tier:category.tier,bytes:sizes.reduce((sum,row)=>sum+row.bytes,0),files:sizes.reduce((sum,row)=>sum+row.files,0),partial:sizes.some(row=>row.partial)});
 }
 return rows.sort((left,right)=>(right.bytes??-1)-(left.bytes??-1));
}

const meshVolumeV1=(environment=process.env)=>{try{return statfsVolumeBytesSyncV1(environment.HOME??homedir());}catch{return {volumeBytes:null,usedBytes:null};}};

const meshFreeBytesV1=(environment=process.env)=>{try{return statfsFreeBytesSyncV1(environment.HOME??homedir());}catch{return null;}};

/** 🧮️ The disk block of `status`: free bytes, the floor and the category sizes of the last census (at most `statusCacheMilliseconds` old, kept in `<mesh>/disk.json`; a new census runs with the short budget of `statusMilliseconds` only when the file is older). */
export function meshDiskStatusV1(directory,platform=meshPlatformV1(),nowMs=Date.now(),environment=process.env){
 const file=join(directory,"disk.json"),policy=meshPolicyV1.disk;let held=readJson(file);
 if(held===undefined||!Array.isArray(held.categories)||nowMs-held.atMs>policy.statusCacheMilliseconds){
  held={atMs:nowMs,categories:meshDiskCensusV1(platform,environment,policy.statusMilliseconds)};
  try{mkdirSync(directory,{recursive:true});writeFileSync(file,JSON.stringify(held));}catch{}
 }
 const stuck=meshDiskStuckV1(platform,nowMs,environment);
 const volume=meshVolumeV1(environment),census=meshCensusV1(directory,environment,volume.usedBytes,false);
 return {freeBytes:meshFreeBytesV1(environment),...volume,floorBytes:policy.floorBytes,censusAgeMs:Math.max(0,nowMs-held.atMs),categories:held.categories,...census===undefined?{}:{census},...stuck===undefined?{}:{stuck}};
}

/** 🛖️ What the disk warden of this machine says about a disk that is stuck (`stuck` of its state file below the host capacity directory, no older than `wardenStaleMilliseconds`): the level, the futile passes and the one thing that helps, with a typed notice in both languages for whoever reads `status` or `fleet`; undefined when the warden reports nothing stuck, no state or a state that is not fresh or not readable. @see ../../../../📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json */
export function meshDiskStuckV1(platform=meshPlatformV1(),nowMs=Date.now(),environment=process.env){
 const state=readJson(join(meshHostCapacityDirectoryV1(platform,environment),"warden","disk-watermark.json")),stuck=state?.stuck;
 if(state===undefined||state===null||typeof state.atMs!=="number"||nowMs-state.atMs>meshPolicyV1.disk.wardenStaleMilliseconds||stuck===undefined||stuck===null)return undefined;
 const {level,sinceMs,passes,nextMs}=stuck,helpKind=stuck.help?.kind==="build-images"?"build-images":"none",helpBytes=helpKind==="none"?0:stuck.help.bytes;
 if(!["soft","hard"].includes(level)||![sinceMs,passes,nextMs,helpBytes].every(value=>Number.isSafeInteger(value)&&value>=0)||passes<1)return undefined;
 const size=`${Math.round(helpBytes/2**30*100)/100} GiB`,help=helpKind==="none"?meshNoticeV1("mesh.disk-help-none"):meshNoticeV1("mesh.disk-help-build-images",{size});
 return {level,sinceMs,passes,nextMs,helpKind,helpBytes,notice:meshNoticeV1("mesh.disk-stuck",{level,passes,help})};
}

const meshImagePortsV1=(policy=meshPolicyV1.disk,environment=process.env)=>({
 free:()=>meshFreeBytesV1(environment),
 mounted:mount=>{const ran=spawnSync("/sbin/mount",[],{encoding:"utf8",timeout:policy.mountsMilliseconds});return ran.status===0&&ran.stdout.split("\n").some(line=>line.includes(` on ${mount} (`));},
 nested:mount=>{const ran=spawnSync("/sbin/mount",[],{encoding:"utf8",timeout:policy.mountsMilliseconds});return ran.status!==0?[]:ran.stdout.split("\n").map(line=>/ on (.+?) \(/u.exec(line)?.[1]).filter(path=>typeof path==="string"&&path.startsWith(`${mount}/`)).sort((left,right)=>right.length-left.length);},
 mountsOf:image=>{const rows=listDiskImagesV1();if(rows===undefined)return [];const real=realPathV1(image).normalize("NFC");return rows.filter(row=>row.image.normalize("NFC")===real).flatMap(row=>row.mounts);},
 open:mount=>{const ran=spawnSync("/usr/sbin/lsof",["-n","-P","-Fp","--",mount],{encoding:"utf8",timeout:policy.imageDetachMilliseconds});return ran.status===0?ran.stdout.split("\n").filter(line=>/^p\d+$/u.test(line)).map(line=>Number(line.slice(1))):ran.error===undefined?[]:[0];},
 detach:(mount,image)=>{const run=(program,args)=>{const ran=spawnSync(program,args,{encoding:"utf8",timeout:policy.imageDetachMilliseconds});return{status:ran.status,stdout:String(ran.stdout??""),message:String(ran.stderr||ran.error?.message||"").trim().split("\n")[0]??""};},expected=image??listDiskImagesV1({run})?.find(row=>row.mounts.includes(mount))?.image;return expected!==undefined&&detachDiskImageV1({image:expected,mount,force:"never"},{run}).detached;}
});

/** 💽️ The two build-output ports of a disk image on macOS (`hdiutil info` through the detach port): `attachment` says whether an image file is mounted (`null` when the list is unavailable) and `release` lets go of it through `meshReleaseImageV1`, so the volume is detached only when no process has a file open on it and a plain, never forced detach is accepted; with `dryRun` it asks the same questions and detaches nothing. `release` answers `null` when the image is free, else the reason it stays.
 * @see ./🧹️build-outputs/🟨️.mjs */
export function meshOutputImagePortsV1(environment=process.env){
 const base=meshImagePortsV1(meshPolicyV1.disk,environment),rowsOf=path=>{const rows=listDiskImagesV1();if(rows===undefined)return null;const real=realPathV1(path).normalize("NFC");return rows.filter(row=>row.image.normalize("NFC")===real);};
 return {
  attachment:path=>{const rows=rowsOf(path);return rows===null?null:rows.length>0?"attached":"detached";},
  release:(path,dryRun=false)=>{
   const rows=rowsOf(path);if(rows===null)return "the list of disk images is unavailable";
   for(const row of rows){
    if(row.mounts.length===0)return "the disk image is attached without a mount point";
    for(const mount of row.mounts){const why=meshReleaseImageV1(mount,path,dryRun?{...base,detach:()=>true}:base);if(why!==null)return why;}
   }
   return null;
  }
 };
}

/** 🔓️ Lets go of the volume an image has mounted at `mount`, the one way every retirement takes: volumes mounted inside it (`ports.nested`, deepest first) are detached first, then the image itself, each only when no process has an open file on it (`ports.open`) and a plain, never forced detach is accepted. Answers `null` when the image is not mounted (any more), else the reason it stays as words for the notice.
 * @see ./🛡️detach/🟨️.mjs */
export function meshReleaseImageV1(mount,image,ports){
 if(!ports.mounted(mount))return null;
 for(const volume of ports.nested?.(mount)??[]){
  const inside=ports.open(volume);
  if(inside.length>0||!ports.detach(volume))return inside.some(pid=>pid>0)?`process ${inside.filter(pid=>pid>0).join(", ")} on the nested volume ${volume}`:`the nested volume ${volume} (${inside.length>0?"an unreadable holder":"detach refused"})`;
 }
 const holders=ports.open(mount);
 if(holders.length>0)return holders.some(pid=>pid>0)?`process ${holders.filter(pid=>pid>0).join(", ")}`:"an unreadable holder";
 return ports.detach(mount,image)?null:"the mounted volume (detach refused)";
}

/** 🖼️ Retires the build images (`.cache/b/<partition>/fixed.dmg`, caches that are rebuilt or fetched again) of this worktree while the free space is below the reclaim trigger (`meshReclaimV1`: the floor plus `reclaimTriggerMarginBytes`) and until it is back at the reclaim target (the floor plus `reclaimTargetMarginBytes`): least recently written first; an image written within `imageQuietMilliseconds`, one a process has open files on, or one that refuses a plain (never forced) detach is kept; volumes mounted inside an image (`ports.nested`, deepest first) are detached the same way first, because a parent image never detaches while a child volume is mounted on it. Each image takes the image, its record and its empty mount directory; every step is appended in both languages to `<mesh>/collect.jsonl`, the loop ends between images when `ports.cancelled()` (default: `<mesh>/collect.cancel` newer than the run) or `ports.spent()` says so, and the rows (`images` of `CollectResult`) carry the size and the bytes each freed. */
export function meshRetireImagesV1(directory,category,floorBytes,nowMs,deadline,ports,policy=meshPolicyV1.disk){
 const rows=[],log=join(directory,"collect.jsonl"),started=Date.now();
 const cancelled=ports.cancelled??(()=>{try{return statSync(join(directory,"collect.cancel")).mtimeMs>=started;}catch{return false;}}),spent=ports.spent??(()=>Date.now()>=deadline);
 const gib=bytes=>`${Math.round(bytes/2**30*100)/100} GiB`,free=()=>ports.free()??Infinity;
 const {trigger,target}=meshReclaimV1(floorBytes);
 if(free()>=trigger)return rows;
 if(!Array.isArray(policy.repositoryOwnedImages)||typeof policy.imageQuietMilliseconds!=="number")return rows;
 const found=category.roots.map(image=>{try{const info=lstatSync(image);return {image,name:basename(dirname(image)),time:info.mtimeMs,bytes:info.blocks===undefined?info.size:info.blocks*512};}catch{return null;}}).filter(row=>row!==null).sort((left,right)=>left.time-right.time||(left.name<right.name?-1:1));
 const say=(row,state,key,params,freed=0)=>{const notice=meshNoticeV1(key,params);rows.push({name:row.name,bytes:row.bytes,freedBytes:freed,state,notice});appendLine(log,{atMs:Date.now(),name:row.name,state,bytes:row.bytes,freedBytes:freed,en:notice.en,de:notice.de});};
 for(const row of found){
  if(free()>=target)break;
  const size=gib(row.bytes),age=nowMs-row.time;
  if(cancelled()){say(row,"cancelled","mesh.image-cancelled",{name:row.name});break;}
  if(spent()){say(row,"timed-out","mesh.image-timed-out",{name:row.name});break;}
  if(policy.repositoryOwnedImages.includes(category.name==="placed-images"?row.name.split("-")[0]:row.name)){say(row,"held","mesh.image-repo-managed",{name:row.name,size});continue;}
  if(age<policy.imageQuietMilliseconds){say(row,"quiet","mesh.image-quiet",{name:row.name,size,age:Math.floor(age/60_000)});continue;}
  const base=dirname(row.image),mount=join(base,"m");
  const holder=[mount,...ports.mountsOf?.(row.image)??[]].filter((path,index,all)=>all.indexOf(path)===index).map(path=>meshReleaseImageV1(path,row.image,ports)).find(why=>why!==null)??null;
  if(holder!==null){say(row,"held","mesh.image-held",{name:row.name,size,holder});continue;}
  appendLine(log,{atMs:Date.now(),name:row.name,state:"removing",bytes:row.bytes,...meshNoticeV1("mesh.image-removing",{name:row.name,size,age:Math.floor(age/3_600_000),free:gib(free()===Infinity?0:free()),floor:gib(trigger)})});
  try{const idle=()=>{try{return readdirSync(mount).length===0&&!ports.mounted(mount);}catch{return true;}};rmSync(row.image,{force:true});rmSync(join(base,"image.json"),{force:true});if(category.name==="placed-images"&&idle())rmSync(base,{recursive:true,force:true});else{try{rmdirSync(mount);}catch{}if(!existsSync(row.image)&&!existsSync(mount)&&readdirSync(base).every(name=>policy.imageRemnantNames.includes(name)))rmSync(base,{recursive:true,force:true});}}catch(error){say(row,"failed","mesh.image-failed",{name:row.name,size,error:String(error?.code??error?.message??error)});continue;}
  if(existsSync(row.image)){say(row,"failed","mesh.image-failed",{name:row.name,size,error:"the image file is still there"});continue;}
  say(row,"removed","mesh.image-removed",{name:row.name,size},row.bytes);
 }
 return rows;
}

/** 🎯️ The one derivation of the reclaim thresholds from the hard floor of the gate (`disk.floorBytes`, or the floor a caller asks for): images and ledger trees are collected whenever the free space is below `trigger` (floor plus `reclaimTriggerMarginBytes`) and until it is back at `target` (floor plus `reclaimTargetMarginBytes`), so no second floor can sit below the gate floor and leave a worker stuck under it. */
export function meshReclaimV1(floorBytes=meshPolicyV1.disk.floorBytes,policy=meshPolicyV1.disk){return {trigger:floorBytes+policy.reclaimTriggerMarginBytes,target:floorBytes+policy.reclaimTargetMarginBytes};}

/** 🗃️ The collectable trees of the worktree cache, read from the cache ledger of the worktree (`cacheLedger`, the policy `repo cache gc` sweeps by): the `native` areas of kind `tree` that declare a `collect` rule with an age and a `quiet` or `pid` custody (a `lease` or `sqlite` custody cannot be proven unheld from here and is never touched); a partition, a control area (`b`, `f`) or a path that leaves the cache is never listed. */
export function meshLedgerTreesV1(worktree,ledger=meshPolicyV1.disk.cacheLedger){
 const policy=readJson(join(worktree,...ledger)),root=policy?.roots?.native?.directory;
 if(typeof root!=="string"||!Array.isArray(policy.areas))return [];
 return policy.areas.filter(area=>area.root==="native"&&area.kind==="tree"&&typeof area.directory==="string"&&area.collect!==undefined&&["quiet","pid"].includes(area.collect.custody)&&typeof area.collect.unusedAgeMs==="number"&&!["b","f"].includes(area.directory.split("/")[0])&&!area.directory.split("/").some(part=>part===""||part===".."||part===".")).map(area=>({id:area.id,directory:join(worktree,root,...area.directory.split("/")),budgetBytes:area.budget?.bytes,...area.collect}));
}

const meshPidAliveV1=pid=>{try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}};

const meshTouchedSinceV1=(path,cutoffMs,deadline)=>{
 const stack=[path];
 while(stack.length>0){
  if(Date.now()>=deadline)return true;
  const current=stack.pop();let info;try{info=lstatSync(current);}catch{continue;}
  if(info.mtimeMs>cutoffMs)return true;
  if(info.isDirectory())try{for(const item of readdirSync(current))stack.push(join(current,item));}catch{return true;}
 }
 return false;
};

/** 🗂️ Removes, from the ledger trees of the worktree cache (`meshLedgerTreesV1`), the entries that nothing holds and the cache rebuilds: an entry goes only when nothing inside it was written within the declared unused age and quiet time, its owner process is dead for a `pid` custody (an entry whose name carries no pid is kept), and it is no mounted volume or holds none for a `mounts` guard. Stops between entries when `cancelled()` says so or the deadline is passed; every removal is appended to `<mesh>/collect.jsonl`. A file that alone exceeds the budget of its area (a runaway append-only file such as a file journal whose recorder still holds it open) is truncated to nothing in place, whatever its age, because only that frees the space while a process holds it. */
export function meshCollectLedgerV1(directory,worktree,nowMs,deadline,ports,cancelled,emergency=false,dryRun=false,say=()=>{}){
 const log=join(directory,"collect.jsonl"),alive=ports.alive??meshPidAliveV1,rule=meshPolicyV1.disk.emergency,emit=row=>{if(!dryRun)appendLine(log,row);say(row);};let bytes=0,files=0,note;
 for(const area of meshLedgerTreesV1(worktree)){
  let items=[];try{items=readdirSync(area.directory,{withFileTypes:true});}catch{continue;}
  const pattern=area.custody==="pid"?new RegExp(area.units??"^(?<pid>[0-9]+)-","u"):undefined,cutoff=nowMs-Math.max(area.unusedAgeMs,area.quietMs);
  for(const item of items){
   if(cancelled())return {bytes,files,note:"cancelled"};
   if(Date.now()>=deadline)return {bytes,files,note:"timed out"};
   const path=join(area.directory,item.name);
   if(item.isFile()&&typeof area.budgetBytes==="number"){
    let size=0,allocated=0;try{const info=lstatSync(path);allocated=info.blocks===undefined?info.size:info.blocks*512;size=Math.max(info.size,allocated);}catch{}
    if(size>area.budgetBytes){try{if(!dryRun)truncateSync(path,0);bytes+=allocated;files++;emit({atMs:Date.now(),name:area.id,state:dryRun?"would-truncate":"ledger-truncated",path:item.name,bytes:size,...meshNoticeV1("mesh.ledger-truncated",{path:item.name,area:area.id,size:`${Math.round(size/2**20)} MiB`,budget:`${Math.round(area.budgetBytes/2**20)} MiB`})});}catch{}continue;}
   }
   if(pattern!==undefined){const pid=Number(pattern.exec(item.name)?.groups?.pid);if(!Number.isSafeInteger(pid)||pid<=0||alive(pid))continue;}
   if(area.guard==="mounts"&&(ports.mounted(path)||(ports.nested?.(path)??[]).length>0))continue;
   let hurry=false;
   if(meshTouchedSinceV1(path,cutoff,deadline)){
    if(!emergency||meshTouchedSinceV1(path,nowMs-rule.worktreeCacheAgeMilliseconds,deadline))continue;
    const size=meshTreeSizeV1(path,deadline);
    if(emergencyCacheVerdictV1({active:true,bytes:size.bytes,ageMs:rule.worktreeCacheAgeMilliseconds,normalAgeMs:Infinity},rule)!=="emergency")continue;
    hurry=true;
   }
   const row=dryRun?meshTreeSizeV1(path,deadline):meshRemoveV1(path,deadline);bytes+=row.bytes;files+=row.files;
   emit({atMs:Date.now(),name:area.id,state:dryRun?"would-remove":"ledger-removed",path:item.name,bytes:row.bytes,...hurry?meshNoticeV1("mesh.emergency-cache-removed",{path:item.name,size:`${Math.round(row.bytes/2**20)} MiB`,age:Math.floor(rule.worktreeCacheAgeMilliseconds/60_000)}):{}});
  }
 }
 return {bytes,files,note};
}

/** 🧭️ The rule for the folders of the native cache root that no ledger area declares (`meshUndeclaredCacheV1`), read from the same cache ledger as `meshLedgerTreesV1`: the root, the first path segments that an area claims, the names that are never touched (`undeclaredProtected` of the policy, the `ignored` names of the root and every name that starts with a dot) and the ages of the root (`undeclaredUnusedAgeMs`, `undeclaredQuietMs`). `undefined` when the ledger names no native root.
 * @see ../../../../../📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json */
export function meshUndeclaredCacheV1(worktree,ledger=meshPolicyV1.disk.cacheLedger,policy=meshPolicyV1.disk){
 const document=readJson(join(worktree,...ledger)),native=document?.roots?.native;
 if(typeof native?.directory!=="string"||!Array.isArray(document.areas))return undefined;
 const claimed=new Set(document.areas.filter(area=>area.root==="native"&&typeof area.directory==="string").map(area=>area.directory.split("/")[0])),kept=new Set([...policy.undeclaredProtected,...(native.ignored??[]).map(name=>String(name).split("/")[0])]);
 return {directory:join(worktree,native.directory),claimed,kept,unusedAgeMs:Number.isSafeInteger(native.undeclaredUnusedAgeMs)?native.undeclaredUnusedAgeMs:null,quietMs:Number.isSafeInteger(native.undeclaredQuietMs)?native.undeclaredQuietMs:0};
}

/** 🗑️ Removes the folders of the native cache root that no ledger area declares (`meshUndeclaredCacheV1`): old target sessions, retired tool stores and everything an older generation of the build system left. Nothing reads them, so one goes when nothing inside was written within the ledger's unused age (below the reclaim trigger) or within the emergency age of `Policy.disk.emergency.worktreeCacheAgeMilliseconds` when it holds at least `worktreeCacheMinimumBytes` (below the hard floor), when no live process holds a file or a binary in it (`open` of the emergency ports; a working directory alone does not hold it) and when it is no mount point. The candidates are measured first and taken by priority: below the hard floor the biggest first, else the oldest first, until `until()` says the target is met; the signal and the deadline end the sweep between entries and every step is appended in both languages to `<mesh>/collect.jsonl`.
 * @see ./🧬️schema/🔣️.json */
export function meshCollectUndeclaredV1(directory,worktree,nowMs,deadline,ports,cancelled,emergency=false,until=()=>false,environment=process.env,policy=meshPolicyV1.disk,dryRun=false,say=()=>{}){
 const rule=meshUndeclaredCacheV1(worktree,policy.cacheLedger,policy);let bytes=0,files=0,note;
 if(rule===undefined)return {bytes,files,note};
 const log=join(directory,"collect.jsonl"),emit=row=>{if(!dryRun)appendLine(log,row);say(row);},hard=policy.emergency,normalAge=rule.unusedAgeMs===null?Infinity:Math.max(rule.unusedAgeMs,rule.quietMs),size=text=>`${Math.round(text/2**20)} MiB`;
 let items=[];try{items=readdirSync(rule.directory,{withFileTypes:true});}catch{return {bytes,files,note};}
 const rows=[];
 for(const item of items){
  if(rule.claimed.has(item.name)||rule.kept.has(item.name)||item.name.startsWith("."))continue;
  if(cancelled())return {bytes,files,note:"cancelled"};
  if(Date.now()>=deadline)return {bytes,files,note:"timed out"};
  const path=join(rule.directory,item.name),measured=meshTreeSizeV1(path,deadline);let newest=0;
  try{const stack=[path];while(stack.length>0&&Date.now()<deadline){const current=stack.pop(),info=lstatSync(current);newest=Math.max(newest,info.mtimeMs);if(info.isDirectory())for(const child of readdirSync(current))stack.push(join(current,child));}}catch{newest=nowMs;}
  rows.push({name:item.name,path,bytes:measured.bytes,files:measured.files,idleMs:Math.max(0,nowMs-newest)});
 }
 rows.sort((left,right)=>emergency?right.bytes-left.bytes||right.idleMs-left.idleMs:right.idleMs-left.idleMs||right.bytes-left.bytes);
 let listing,read=false;
 const holders=()=>{if(!read){read=true;listing={...emergencyPortsV1(hard,ports.free,environment),...ports.emergency}.open();}return listing;};
 for(const row of rows){
  if(until())break;
  if(cancelled())return {bytes,files,note:"cancelled"};
  if(Date.now()>=deadline)return {bytes,files,note:"timed out"};
  const keep=(code,reason)=>emit({atMs:Date.now(),name:"undeclared-cache",state:"kept",code,path:row.name,bytes:row.bytes,...meshNoticeV1("mesh.undeclared-cache-kept",{path:row.name,size:size(row.bytes),reason})});
  const old=row.idleMs>=normalAge||emergency&&row.idleMs>=hard.worktreeCacheAgeMilliseconds&&row.bytes>=hard.worktreeCacheMinimumBytes;
  if(!old){keep("idle",emergency&&row.idleMs>=hard.worktreeCacheAgeMilliseconds?`it holds ${size(row.bytes)}, less than the ${size(hard.worktreeCacheMinimumBytes)} below which only the ledger age of ${Math.floor(normalAge/60_000)} min applies, and something inside was written ${Math.floor(row.idleMs/60_000)} min ago`:`something inside was written ${Math.floor(row.idleMs/60_000)} min ago, less than the ${Math.floor((emergency?hard.worktreeCacheAgeMilliseconds:normalAge)/60_000)} min it must be idle`);continue;}
  if(ports.mounted(row.path)||(ports.nested?.(row.path)??[]).length>0){keep("mount","it is a mount point");continue;}
  const names=[...new Set([row.path,(()=>{try{return realpathSync(row.path);}catch{return row.path;}})()])],open=holders();
  if(open===null){keep("holders-unknown","the open files of the machine cannot be read");continue;}
  if(emergencyHoldersV1(open,names,[process.pid,process.ppid]).length>0){keep("held","a live process holds a file in it");continue;}
  const done=dryRun?{bytes:row.bytes,files:row.files}:meshRemoveV1(row.path,deadline);bytes+=done.bytes;files+=done.files;
  emit({atMs:Date.now(),name:"undeclared-cache",state:dryRun?"would-remove":"removed",path:row.name,bytes:done.bytes,...meshNoticeV1("mesh.undeclared-cache-removed",{path:row.name,size:size(done.bytes),age:Math.floor(row.idleMs/60_000)})});
 }
 return {bytes,files,note};
}

/** 🗑️ Removes the partitions that the cache opener set aside as siblings of `.cache/b` named by `retainedNamePattern` (`birth-<digest>`, a torn receiver `torn-<digest>`, a stranded root `<partition>-stranded-<ms>`) (a legacy or unrecognised partition retained whole, payload preserved) once nothing inside was written within `retainedBirthAgeMilliseconds`: one that is still a mount point (its `m` lives on another device than the directory, `ports.mounted`, or a volume nested below) is kept, because a renamed mount only goes at the next restart and removing a tree through it would delete the volume's files. Stops between entries when `cancelled()` or the deadline say so; every step is appended in both languages to `<mesh>/collect.jsonl`.
 * @see ../../../../../📚️library/🏗️build/🧺️fleet-collect/🟦️.ts */
export function meshCollectRetainedBirthsV1(directory,roots,nowMs,deadline,ports,cancelled){
 const policy=meshPolicyV1.disk,log=join(directory,"collect.jsonl"),cutoff=nowMs-policy.retainedBirthAgeMilliseconds;let bytes=0,files=0,note;
 for(const root of roots){
  let items=[];try{items=readdirSync(root,{withFileTypes:true});}catch{continue;}
  for(const item of items){
   if(!item.isDirectory()||!new RegExp(policy.retainedNamePattern,"u").test(item.name))continue;
   if(cancelled())return {bytes,files,note:"cancelled"};
   if(Date.now()>=deadline)return {bytes,files,note:"timed out"};
   const path=join(root,item.name),mount=join(path,"m");let device,inner;
   try{device=lstatSync(path).dev;inner=lstatSync(mount,{throwIfNoEntry:false})?.dev;}catch{continue;}
   const size=meshTreeSizeV1(path,deadline),text=`${Math.round(size.bytes/2**30*100)/100} GiB`;
   const reason=(inner!==undefined&&inner!==device)||ports.mounted(mount)||(ports.nested?.(path)??[]).length>0?"it is still a mount point until the next restart":meshTouchedSinceV1(path,cutoff,deadline)?"something inside was written within the last hour":undefined;
   if(reason!==undefined){appendLine(log,{atMs:Date.now(),name:"retained-births",state:"kept",path:item.name,bytes:size.bytes,...meshNoticeV1("mesh.retained-birth-kept",{name:item.name,size:text,reason})});continue;}
   const row=meshRemoveV1(path,deadline);bytes+=row.bytes;files+=row.files;
   appendLine(log,{atMs:Date.now(),name:"retained-births",state:"retained-birth-removed",path:item.name,bytes:row.bytes,...meshNoticeV1("mesh.retained-birth-removed",{name:item.name,size:text})});
  }
 }
 return {bytes,files,note};
}

const meshCensusV1=(directory,environment,usedBytes,walk=true)=>{
 try{
  const policy=meshPolicyV1.disk.census,report=censusRunV1(directory,policy,censusPortsV1(policy,environment),usedBytes,walk),gib=bytes=>bytes===null?"?":`${(bytes/2**30).toFixed(1)} GiB`;
  if(report===undefined)return undefined;
  const mount=policy.snapshots.mount,names=report.snapshots?.dates??[],snapshots=report.snapshots===undefined?undefined:{...report.snapshots,notice:report.snapshots.state==="ok"?names.length===0?meshNoticeV1("mesh.census-snapshots-none",{mount}):meshNoticeV1("mesh.census-snapshots",{count:String(names.length),mount,oldest:names[0],newest:names.at(-1)}):meshNoticeV1("mesh.census-snapshots-unavailable",{mount})};
  const notice=meshNoticeV1(report.complete?"mesh.census-complete":"mesh.census-partial",{used:gib(report.usedBytes),accounted:gib(report.accountedBytes),unaccounted:gib(report.unaccountedBytes),sibling:gib(report.volume?.siblingBytes??null),unwalked:gib(report.volume?.unwalkedBytes??null),images:gib(report.imageBytes),finished:String(report.progress.finished),open:String(report.progress.open),count:String(report.count),pending:String(report.pending)});
  if(walk)appendLine(join(directory,"collect.jsonl"),{atMs:Date.now(),name:"census",state:report.complete?"complete":"partial",bytes:report.accountedBytes,en:notice.en,de:notice.de});
  return {...report,...snapshots===undefined?{}:{snapshots},notice};
 }catch{return undefined;}
};

const meshRemoveV1=(path,deadline)=>{const size=meshTreeSizeV1(path,deadline);try{rmSync(path,{recursive:true,force:true});}catch{return {bytes:0,files:0};}return {bytes:size.bytes,files:size.files};};


/** 🧹️ Removes what a retired build image leaves of its folder (`.cache/b/<name>`): an image is retired whole, so every reader finds the folder as it is on a machine that never built the image (no receipt, no backing: the image is born again by the first opener) and not a half folder with `usage` and `v` whose receipt (`image.json`) is gone (`lstat .cache/b/o/image.json: ENOENT`). A folder is a remnant when it holds no backing and no receipt, only names of `policy.imageRemnantNames`, and its mount directory is empty and not mounted; `birth-` folders, the repository-owned images and anything else are never touched. Answers the removed folder names, never throws.
 * @see ../../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts */
export function meshRemoveImageRemnantsV1(worktree,mounted=()=>false,policy=meshPolicyV1.disk){
 const removed=[];
 try{
  if(typeof worktree!=="string"||!Array.isArray(policy.imagesDirectory)||!Array.isArray(policy.imageRemnantNames))return removed;
  const base=join(worktree,...policy.imagesDirectory);
  for(const item of readdirSync(base,{withFileTypes:true})){
   if(!item.isDirectory()||new RegExp(policy.retainedNamePattern,"u").test(item.name)||policy.repositoryOwnedImages.includes(item.name))continue;
   try{
    const directory=join(base,item.name),names=readdirSync(directory);
    if(names.some(name=>!policy.imageRemnantNames.includes(name)))continue;
    const mount=join(directory,"m");
    if(names.includes("m")){if(!lstatSync(mount).isDirectory()||readdirSync(mount).length>0||mounted(mount))continue;}
    rmSync(directory,{recursive:true,force:true});removed.push(item.name);
   }catch{}
  }
 }catch{}
 return removed;
}

/** 🧨️ Retires a build image whose state cannot be recovered: a cache folder (`.cache/b/<name>`) holding a backing (`policy.imageBackingNames`) but no receipt (`image.json`: an interrupted publication or a receipt the collector removed first), or a receipt that is not JSON, has no positive integer `size` or still carries the retired `format` member (`/size is required`, `/format is not allowed`). Every reader crashes on such a folder (`lstat .cache/b/o/image.json: ENOENT`, `Exact canonical persistent Native publication required`), and an image is a cache that is rebuilt or fetched again, so the whole folder goes and the first opener births the image again. Kept: `birth-` folders, the repository-owned images, a folder whose mounted volume a process holds or that refuses a plain detach (a `release` port lets go of an unheld volume first, as `meshReleaseImageV1` does for every retirement; without it a mounted folder stays), one whose backing or receipt is younger than `policy.imageQuietMilliseconds` (a publication may be in flight; the `usage` and `v` entries that every retry of a failing command touches do not count) and every folder with a readable receipt. Answers the removed folder names, never throws.
 * @see ../../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts */
export function meshRemoveUnrecoverableImagesV1(worktree,mounted=()=>false,nowMs=Date.now(),policy=meshPolicyV1.disk,release=undefined){
 const removed=[];
 try{
  if(typeof worktree!=="string"||!Array.isArray(policy.imagesDirectory)||!Array.isArray(policy.imageBackingNames)||typeof policy.imageQuietMilliseconds!=="number")return removed;
  const base=join(worktree,...policy.imagesDirectory);
  for(const item of readdirSync(base,{withFileTypes:true})){
   if(!item.isDirectory()||new RegExp(policy.retainedNamePattern,"u").test(item.name)||policy.repositoryOwnedImages.includes(item.name))continue;
   try{
    const directory=join(base,item.name),names=readdirSync(directory),receipt=join(directory,"image.json");
    let broken=false;
    if(names.includes("image.json")){try{const value=JSON.parse(readFileSync(receipt,"utf8"));broken=value===null||typeof value!=="object"||Array.isArray(value)||!Number.isSafeInteger(value.size)||value.size<1||"format" in value;}catch{broken=true;}}
    else broken=names.some(name=>policy.imageBackingNames.includes(name));
    const mount=join(directory,"m");
    if(!broken||(release===undefined&&mounted(mount)))continue;
    const newest=Math.max(0,...names.filter(name=>name==="image.json"||policy.imageBackingNames.includes(name)).map(name=>lstatSync(join(directory,name)).mtimeMs));
    if(nowMs-newest<policy.imageQuietMilliseconds)continue;
    if(release!==undefined&&release(mount,join(directory,"fixed.dmg"))!==null)continue;
    rmSync(directory,{recursive:true,force:true});removed.push(item.name);
   }catch{}
  }
 }catch{}
 return removed;
}

/** 🩹️ Removes the `node_modules` link of a worktree whose dependency store (`policy.dependencyStore`, below `.cache/b/d`) is not there: a retired or lost dependency image leaves the link dangling (or pointing outside the declared store), and the launcher refuses to start anything while it cannot stat the store (`Unexpected error: stat .../.cache/b/d/m/j`), so the replica never boots again. Without the link the launcher sees a cold namespace, publishes the local packages and the dependency owner births the image and syncs again. A link whose store is present, a real directory and a worktree without the link stay untouched; answers the removed link and its target, else `null`; never throws.
 * @see ../../../../../../🚀️launcher/README.md */
export function meshHealDependencyLinkV1(worktree,policy=meshPolicyV1.disk){
 try{
  if(typeof worktree!=="string"||!Array.isArray(policy.dependencyStore))return null;
  const link=join(worktree,"node_modules");
  if(!lstatSync(link).isSymbolicLink()||existsSync(join(worktree,...policy.dependencyStore)))return null;
  const target=readlinkSync(link);rmSync(link,{force:true});
  return {link,target};
 }catch{return null;}
}

/** 🧹️ Frees, in this process and without a store request, a supervisor or an import from the worktree, what the semio account owns in the order of the tiers until `floorBytes` is free or nothing is left to remove (`CollectResult` of the schema): tier 0 the retired overlay volume `~/.lv` (always, whatever the free space: unmounted with plain `umount` and its backing images removed when no process holds anything below it and no land session is live, see `reclaimOverlayVolumeV1`); tier 1 run logs and tmp older than `runLogDays`; tier 2 old code seals of the entry directory (never the digest of the boot state, never the newest `keepSeals`); tier 3 files older than `cacheDays` in the rebuildable subdirectories of the launcher cache; tier 4 stale build views older than `viewDays`; tier 5 build images and tier 6 ledger trees of the worktree cache only while the free space is below the reclaim trigger (`meshReclaimV1`), until it is back at the target above the floor. Progress goes to `<mesh>/collect.jsonl` per step and a cancel (`<mesh>/collect.cancel` newer than the run) ends the run between steps and entries. It reports freed bytes per step, the free space before and after, whether the floor is reached and, if not, exactly what blocks it: the largest remaining categories with the reason nothing more is removed. Nothing outside the categories is touched. */
export function meshCollectV1(directory,platform=meshPlatformV1(),environment=process.env,floorBytes=meshPolicyV1.disk.floorBytes,nowMs=Date.now(),imagePorts={}){
 const outputPorts=imagePorts.outputs;
 const policy=meshPolicyV1.disk,steps=[],started=Date.now(),stop=started+policy.collectMilliseconds,deadline=()=>Math.min(stop,Date.now()+policy.removeMilliseconds),base={...meshImagePortsV1(policy,environment),...imagePorts,outputs:undefined};

 const ports={...base,cancelled:base.cancelled??(()=>{try{return statSync(join(directory,"collect.cancel")).mtimeMs>=started;}catch{return false;}})},before=ports.free(),{trigger,target}=meshReclaimV1(floorBytes,policy),log=join(directory,"collect.jsonl");
 const reached=()=>{const free=ports.free();return free!==null&&free>=floorBytes;},satisfied=()=>{const free=ports.free();return free!==null&&free>=target;};
 let stopped=false;
 const plan=meshDiskPlanV1(platform,environment,outputPorts,imagePorts.only!==undefined&&!imagePorts.only.includes("build-outputs")?1:before!==null&&before<floorBytes?policy.emergency.discoverMilliseconds:undefined).filter(category=>category.tier!==null&&(imagePorts.only===undefined||imagePorts.only.includes(category.name))).sort((left,right)=>left.tier-right.tier);
 const images=[],outputs=[],emergencyRows=[],entry=meshEntryDirectoryV1(environment,platform),protectedDigest=readJson(join(entry,"state.json"))?.digest;
 const heal=()=>{const worktree=readJson(join(entry,"entry.json"))?.worktree;for(const name of meshRemoveUnrecoverableImagesV1(worktree,ports.mounted,Date.now(),policy,(mount,image)=>meshReleaseImageV1(mount,image,ports))){const notice=meshNoticeV1("mesh.image-unrecoverable-removed",{name});appendLine(log,{atMs:Date.now(),name,state:"unrecoverable-removed",bytes:0,freedBytes:0,en:notice.en,de:notice.de});}for(const name of meshRemoveImageRemnantsV1(worktree,ports.mounted,policy)){const notice=meshNoticeV1("mesh.image-remnant-removed",{name});appendLine(log,{atMs:Date.now(),name,state:"remnant-removed",bytes:0,freedBytes:0,en:notice.en,de:notice.de});}const healed=meshHealDependencyLinkV1(worktree,policy);if(healed===null)return;const notice=meshNoticeV1("mesh.dependency-link-retired",{link:healed.link,target:healed.target});appendLine(log,{atMs:Date.now(),name:"node_modules",state:"retired",path:healed.link,bytes:0,freedBytes:0,en:notice.en,de:notice.de});};
 heal();
 for(const category of plan){
  if((satisfied()&&category.mode!=="retired")||Date.now()>=stop)break;
  if(ports.cancelled()){stopped=true;if(category.mode!=="images"&&category.mode!=="ledger")continue;}
  let bytes=0,files=0,note;
  if(category.mode==="aged"){
   const days=category.name==="build-views"?policy.viewDays:policy.runLogDays,hurry=category.name==="build-views"&&ports.free()!==null&&ports.free()<floorBytes,open=hurry?{...emergencyPortsV1(policy.emergency,ports.free,environment),...ports.emergency}.open():null;
   for(const root of category.roots){let items=[];try{items=readdirSync(root,{withFileTypes:true});}catch{}
    for(const item of items){
     if(category.suffix!==undefined&&!item.name.endsWith(category.suffix))continue;
     const path=join(root,item.name);let age;try{age=nowMs-lstatSync(path).mtimeMs;}catch{continue;}
     if(age<days*86_400_000&&!(hurry&&open!==null&&age>=policy.emergency.buildViewsAgeMilliseconds&&emergencyHoldersV1(open,[path,realpathSync(path)],[process.pid,process.ppid]).length===0))continue;
     const row=meshRemoveV1(path,deadline());bytes+=row.bytes;files+=row.files;
    }}
  }else if(category.mode==="seals"){
   for(const base of category.roots){
    let seals=[];
    try{seals=readdirSync(base,{withFileTypes:true}).filter(item=>item.isDirectory()&&/^[0-9a-f]{64}$/u.test(item.name)).map(item=>({name:item.name,time:lstatSync(join(base,item.name)).mtimeMs})).sort((left,right)=>right.time-left.time);}catch{}
    for(const seal of seals.slice(policy.keepSeals)){if(seal.name===protectedDigest)continue;const row=meshRemoveV1(join(base,seal.name),deadline());bytes+=row.bytes;files+=row.files;}
   }
  }else if(category.mode==="images"){
   const rows=meshRetireImagesV1(directory,category,floorBytes,nowMs,stop,ports);images.push(...rows);if(rows.length===0)continue;
   for(const row of rows)if(row.state==="removed"){bytes+=row.bytes;files++;}
   if(rows.some(row=>row.state==="timed-out"))note="timed out";
   if(rows.some(row=>row.state==="cancelled"))stopped=true;
  }else if(category.mode==="ledger"){
   if(typeof category.worktree!=="string"||ports.free()===null||ports.free()>=trigger||meshLedgerTreesV1(category.worktree).length===0&&meshUndeclaredCacheV1(category.worktree)===undefined)continue;
   const row=meshCollectLedgerV1(directory,category.worktree,nowMs,stop,ports,ports.cancelled,ports.free()<floorBytes),rest=row.note===undefined?meshCollectUndeclaredV1(directory,category.worktree,nowMs,stop,ports,ports.cancelled,ports.free()<floorBytes,satisfied,environment):{bytes:0,files:0};bytes+=row.bytes+rest.bytes;files+=row.files+rest.files;note=row.note??rest.note;if(note==="cancelled")stopped=true;
  }else if(category.mode==="emergency"){
   if(typeof category.worktree!=="string"||ports.free()===null||ports.free()>=floorBytes)continue;
   const row=emergencyCollectV1({worktree:category.worktree,policy:policy.emergency,prefix:policy.retainedBirthPrefix,floorBytes,targetBytes:target,nowMs,deadline:stop,cancelled:ports.cancelled,volumeBytes:meshVolumeV1(environment).volumeBytes,audit:entry=>{appendLine(join(directory,"gate.jsonl"),{atMs:Date.now(),verb:"collect",...entry});appendLine(log,{atMs:Date.now(),name:"repository-partitions",...entry,state:entry.event});}},{...emergencyPortsV1(policy.emergency,ports.free,environment),...ports.emergency},row=>{
    const notice=meshNoticeV1(row.key,row.params);const cancelled=(row.cancelled??[]).map(entry=>({...entry,notice:meshNoticeV1("mesh.emergency-cancelled",{free:entry.free,critical:entry.critical,pid:entry.pid,command:entry.command,name:row.id,size:`${Math.round(entry.bytes/2**30*100)/100} GiB`})}));const cwd=row.cwd===undefined?undefined:meshNoticeV1(row.cwd.key,row.cwd.params);emergencyRows.push({id:row.id,kind:row.kind,bytes:row.bytes,freedBytes:row.freedBytes,state:row.state,notice,...cancelled.length>0?{cancelled}:{},...cwd===undefined?{}:{cwd}});
    appendLine(log,{atMs:Date.now(),name:"repository-partitions",state:row.state,path:row.id,bytes:row.bytes,freedBytes:row.freedBytes,en:notice.en,de:notice.de,...cwd===undefined?{}:{cwdEn:cwd.en,cwdDe:cwd.de},...cancelled.length>0?{cancelled:cancelled.map(entry=>({pid:entry.pid,command:entry.command,en:entry.notice.en,de:entry.notice.de}))}:{}});
   });
   if(!row.active||(row.rows.length===0&&row.note===undefined))continue;
   bytes+=row.bytes;files+=row.files;note=row.note;if(note==="cancelled")stopped=true;
  }else if(category.mode==="retired"){
   const request={policy:policy.emergency,home:category.home,worktree:category.worktree,platform:process.platform,floorBytes,targetBytes:target,nowMs,deadline:Math.min(stop,Date.now()+policy.emergency.reclaimMilliseconds),cancelled:ports.cancelled},reach={...reclaimPortsV1({...emergencyPortsV1(policy.emergency,ports.free,environment),...ports.emergency},policy.emergency),...ports.reclaim};
   const row=reclaimOverlayVolumeV1(request,reach,row=>{
    const notice=meshNoticeV1(row.key,row.params);emergencyRows.push({id:row.id,kind:row.kind,bytes:row.bytes,freedBytes:row.freedBytes,state:row.state,notice});
    appendLine(log,{atMs:Date.now(),name:category.name,state:row.state,path:row.id,bytes:row.bytes,freedBytes:row.freedBytes,en:notice.en,de:notice.de});
   });
   if(!row.active)continue;
   bytes+=row.bytes;files+=row.files;
  }else if(category.mode==="reclaim"){
   if(ports.free()===null||ports.free()>=floorBytes)continue;
   const request={policy:policy.emergency,home:category.home,worktree:category.worktree,platform:process.platform,floorBytes,targetBytes:target,nowMs,deadline:Math.min(stop,Date.now()+policy.emergency.reclaimMilliseconds),cancelled:ports.cancelled},reach={...reclaimPortsV1({...emergencyPortsV1(policy.emergency,ports.free,environment),...ports.emergency},policy.emergency),...ports.reclaim};
   const row=(category.name==="local-snapshots"?reclaimSnapshotsV1:category.name==="tool-caches"?reclaimCachesV1:category.name==="rust-contents"?reclaimRustContentsV1:reclaimLeftoversV1)(request,reach,row=>{
    const notice=meshNoticeV1(row.key,row.params);emergencyRows.push({id:row.id,kind:row.kind,bytes:row.bytes,freedBytes:row.freedBytes,state:row.state,notice});
    appendLine(log,{atMs:Date.now(),name:category.name,state:row.state,path:row.id,bytes:row.bytes,freedBytes:row.freedBytes,en:notice.en,de:notice.de});
   });
   if(!row.active||!row.rows.some(item=>item.state==="removed"||item.state==="thinned"||item.state==="failed"||item.state==="timed-out"||item.state==="would-remove"))continue;
   bytes+=row.bytes;files+=row.files;note=row.note;if(note==="cancelled")stopped=true;
  }else if(category.mode==="births"){
   if(!category.roots.some(root=>existsSync(root))||ports.free()===null||ports.free()>=trigger)continue;
   const row=meshCollectRetainedBirthsV1(directory,category.roots,nowMs,stop,ports,ports.cancelled);bytes+=row.bytes;files+=row.files;note=row.note;if(note==="cancelled")stopped=true;
  }else if(category.mode==="build-outputs"){
   if(typeof category.worktree!=="string"||ports.free()===null||ports.free()>=trigger)continue;
   if(category.outputs.length===0){outputs.push(...category.excluded.slice(0,policy.buildOutputs.maximumRows).map(row=>({rel:row.rel,kind:row.kind,bytes:0,files:0,state:"kept",reason:row.reason})));if(!category.unverified&&!category.partial)continue;const why=category.unverified?"unverified":category.partial?"discovery timed out":"none found",notice=meshNoticeV1("mesh.build-outputs-unverified",{reason:{en:category.unverified?"git does not answer for this worktree (no repository here, or git is missing), so ignored and tracked paths cannot be told apart":category.partial?"the search of the worktree ran out of time before it found a candidate":"the worktree holds no build output candidate",de:category.unverified?"git antwortet für diesen Arbeitsbaum nicht (kein Repository hier oder git fehlt), ignorierte und versionierte Pfade lassen sich nicht unterscheiden":category.partial?"die Suche im Arbeitsbaum ging die Zeit aus, bevor sie einen Kandidaten fand":"der Arbeitsbaum enthält keinen Kandidaten für Build-Ausgaben",key:why}});appendLine(log,{atMs:Date.now(),name:"build-outputs",state:why,en:notice.en,de:notice.de});steps.push({tier:category.tier,name:category.name,bytes:0,files:0,note:why});continue;}
   const row=buildOutputsCollectV1(category.worktree,ports.free()<floorBytes?{...policy.buildOutputs,ageMilliseconds:Math.min(policy.buildOutputs.ageMilliseconds,policy.emergency.buildOutputsAgeMilliseconds)}:policy.buildOutputs,nowMs,category.ports,{eligible:category.outputs,pressure:ports.free()<floorBytes,until:satisfied,cancelled:ports.cancelled,deadline:stop,progress:({row})=>{
    const size=`${Math.round(row.bytes/2**20)} MiB`;
    if(row.state==="removed")appendLine(log,{atMs:Date.now(),name:"build-outputs",state:"removed",path:row.rel,bytes:row.bytes,...meshNoticeV1("mesh.build-output-removed",{path:row.rel,size,age:Math.floor(policy.buildOutputs.ageMilliseconds/3_600_000)})});
    else if(row.state==="failed")appendLine(log,{atMs:Date.now(),name:"build-outputs",state:"failed",path:row.rel,bytes:row.bytes,...meshNoticeV1("mesh.build-output-failed",{path:row.rel,size,error:row.error})});
    else appendLine(log,{atMs:Date.now(),name:"build-outputs",state:row.state,path:row.rel,bytes:row.bytes,...meshNoticeV1("mesh.build-output-kept",{path:row.rel,size,reason:row.reason??row.state})});
   }});
   bytes+=row.bytes;files+=row.files;note=row.note;outputs.push(...row.rows);if(note==="cancelled")stopped=true;
  }else if(category.mode==="files-aged"){
   const limit=nowMs-policy.cacheDays*86_400_000;
   for(const root of category.roots){
    const stack=[root];
    while(stack.length>0&&Date.now()<stop){
     const current=stack.pop();let items=[];try{items=readdirSync(current,{withFileTypes:true});}catch{}
     for(const item of items){const path=join(current,item.name);
      if(item.isDirectory())stack.push(path);
      else try{const info=lstatSync(path);if(info.mtimeMs<limit){const size=info.blocks===undefined?info.size:info.blocks*512;rmSync(path,{force:true});bytes+=size;files++;}}catch{}}
    }
    if(Date.now()>=stop)note="timed out";
   }
  }
  steps.push({tier:category.tier,name:category.name,bytes,files,...note===undefined?{}:{note}});
  appendLine(log,{atMs:Date.now(),name:category.name,state:"step",bytes,files,freeBytes:ports.free()});
  if(stopped)break;
 }
 heal();
 const census=stopped?undefined:meshCensusV1(directory,environment,meshVolumeV1(environment).usedBytes);
 const after=ports.free(),done=reached(),remaining=meshDiskCensusV1(platform,environment,Math.min(policy.censusMilliseconds,policy.remainingCensusMilliseconds),outputPorts).slice(0,6);
 const claimed=steps.reduce((sum,row)=>sum+row.bytes,0)+emergencyRows.reduce((sum,row)=>sum+(row.freedBytes??0),0);
 const freed=before!==null&&after!==null?(claimed===0?0:Math.max(0,after-before)):claimed;
 const blocked=done?[]:remaining.filter(row=>row.bytes!==null&&row.bytes>0).map(row=>({name:row.name,bytes:row.bytes,reason:row.tier===null?"census-only":row.tier===5?"image-held":row.tier===7?"build-output-held":row.tier===11||row.tier===12?"repository-held":row.tier===1||row.tier===4||row.tier===6?"not-aged":row.tier===2?"newest-seals-kept":"young"}));
 return {floorBytes,freeBeforeBytes:before,freeAfterBytes:after,freedBytes:freed,reached:done,...stopped?{cancelled:true}:{},steps,planned:plan.map(category=>category.name),remaining,blocked,images,emergency:emergencyRows,...census===undefined?{}:{census},outputs:outputs.sort((left,right)=>right.bytes-left.bytes).slice(0,policy.buildOutputs.maximumRows)};
}

const appendLine=(file,row)=>{try{mkdirSync(dirname(file),{recursive:true});appendFileSync(file,`${JSON.stringify(row)}\n`);}catch{}};

/** 🗃️ How many gate transcripts `<mesh>/gate-transcripts` keeps: the oldest by modification time beyond `keep` are removed once it holds `keep+slack` files, so a busy gate stays within a bounded disk budget. */
export const meshTranscriptRetentionV1=Object.freeze({keep:2000,slack:100});

/** 📼️ Writes the owner-only transcript `<mesh>/gate-transcripts/<id>.json` (schema `👷️worker-status/🧬️transcript.json`) atomically, bounds the folder and returns the capture state the index row records: `present` or `failed`.
 * @see ../../../👷️worker-status/🧬️transcript.json */
export function meshWriteTranscriptV1(directory,record,retention=meshTranscriptRetentionV1){
 const folder=join(directory,"gate-transcripts");
 try{
  mkdirSync(folder,{recursive:true,mode:0o700});chmodSync(folder,0o700);
  writeAtomic(join(folder,`${record.id}.json`),JSON.stringify(record),0o600);
 }catch{return "failed";}
 try{
  const names=readdirSync(folder).filter(name=>/^[a-f0-9]{32}\.json$/u.test(name));
  if(names.length>retention.keep+retention.slack)for(const {name} of names.map(name=>({name,at:statSync(join(folder,name)).mtimeMs})).sort((left,right)=>left.at-right.at).slice(0,names.length-retention.keep))rmSync(join(folder,name),{force:true});
 }catch{}
 return "present";
}

/** 🚪️ The forced command of the mesh sshd: judges `SSH_ORIGINAL_COMMAND`, refuses with a typed notice (exit 77) or runs the verb and prints one JSON line. An admitted verb first appends its start (`<mesh>/gate-starts.jsonl`, schema `👷️worker-status/🧬️activity.json`); every call then writes its transcript (the exact stdout line, empty stderr, monotonic duration) and last appends its outcome with the same `id` to `<mesh>/gate.jsonl`, so a start without an outcome is a running or interrupted command.
 * @see ../../../👷️worker-status/🧬️activity.json */
export async function meshGateV1(peer,command,directory=meshDirectoryV1(),platform=meshPlatformV1()){
 const verdict=meshGateVerdictV1(command??""),atMs=Date.now(),clock=performance.now(),id=randomBytes(16).toString("hex"),log=join(directory,"gate.jsonl");
 const finish=(status,answer,row)=>{
  const finishedAtMs=Math.max(atMs,Date.now()),durationMs=Math.max(0,Math.round(performance.now()-clock));
  const capture=meshWriteTranscriptV1(directory,{version:1,id,peer,atMs,finishedAtMs,durationMs,command:String(command??""),exitCode:status,stdout:`${JSON.stringify(answer)}\n`,stderr:""});
  appendLine(log,{id,atMs,...row,finishedAtMs,durationMs,exitCode:status,capture});
  return {status,answer};
 };
 if(!verdict.ok){const notice=meshNoticeV1("gate.refused",{verb:verdict.verb??String(command??"").split(" ")[0].slice(0,40),caller:peer,reason:meshNoticeV1(`reason.${verdict.reason}`)});return finish(77,{ok:false,reason:verdict.reason,notice},{peer,command:String(command??"").slice(0,200),ok:false,reason:verdict.reason});}
 appendLine(join(directory,"gate-starts.jsonl"),{version:1,id,atMs,pid:process.pid,peer,verb:verdict.verb});
 try{
  const origin=verdict.verb==="ping"?readJson(join(directory,"origin.json"))?.originId:undefined;
  const args=verdict.args,result=verdict.verb==="ping"?{atMs,originId:typeof origin==="string"&&new RegExp(meshSchemaV1.definitions.Origin.pattern,"u").test(origin)?origin:null}:verdict.verb==="status"?meshGateStatusV1(directory,platform):verdict.verb==="stopped"?meshProcessCensusV1(directory,Date.now(),platform):verdict.verb==="resume"?meshResumeV1(directory,args,platform):verdict.verb==="restart-replica"?meshRestartReplicaV1(platform):verdict.verb==="restart-ready"?meshRestartReadyV1(platform):verdict.verb==="rebaseline"?meshRebaselineV1(args.length===1,platform):verdict.verb==="sync-on"?meshSyncOnV1(platform):verdict.verb==="sync-off"?meshSyncOffV1(platform):verdict.verb==="adopt"?await meshAdoptV1(args[0],process.stdin,platform):verdict.verb==="reap"?await meshReapV1(directory,platform):verdict.verb==="end-orphans"?await meshEndOrphansV1(platform):verdict.verb==="log"?meshLogV1(platform):verdict.verb==="collect"?meshCollectV1(directory,platform):verdict.verb==="listing"?await meshListingV1(process.stdin,platform):verdict.verb==="sweep-lost"?await meshSweepLostV1(process.stdin,platform):verdict.verb==="read"?await meshReadV1(process.stdin,platform):verdict.verb==="lost"?await meshLostV1(process.stdin,platform):verdict.verb==="service"?meshServiceV1(platform):undefined;
  if(verdict.verb==="collect"&&result.reached===false&&result.freedBytes===0){
   const gib=bytes=>bytes===null?"?":(bytes/1073741824).toFixed(1),blocked=result.blocked.slice(0,4).map(row=>`${row.name} ${gib(row.bytes)} GiB (${row.reason})`).join(", "),notice=meshNoticeV1("gate.failed",{verb:"collect",caller:peer,error:`freed nothing, free ${gib(result.freeBeforeBytes)} of floor ${gib(result.floorBytes)} GiB${result.steps.some(step=>step.note==="timed out")?", timed out":""}; blocked by: ${blocked===""?"nothing named":blocked}`});
   return finish(1,{ok:false,verb:"collect",result,notice},{peer,verb:"collect",ok:false,error:notice.en});
  }
  const notice=meshNoticeV1("gate.done",{verb:verdict.verb,caller:peer,result:JSON.stringify(result).slice(0,160)});
  return finish(0,{ok:true,verb:verdict.verb,result,notice},{peer,verb:verdict.verb,args,ok:true});
 }catch(error){const notice=meshNoticeV1("gate.failed",{verb:verdict.verb,caller:peer,error:String(error.message??error).slice(0,200)});return finish(1,{ok:false,verb:verdict.verb,notice},{peer,verb:verdict.verb,ok:false,error:notice.en});}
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

/** 🔊️ The first bytes the listener of `port` sends on loopback within `timeoutMs` (up to a line break), `""` when it accepts and stays silent or resets or nothing listens: the input of `meshBannerOkV1`. */
export function meshLoopbackBannerV1(port,timeoutMs){
 return new Promise(done=>{
  let text="";const socket=netConnect({host:"127.0.0.1",port}),finish=()=>{clearTimeout(timer);socket.destroy();done(text);},timer=setTimeout(finish,timeoutMs);
  socket.on("data",chunk=>{text+=chunk.toString("latin1");if(text.includes("\n")||text.length>255)finish();});
  socket.on("error",finish);socket.on("close",finish);
 });
}

/** 🛡️ The mesh service: keeps the sshd of `<mesh>/sshd_config` running (restart after an exit with a back-off of 1 s doubling to 60 s), restarts it when the configuration or its host key changed, bounds its log and writes `<mesh>/serve.json` every 5 s. Touches nothing outside the mesh directory. */
export async function meshServeV1(directory=meshDirectoryV1(),platform=meshPlatformV1()){
 let sshd=meshBinaryV1("sshd",platform);const config=join(directory,"sshd_config"),logFile=join(directory,"sshd.log");
 if(sshd===undefined){say(meshNoticeV1("mesh.sshd-missing",{platform,candidates:meshBinaryCandidatesV1("sshd",platform,null).join(", ")}));for(let minute=0;sshd===undefined&&minute<60;minute++){await sleep(60_000);sshd=meshBinaryV1("sshd",platform);}if(sshd===undefined)return 1;}
 let child,stopping=false,delay=1000,started=0,check={failures:0,restarts:[]},checkedAt=0,closureAt=0,escalate=false;
 const origin=readJson(join(directory,"origin.json")),rule=meshPolicyV1.selfCheck;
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
  if(Date.now()-closureAt>=rule.closureMilliseconds){closureAt=Date.now();if(typeof origin?.source==="string"){const healed=meshClosureHealV1({directory,source:origin.source});if(healed.action==="healed")say(meshNoticeV1("mesh.closure-healed",{origin:origin.originId??"-",count:String(healed.installed.length),files:healed.installed.join(", ")}));}}
  if(child!==undefined&&Date.now()-started>rule.timeoutMilliseconds&&Date.now()-checkedAt>=rule.intervalMilliseconds){
   checkedAt=Date.now();
   const step=meshSelfCheckStepV1(check,meshBannerOkV1(await meshLoopbackBannerV1(meshPolicyV1.port,rule.timeoutMilliseconds)),Date.now(),meshPolicyV1);check=step.state;
   if(step.action==="restart-sshd"){say(meshNoticeV1("mesh.selfcheck-restart-sshd",{origin:origin?.originId??"-"}));child.kill("SIGTERM");await sleep(500);}
   if(step.action==="restart-service"){say(meshNoticeV1("mesh.selfcheck-restart-service",{origin:origin?.originId??"-"}));child.kill("SIGTERM");escalate=true;break;}
  }
  try{writeAtomic(join(directory,"serve.json"),JSON.stringify({version:1,pid:process.pid,sshdPid:child?.pid??null,atMs:Date.now()}));}catch{}
 }
 return escalate?1:0;
}

const option=(argv,name)=>{const index=argv.indexOf(`--${name}`);return index>=0?argv[index+1]:argv.find(arg=>arg.startsWith(`--${name}=`))?.slice(name.length+3);};

async function main(argv){
 const [command,...rest]=argv,directory=basename(fileURLToPath(import.meta.url))==="mesh.mjs"?here:meshDirectoryV1(),platform=meshPlatformV1();
 if(command==="gate"){const outcome=await meshGateV1(rest[0]??"unknown",process.env.SSH_ORIGINAL_COMMAND,directory,platform);process.stdout.write(`${JSON.stringify(outcome.answer)}\n`);return outcome.status;}
 if(command==="serve")return meshServeV1(directory,platform);
 if(command==="open"){let answer="opens";try{const descriptor=openSync(String(rest[0]),"r");try{readSync(descriptor,Buffer.alloc(1),0,1,0);}finally{closeSync(descriptor);}}catch(error){answer=error?.code==="EPERM"||error?.code==="EACCES"?"denied":error?.code==="ENOENT"?"missing":"error";}writeSync(1,`${answer}\n`);return 0;}
 if(command==="kind"){let kind="error";try{const info=lstatSync(String(rest[0]));kind=info.isSymbolicLink()?"symlink":info.isFile()?"file":info.isDirectory()?"directory":info.isFIFO()?"fifo":info.isSocket()?"socket":"device";}catch(error){kind=error?.code==="ENOENT"?"missing":"error";}writeSync(1,`${kind}\n`);return 0;}
 if(command==="parts"){const nowMs=Number(rest[0])||Date.now(),emit=(part,value)=>writeSync(1,`${JSON.stringify({part,value})}\n`);let last=0;meshTraceV1=(path,force=false)=>{const now=Date.now();if(force||now-last>=200){last=now;emit("at",String(path).slice(0,160));}};emit("boot",meshBootStatusV1(platform,nowMs));emit("disk",meshDiskStatusV1(directory,platform,nowMs));return 0;}
 if(command==="collect"){const result=meshCollectV1(directory,platform);process.stdout.write(`${JSON.stringify(result)}\n`);return result.reached?0:1;}
 const origin=readJson(join(directory,"origin.json")),storeRoot=option(rest,"store")??origin?.storeRoot;
 if(command==="call"){
  const [peer,verb,...args]=rest.filter(arg=>!arg.startsWith("--store")),entry=meshReadStoreV1(storeRoot).roster.find(row=>row.originId===peer);
  if(entry===undefined){process.stdout.write(`${JSON.stringify({ok:false,notice:meshNoticeV1("mesh.peer-unreachable",{peer,error:"not in the roster / nicht im Verzeichnis"})})}\n`);return 2;}
  let stdin;if(verb==="adopt"){try{stdin=meshAdoptStdinV1(storeRoot,args[0]);}catch(error){process.stdout.write(`${JSON.stringify({ok:false,notice:meshNoticeV1("mesh.peer-unreachable",{peer,error:error.message})})}\n`);return 2;}}
  if(stdin===undefined&&meshPolicyV1.verbs[verb]?.input==="json"){try{const body=JSON.stringify(process.stdin.isTTY?{}:await lostReadJsonV1(process.stdin,meshPolicyV1.lost.maximumInputBytes));stdin=pipe=>{pipe.end(body);};}catch(error){process.stdout.write(`${JSON.stringify({ok:false,notice:meshNoticeV1("mesh.peer-unreachable",{peer,error:error.message})})}\n`);return 2;}}
  const outcome=await meshCallV1({peer:entry,verb,args,directory,stdin,...verb==="adopt"?{timeoutSeconds:900}:{}});process.stdout.write(`${JSON.stringify(outcome.answer??{ok:false,status:outcome.status,error:outcome.error})}\n`);return outcome.status;
 }
 if(command==="revoke"){const [kind,value]=rest;const notice=meshRevokeV1(storeRoot,{kind,value,byOrigin:origin?.originId??"unknown",atMs:Date.now(),reason:option(rest,"reason")??""});say(notice);return 0;}
 if(command==="provision"){const result=meshProvisionV1({storeRoot,originId:option(rest,"origin")??origin?.originId,worktree:option(rest,"worktree")??origin?.worktree});for(const notice of result.notices)say(notice);say(meshNoticeV1("mesh.provisioned",{origin:option(rest,"origin")??origin?.originId,port:String(meshPolicyV1.port),accepted:String(result.accepted),known:String(result.known)}));return 0;}
 if(command==="enrol"){
  const worktree=option(rest,"worktree")??origin?.worktree??undefined,machine=worktree===undefined?undefined:readJson(join(worktree,".cache","f","machine.json")),originId=option(rest,"origin")??origin?.originId??machine?.originId,store=storeRoot??machine?.storeRoot;
  if(typeof originId!=="string"||typeof store!=="string"){process.stderr.write("enrol needs --worktree of a machine with .cache/f/machine.json, or --origin and --store / enrol braucht --worktree einer Maschine mit .cache/f/machine.json oder --origin und --store\n");return 2;}
  const plan=meshEnrolPlanV1(meshEnrolFactsV1({directory,storeRoot:store,originId,worktree})),result=meshProvisionV1({storeRoot:store,originId,worktree});
  for(const notice of result.notices)say(notice);
  say(meshNoticeV1("mesh.enrolled",{origin:originId,steps:plan.length===0?"-":plan.join(", "),accepted:String(result.accepted),known:String(result.known)}));
  process.stdout.write(`${JSON.stringify({plan,accepted:result.accepted,known:result.known,service:result.service})}\n`);return 0;
 }
 if(command==="reach"){
  if(typeof storeRoot!=="string"||typeof origin?.originId!=="string"){process.stderr.write("reach needs a provisioned mesh directory or --store / reach braucht ein eingerichtetes Netzverzeichnis oder --store\n");return 2;}
  for(const row of meshReachReadV1({storeRoot,self:origin.originId}))process.stdout.write(`${JSON.stringify(row)}\n`);return 0;
 }
 process.stderr.write("usage: mesh.mjs gate <peer> | serve | collect | call <peer> <verb> [args] | provision --store <root> --origin <id> | enrol [--worktree <path>] | reach | revoke origin|key <value> --reason <text>\n");
 return 2;
}

const entryFile=process.argv[1];
if(entryFile!==undefined&&(()=>{try{return fileURLToPath(import.meta.url)===entryFile||basename(entryFile)==="mesh.mjs"&&dirname(entryFile)===here;}catch{return false;}})()){
 process.exitCode=await main(process.argv.slice(2));
}
