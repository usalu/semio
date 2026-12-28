/** 🏠 Where the one graph service of one identity lives: the sealed implementation digest, the checkout root and the machine state root. Two checkouts, two state roots or two code versions never share a service. */
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readdirSync,rmSync,statSync} from "node:fs";
import {tmpdir,userInfo} from "node:os";
import {dirname,join} from "node:path";
import {createRequire} from "node:module";
import {fileURLToPath} from "node:url";
import {machineStateIdentityV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {canonicalRootV1,worktreeIdV1} from "../🟨️.mjs";

/** 🔢 The workspace identity of a checkout: the twelve hex digits of its canonical root. */
export function workspaceIdV1(root){return worktreeIdV1(canonicalRootV1(root));}

/** 🚫 The longest socket path the platform accepts in `sockaddr_un` (104 on macOS, 108 on Linux, less the terminator and a margin). */
export const HOST_SOCKET_BYTES_V1=96;

/** 🧭 The checkout a directory belongs to: the nearest ancestor holding `.git` or `.🧬semio`, else the directory itself, in its canonical spelling. */
export function checkoutRootOfV1(directory=process.cwd()){
 const start=canonicalRootV1(directory);
 for(let at=start;;at=dirname(at)){
  if(existsSync(join(at,".git"))||existsSync(join(at,".🧬semio")))return at;
  if(dirname(at)===at)return start;
 }
}

/** 🪵 How many host logs the machine state directory keeps. */
export const HOST_LOG_KEEP_V1=16;

/** 🪵 Where the log of the host service lives: `<machine state>/f/host-log/host-<tag>.log` (the machine state is the `.cache` of the checkout when none is declared, so the log never sits in a temporary folder the system sweeps) (the machine state is the `.cache` of the checkout when none is declared, so the log never sits in a temporary folder that the system sweeps), beside the slice logs, because the runtime directory sits below the temporary directory, which a cleaner may empty while the service still writes to it; without a machine state directory the log stays in the runtime directory. */
export function hostLogPathV1(state,directory,tag){return state===""?join(directory,"host-"+tag+".log"):join(state,"f","host-log","host-"+tag+".log");}

/** 🪵 Creates the directory of a host log and removes all but the newest `keep-1` other host logs there (by modification time), so the log about to be opened is one of the newest `keep`. */
export function prepareHostLogV1(log,keep=HOST_LOG_KEEP_V1){
 const directory=dirname(log),own=log.slice(directory.length+1);
 mkdirSync(directory,{recursive:true,mode:0o700});
 try{
  const rows=readdirSync(directory).filter(name=>/^host-[a-f0-9]{12}\.log$/u.test(name)&&name!==own).map(name=>({name,at:statSync(join(directory,name)).mtimeMs})).sort((a,b)=>b.at-a.at);
  for(const row of rows.slice(Math.max(0,keep-1)))rmSync(join(directory,row.name),{force:true});
 }catch{}
}

/** 🛑 Raised when no runtime directory of this account can hold the socket of the service; carries both languages and the directory that was too long. */
export class HostRuntimePathErrorV1 extends Error{
 constructor(base,bytes){
  super("The graph service has no usable socket path below "+base+" ("+bytes+" bytes, at most "+HOST_SOCKET_BYTES_V1+"): set XDG_RUNTIME_DIR or TMPDIR to a shorter directory of your own / Der Graphdienst hat unter "+base+" keinen nutzbaren Socket-Pfad ("+bytes+" Bytes, höchstens "+HOST_SOCKET_BYTES_V1+"): XDG_RUNTIME_DIR oder TMPDIR auf ein kürzeres eigenes Verzeichnis setzen");
  this.name="HostRuntimePathErrorV1";this.code="runtime-path";this.base=base;this.bytes=bytes;
 }
}

/** 🔐️ Verifies the pinned partition and its door against their distinct claimed identities. */
export function validateHostPartitionIdentityV1(group,claimedGroup,door,claimedDoor,implementation){
 if(group!==claimedGroup)throw Error("The sealed host partition digest disagrees");
 if(door!==claimedDoor)throw Error("The sealed host door digest disagrees");
 if(group!==implementation)throw Error("The sealed host implementation digest disagrees");
}

/** 🧬️ The utility snapshot and loader actually executed by a sealed host. */
export function hostExecutionFingerprintV1(environment,implementation,root){
 const token=environment.SEMIO_SEALED_PARTITION_PIN;if(!token)return undefined;
 const require=createRequire(import.meta.url),scope=require("../../../../🏛️sealed/🪪️pin-scope/🟦️.ts"),retention=require("../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts"),key=require("../../../../⌨️command/🧭️selection/🔑️key/🟦️.ts");
 if(scope.pinScopeV1(environment)!=="inherit")throw Error("An owned sealed host partition is required");
 const store=retention.partitionRootOfV1(root,environment),group=retention.readPartitionPinV1(store,token);
 if(!group)throw Error("The sealed host partition pin is unavailable");
 const digest=retention.partitionGroupDigestV1(group);
 validateHostPartitionIdentityV1(digest,environment.SEMIO_SEALED_PARTITION_DIGEST,group.door.digest,environment.SEMIO_SEALED_DOOR_DIGEST,implementation);
 const entry=key.repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../../⌨️command/🧰️utility/🟦️.ts",import.meta.url))),utility=group.kernels.find(row=>row.entry===entry);
 if(!utility)throw Error("The sealed host utility is unavailable");
 return createHash("sha256").update(JSON.stringify([utility.entry,utility.digest,utility.loader])).digest("hex");
}

/** 📍 Runtime directory, socket or pipe, key, descriptor and start lock of the host service of one identity (implementation digest, checkout root, machine state root); the socket path is derived below the per-user runtime base in at most two spellings and never moves to a shared folder: when neither fits it raises `HostRuntimePathErrorV1`. See https://pkg.go.dev/os#TempDir */
export function hostEndpointsV1(implementation,environment=process.env,platform=process.platform,user=undefined,root=undefined,executionOverride=undefined){
 const owner=user??(()=>{try{return String(userInfo().uid);}catch{return"0";}})(),checkout=checkoutRootOfV1(root),state=machineStateIdentityV1(checkout,environment)??"",execution=executionOverride===null?undefined:executionOverride??hostExecutionFingerprintV1(environment,implementation,checkout);
 if(execution!==undefined&&!/^[0-9a-f]{64}$/u.test(execution))throw Error("Valid host execution fingerprint required");
 const logState=state===""?join(checkout,".cache"):state,tag=createHash("sha256").update("semio-repo-host-v2\0"+implementation+"\0"+checkout+"\0"+state+(execution===undefined?"":"\0"+execution)).digest("hex").slice(0,12),identity={implementation,root:checkout,state,...execution===undefined?{}:{execution}};
 if(platform==="win32"){
  const directory=join(environment.LOCALAPPDATA||tmpdir(),"semio","repo","host");
  return{tag,identity,directory,endpoint:"\\\\.\\pipe\\semio-repo-host-"+owner+"-"+tag,key:join(directory,"key-"+tag),descriptor:join(directory,"host-"+tag+".json"),lock:join(directory,"start-"+tag+".lock"),log:hostLogPathV1(logState,directory,tag),exits:dirname(hostLogPathV1(logState,directory,tag))};
 }
 const base=environment.XDG_RUNTIME_DIR||(environment.TMPDIR||"/tmp").replace(/\/+$/u,""),socket="h-"+tag+".sock";
 const directory=[join(base,"semio-repo",owner),join(base,"sr"+owner)].find(candidate=>Buffer.byteLength(join(candidate,socket))<=HOST_SOCKET_BYTES_V1);
 if(directory===undefined)throw new HostRuntimePathErrorV1(base,Buffer.byteLength(join(base,"sr"+owner,socket)));
 return{tag,identity,directory,endpoint:join(directory,socket),key:join(directory,"key-"+tag),descriptor:join(directory,"host-"+tag+".json"),lock:join(directory,"start-"+tag+".lock"),log:hostLogPathV1(logState,directory,tag),exits:dirname(hostLogPathV1(logState,directory,tag))};
}
