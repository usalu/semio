import {appendFileSync,createWriteStream,mkdirSync} from "node:fs";
import {resolve,join,isAbsolute} from "node:path";
import {createServer} from "node:net";
import {fileURLToPath,pathToFileURL} from "node:url";

const runPrefix="supervisor-"+Date.now()+"-"+process.pid;
export function readOwnedReadyV1(kind,line){
 const match=kind==="hub"?/^\[dev-local-hub\] ready at (http:\/\/[^\s;]+);/u.exec(line):kind==="shell"?/^\[dev\] serving s for agent .+ at (http:\/\/\S+)$/u.exec(line):kind==="gis2d"?/^\[dev\] serving gis2d for agent .+ at (http:\/\/\S+)$/u.exec(line):kind==="gis3d"?/^\[dev\] serving gis3d for agent .+ at (http:\/\/\S+)$/u.exec(line):null;
 if(!match)return null;try{const url=new URL(match[1]);if(url.protocol!=="http:"||!["127.0.0.1","0.0.0.0"].includes(url.hostname)||!url.port||url.username||url.password||url.pathname!=="/"||url.search||url.hash)return null;url.hostname="127.0.0.1";return url.href;}catch{return null;}
}
export function readOwnedPrivateHubLinkV1(line,origin){
 const prefix="[dev-local-hub] retained session ";
 if(!line.startsWith(prefix)||line.length>2048)return null;
 try{
  const row=JSON.parse(line.slice(prefix.length));
  if(!row||Object.keys(row).sort().join(",")!=="directory,origin,profileId,runId,sourceDigest,version"||row.version!==1||row.origin!==origin||typeof row.directory!=="string"||!isAbsolute(row.directory)||row.directory.length>256||typeof row.profileId!=="string"||row.profileId.length>64||!/^\w+(?:[.-]\w+)*$/u.test(row.profileId)||!/^[a-f0-9]{32}$/u.test(row.runId)||!/^[a-f0-9]{64}$/u.test(row.sourceDigest))return null;
  return Object.freeze({...row});
 }catch{return null;}
}
function retainedSourceCut(args,flag){
 if(args.length!==1)return null;
 const [argument]=args;
 if(argument===flag)return "--source-cut";
 const prefix=flag+"=";
 if(!argument.startsWith(prefix))return null;
 const digest=argument.slice(prefix.length);
 return /^[a-f0-9]{64}$/u.test(digest)?"--source-cut="+digest:null;
}
export function standaloneGis2dSourceCutV1(args){return retainedSourceCut(args,"--standalone-gis2d");}
export function standaloneGis3dSourceCutV1(args){return retainedSourceCut(args,"--standalone-gis3d");}
export function retainedHubSourceCutV1(args){return retainedSourceCut(args,"--retained-hub");}
/** 🗺️ Opens the demo belonging to the actual announced playground. */
export function acceptanceDemoUrlV1(kind,origin){
 if(kind!=="gis2d"&&kind!=="gis3d")throw Error("A GIS playground kind is required");
 const base=new URL(origin);
 if(base.protocol!=="http:"||base.hostname!=="127.0.0.1"||!base.port||base.username||base.password||base.pathname!=="/"||base.search||base.hash)throw Error("Expected the announced GIS loopback origin");
 return new URL("?example=demo",base).href;
}

/** 🎟️ Requires both signed archives for the exact retained completion run. */
export function shellAcceptanceStagesV1(retained){
 return Object.freeze(["shell-first",retained?"shell-archives":"shell","shell-index"]);
}

export function assertOfferedV1(value){if(!value||typeof value!=="object"||value.offered!==true)throw Error("The local session broker is not offered");}

export function assertSupervisorGrantV1(grant){
 if(!Number.isSafeInteger(grant?.jobs)||grant.jobs<1||grant.jobs>4||!Number.isSafeInteger(grant.reservedMegabytes)||grant.reservedMegabytes<1024)throw Error("One live repository capacity grant of 1 to 4 jobs and at least 1024 MiB required");
}

