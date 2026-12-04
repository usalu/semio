import {appendFileSync,createWriteStream,mkdirSync} from "node:fs";
import {resolve,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const runPrefix="supervisor-"+Date.now()+"-"+process.pid;
export function readOwnedReadyV1(kind,line){
 const match=kind==="hub"?/^\[dev-local-hub\] ready at (http:\/\/[^\s;]+);/u.exec(line):kind==="shell"?/^\[dev\] serving s for agent .+ at (http:\/\/\S+)$/u.exec(line):null;
 if(!match)return null;try{const url=new URL(match[1]);if(url.protocol!=="http:"||!["127.0.0.1","0.0.0.0"].includes(url.hostname)||!url.port||url.username||url.password||url.pathname!=="/"||url.search||url.hash)return null;url.hostname="127.0.0.1";return url.href;}catch{return null;}
}
export function assertOfferedV1(value){if(!value||typeof value!=="object"||value.offered!==true)throw Error("The local session broker is not offered");}

export function assertOneJobSupervisorGrantV1(grant){
 if(grant?.jobs!==1||!Number.isSafeInteger(grant.reservedMegabytes)||grant.reservedMegabytes<3072)throw Error("One live repository capacity grant of at least 3072 MiB and exactly one job required");
}

async function main(){
 const args=process.argv.slice(2);if(args.length>1||args.length===1&&args[0]!=="--source-cut=gis")throw Error("Expected no arguments or --source-cut=gis");
 const workspace=process.cwd(),ticket=fileURLToPath(new URL(".",import.meta.url)),generated=join(ticket,"\u{1f5d1}\uFE0Fgenerated");mkdirSync(generated,{recursive:true});
 const [{startToolV1},{terminateOwnedChildTreeGracefullyV1},{readLiveHostCapacityReservationV1},{BUILD_HOST_CAPACITY_POLICY_V1}]=await Promise.all([
  import(pathToFileURL(resolve(workspace,"\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f3c3}\uFE0Fprocess/\u{1f9f0}\uFE0Ftools/\u{1f3c3}\uFE0Frun/\u{1f7e6}\uFE0F.ts")).href),
  import(pathToFileURL(resolve(workspace,"\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f3c3}\uFE0Fprocess/\u{1fa93}\uFE0Ftermination/\u{1f7e6}\uFE0F.ts")).href),
  import(pathToFileURL(resolve(workspace,"\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f3c3}\uFE0Fprocess/\u{1f3d7}\uFE0Fbuild/\u{1f321}\uFE0Fhost-capacity/\u{1f3ab}\uFE0Fgate/\u{1f7e6}\uFE0F.ts")).href),
  import(pathToFileURL(resolve(workspace,"\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f991}\uFE0Frepo/\u{1f528}\uFE0Fmodules/\u{1f4da}\uFE0Flibrary/\u{1f3d7}\uFE0Fbuild/\u{1f321}\uFE0Fhost-capacity/\u{1f39b}\uFE0Fcontrol/\u{1f7e6}\uFE0F.ts")).href)
 ]);
 assertOneJobSupervisorGrantV1(readLiveHostCapacityReservationV1(process.env,BUILD_HOST_CAPACITY_POLICY_V1));
 if(process.env.S_HUB_URL||["1","true"].includes(process.env.S_LOCAL_ONLY??""))throw Error("The local broker requires the ordinary local Hub session configuration");
 const say=message=>{appendFileSync(join(generated,runPrefix+".log"),message+"\n");console.log(message);};
 const stop=new AbortController(),owned=[];let interrupted=false;
 const cancel=()=>{interrupted=true;stop.abort(Error("Supervisor cancelled"));};process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
 const spawnOwned=(label,argv,environment=process.env,readyKind)=>{
  const child=startToolV1("repo",argv,{cwd:workspace,env:environment,stdio:["ignore","pipe","pipe"]}),log=createWriteStream(join(generated,runPrefix+"-"+label+".log"),{flags:"wx"});log.on("error",error=>stop.abort(error));let resolveReady;const ready=new Promise(resolve=>{resolveReady=resolve;});let emitted=false;const feed=stream=>{let buffer="";stream.on("data",chunk=>{log.write(chunk);buffer+=chunk.toString();if(buffer.length>131072)buffer=buffer.slice(-65536);const lines=buffer.split(/\r?\n/u);buffer=lines.pop()??"";if(!emitted&&readyKind)for(const line of lines){const found=readOwnedReadyV1(readyKind,line);if(found){emitted=true;resolveReady(found);break;}}});};feed(child.stdout);feed(child.stderr);
  const exit=new Promise(resolve=>{let settled=false;const done=(status,signal,error)=>{if(settled)return;settled=true;log.end();resolve({status,signal,error});};child.once("error",error=>done(null,null,error));child.once("close",(status,signal)=>done(status,signal));});const handle={child,exit,ready,label};owned.push(handle);return handle;
 };
 const signalPromise=new Promise((_,reject)=>{if(stop.signal.aborted)reject(stop.signal.reason);else stop.signal.addEventListener("abort",()=>reject(stop.signal.reason),{once:true});});
 const waitReady=async handle=>Promise.race([handle.ready,...owned.map(item=>item.exit.then(result=>{throw Error(item.label+" ended before "+handle.label+" readiness: "+String(result.signal??result.status));})),signalPromise]);
 try{
  const hub=spawnOwned("hub",["./\u{1f4dc}\uFE0Fscript.ts","dev","hub"],process.env,"hub");await waitReady(hub);say("[supervisor] Hub ready");
  const shell=spawnOwned("shell",["./\u{1f4dc}\uFE0Fscript.ts","dev","playground","s","react","prototype",...args],process.env,"shell"),url=await waitReady(shell);say("[supervisor] s shell ready at "+url);
  const response=await fetch(new URL("/_semio/dev/local-session",url),{signal:AbortSignal.any([stop.signal,AbortSignal.timeout(10000)]),redirect:"error"});if(!response.ok)throw Error("Local session broker returned HTTP "+response.status);assertOfferedV1(await response.json());say("[supervisor] local session offered: true");
  for(const stage of ["shell-first","shell","shell-index"]){say("[supervisor] acceptance "+stage+" started");const run=spawnOwned("acceptance-"+stage,["tools","exec","node","--",join(ticket,"browser-acceptance.mjs"),stage],{...process.env,SEMIO_GIS_ACCEPTANCE_BASE_URL:url});const result=await Promise.race([run.exit,hub.exit.then(()=>{throw Error("Hub ended during acceptance");}),shell.exit.then(()=>{throw Error("s shell ended during acceptance");}),signalPromise]);if(result.error||result.status!==0||result.signal!==null)throw Error("Acceptance "+stage+" failed: "+String(result.signal??result.status));say("[supervisor] acceptance "+stage+" passed");}
 }finally{stop.abort(Error("Supervisor closing"));for(const handle of [...owned].reverse()){await terminateOwnedChildTreeGracefullyV1(handle.child);await handle.exit;}process.off("SIGINT",cancel);process.off("SIGTERM",cancel);if(interrupted)process.exitCode=130;}
}
if(import.meta.main)try{await main();}catch(error){const text="[supervisor] "+(error instanceof Error?error.message:String(error));const directory=fileURLToPath(new URL("🗑️generated/",import.meta.url));mkdirSync(directory,{recursive:true});appendFileSync(join(directory,runPrefix+".log"),text+"\n");console.error(text);process.exitCode??=1;}