async function main(){
 const args=process.argv.slice(2),standaloneCut=standaloneGis2dSourceCutV1(args),standalone=standaloneCut!==null,standalone3dCut=standaloneGis3dSourceCutV1(args),standalone3d=standalone3dCut!==null;
 const privateHubCut=retainedHubSourceCutV1(args),privateSigned=privateHubCut!==null,expectedPrivateDigest=privateHubCut?.split("=")[1];
 if(!standalone&&!standalone3d&&!privateSigned&&(args.length>1||args.length===1&&args[0]!=="--source-cut=gis"))throw Error("Expected --source-cut=gis, --standalone-gis2d[=<digest>], --standalone-gis3d[=<digest>] or --retained-hub[=<digest>]");
 const workspace=process.cwd(),ticket=fileURLToPath(new URL(".",import.meta.url)),generated=join(ticket,"\u{1f5d1}\uFE0Fgenerated");mkdirSync(generated,{recursive:true});
 const [{startToolV1},{terminateOwnedChildTreeGracefullyV1},{readLiveHostCapacityReservationV1},{BUILD_HOST_CAPACITY_POLICY_V1}]=await Promise.all([
  import(pathToFileURL(resolve(workspace,"\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f3c3}\uFE0Fprocess/\u{1f9f0}\uFE0Ftools/\u{1f3c3}\uFE0Frun/\u{1f7e6}\uFE0F.ts")).href),
  import(pathToFileURL(resolve(workspace,"\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f3c3}\uFE0Fprocess/\u{1fa93}\uFE0Ftermination/\u{1f7e6}\uFE0F.ts")).href),
  import(pathToFileURL(resolve(workspace,"\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f3c3}\uFE0Fprocess/\u{1f3d7}\uFE0Fbuild/\u{1f321}\uFE0Fhost-capacity/\u{1f3ab}\uFE0Fgate/\u{1f7e6}\uFE0F.ts")).href),
  import(pathToFileURL(resolve(workspace,"\u{1f9f0}\uFE0Fframework/\u{1f6cd}\uFE0Fproducts/\u{1f991}\uFE0Frepo/\u{1f528}\uFE0Fmodules/\u{1f4da}\uFE0Flibrary/\u{1f3d7}\uFE0Fbuild/\u{1f321}\uFE0Fhost-capacity/\u{1f39b}\uFE0Fcontrol/\u{1f7e6}\uFE0F.ts")).href)
 ]);
 assertSupervisorGrantV1(readLiveHostCapacityReservationV1(process.env,BUILD_HOST_CAPACITY_POLICY_V1));
 if(process.env.S_HUB_URL||["1","true"].includes(process.env.S_LOCAL_ONLY??""))throw Error("The local broker requires the ordinary local Hub session configuration");
 const say=message=>{appendFileSync(join(generated,runPrefix+".log"),message+"\n");console.log(message);};
 const privateOrigin=privateSigned?await new Promise((accept,refuse)=>{const probe=createServer();probe.once("error",refuse);probe.listen(0,"127.0.0.1",()=>{const address=probe.address();if(!address||typeof address==="string"){probe.close();refuse(Error("Actual private Hub test port required"));return;}probe.close(error=>error?refuse(error):accept("http://127.0.0.1:"+address.port));});}):undefined;
 const stop=new AbortController(),owned=[];let interrupted=false,privateLink;
 const cancel=()=>{interrupted=true;stop.abort(Error("Supervisor cancelled"));};process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
 const spawnOwned=(label,argv,environment=process.env,readyKind)=>{
  const child=startToolV1("repo",argv,{cwd:workspace,env:environment,stdio:["ignore","pipe","pipe"]}),log=createWriteStream(join(generated,runPrefix+"-"+label+".log"),{flags:"wx"});log.on("error",error=>stop.abort(error));let resolveReady;const ready=new Promise(resolve=>{resolveReady=resolve;});let emitted=false;const feed=stream=>{let buffer="";stream.setEncoding("utf8");stream.on("data",chunk=>{log.write(chunk);buffer+=chunk;if(buffer.length>131072)buffer=buffer.slice(-65536);const lines=buffer.split(/\r?\n/u);buffer=lines.pop()??"";if(!emitted&&readyKind)for(const line of lines){if(label==="hub"&&privateOrigin){const link=readOwnedPrivateHubLinkV1(line,privateOrigin);if(link){if(privateLink){stop.abort(Error("Duplicate private Hub broker link"));return;}privateLink=link;}}const found=readOwnedReadyV1(readyKind,line);if(found){emitted=true;resolveReady(found);break;}}});};feed(child.stdout);feed(child.stderr);
  const exit=new Promise(resolve=>{let settled=false;const done=(status,signal,error)=>{if(settled)return;settled=true;log.end();resolve({status,signal,error});};child.once("error",error=>done(null,null,error));child.once("close",(status,signal)=>done(status,signal));});const handle={child,exit,ready,label};owned.push(handle);return handle;
 };
 const signalPromise=new Promise((_,reject)=>{if(stop.signal.aborted)reject(stop.signal.reason);else stop.signal.addEventListener("abort",()=>reject(stop.signal.reason),{once:true});});
 const waitReady=async handle=>Promise.race([handle.ready,...owned.map(item=>item.exit.then(result=>{throw Error(item.label+" ended before "+handle.label+" readiness: "+String(result.signal??result.status));})),signalPromise]);
 try{
  if(standalone3d){
   const view=spawnOwned("gis3d",["./\u{1f4dc}\uFE0Fscript.ts","dev","playground","gis3d","react","prototype",standalone3dCut],process.env,"gis3d");
   const url=await waitReady(view);say("[supervisor] retained GIS3D ready at "+url);
   for(const stage of ["gis3d","gis3d-deep"]){
    say("[supervisor] acceptance "+stage+" started");
    const run=spawnOwned("acceptance-"+stage,["tools","exec","--light","node","--",join(ticket,"browser-acceptance.mjs"),stage],{...process.env,SEMIO_GIS_ACCEPTANCE_BASE_URL:url});
    const result=await Promise.race([run.exit,view.exit.then(()=>{throw Error("GIS3D ended during "+stage);}),signalPromise]);
    if(result.error||result.status!==0||result.signal!==null)throw Error("Acceptance "+stage+" failed: "+String(result.signal??result.status));
    say("[supervisor] acceptance "+stage+" passed");
   }
   return;
  }
  if(standalone){
   const view=spawnOwned("gis2d",["./\u{1f4dc}\uFE0Fscript.ts","dev","playground","gis2d","react","prototype",standaloneCut],process.env,"gis2d");
   const url=await waitReady(view);say("[supervisor] retained GIS2D ready at "+url);
   const capture=spawnOwned("acceptance-gis2d",["tools","exec","--light","node","--",join(ticket,"capture-gis2d-standalone.mjs")],{...process.env,SEMIO_GIS_CAPTURE_BASE_URL:url,SEMIO_GIS_CAPTURE_MODE:"retained"});
   const result=await Promise.race([capture.exit,view.exit.then(()=>{throw Error("GIS2D ended during capture");}),signalPromise]);
   if(result.error||result.status!==0||result.signal!==null)throw Error("Retained GIS2D capture failed: "+String(result.signal??result.status));
   say("[supervisor] retained GIS2D capture passed");
   return;
  }
  say("[supervisor] Hub log "+join(generated,runPrefix+"-hub.log"));const hub=spawnOwned("hub",["./\u{1f4dc}\uFE0Fscript.ts","dev","hub",...(privateOrigin?[privateOrigin,"--packages","stdio,gis",privateHubCut]:[])],process.env,"hub");const ready=await waitReady(hub);if(privateOrigin&&(!privateLink||new URL(ready).origin!==privateOrigin||expectedPrivateDigest!==undefined&&privateLink.sourceDigest!==expectedPrivateDigest))throw Error("Owned private Hub broker did not accompany readiness");say("[supervisor] Hub ready");
  const shell=spawnOwned("shell",["./\u{1f4dc}\uFE0Fscript.ts","dev","playground","s","react","prototype",...(privateLink?["--source-cut=gis@"+privateLink.sourceDigest]:args)],privateLink?{...process.env,S_HUB_URL:privateLink.origin,SEMIO_DEV_LOCAL_HUB_PRIVATE_SESSION:JSON.stringify(privateLink)}:process.env,"shell"),url=await waitReady(shell);say("[supervisor] s shell ready at "+url);
  const response=await fetch(new URL("/_semio/dev/local-session",url),{signal:AbortSignal.any([stop.signal,AbortSignal.timeout(10000)]),redirect:"error"});if(!response.ok)throw Error("Local session broker returned HTTP "+response.status);assertOfferedV1(await response.json());say("[supervisor] local session offered: true");
  for(const stage of shellAcceptanceStagesV1(privateSigned)){say("[supervisor] acceptance "+stage+" started");const run=spawnOwned("acceptance-"+stage,["tools","exec","--light","node","--",join(ticket,"browser-acceptance.mjs"),stage],{...process.env,SEMIO_GIS_ACCEPTANCE_BASE_URL:url});const result=await Promise.race([run.exit,hub.exit.then(()=>{throw Error("Hub ended during acceptance");}),shell.exit.then(()=>{throw Error("s shell ended during acceptance");}),signalPromise]);if(result.error||result.status!==0||result.signal!==null)throw Error("Acceptance "+stage+" failed: "+String(result.signal??result.status));say("[supervisor] acceptance "+stage+" passed");}
  if(privateSigned)say("[supervisor] signed acceptance passed");
 }finally{stop.abort(Error("Supervisor closing"));for(const handle of [...owned].reverse()){await terminateOwnedChildTreeGracefullyV1(handle.child);await handle.exit;}process.off("SIGINT",cancel);process.off("SIGTERM",cancel);if(interrupted)process.exitCode=130;}
}
if(import.meta.main)try{await main();}catch(error){const text="[supervisor] "+(error instanceof Error?error.message:String(error));const directory=fileURLToPath(new URL("🗑️generated/",import.meta.url));mkdirSync(directory,{recursive:true});appendFileSync(join(directory,runPrefix+".log"),text+"\n");console.error(text);process.exitCode??=1;}
