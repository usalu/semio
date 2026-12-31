/** 🪶️ The light front of `mcp stdio os`: it owns the client's pipe, the native server, the server's claims and its private executable copy, and runs the heavy preparing process only while there is work for it. The process lives as long as the session, so it imports nothing it does not hold on to. */
import {spawn,type ChildProcess} from "node:child_process";
import {createInterface} from "node:readline";
import {existsSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import type {Readable,Writable} from "node:stream";
import {serveWarmMcpGateway,type WarmMcpFrame,type WarmMcpLaunch} from "../🚪️gateway/🟦️.ts";
import {createMcpPublicationProbeV1,mcpServingPublicationLineV1,takeMcpPluginCatalog} from "../🔭️publication/🟦️.ts";
import {claimMcpResourceV1,readMcpModelHeadStampV1,readMcpPreparerMessageV1,MCP_FRONT_POLICY_V1,MCP_FRONT_TEXTS_V1,type McpClaimV1,type McpFrontMessageV1,type McpPayloadV1,type McpPreparerMessageV1} from "./🤝️protocol/🟦️.ts";
import type {HostCapacityPortsV1,HostCapacityPolicyV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {noticeLanguagesV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import gatewayPolicy from "../🚪️gateway/🧬️schema/🔣️.json" with {type:"json"};
import componentModels from "../📦️component-models/🔣️.json" with {type:"json"};

type Policy=typeof MCP_FRONT_POLICY_V1;
/** 🔌️ What the front is started with: the client's streams, the arguments behind `os`, the preparing command and, for tests, the claim, booking and model copy folder it would otherwise take from the host. */
export type McpFrontPortsV1=Readonly<{
 root:string;extra:readonly string[];env:NodeJS.ProcessEnv;input:Readable;output:Writable;nativeReply?:WarmMcpFrame;
 preparer:Readonly<{command:string;args:readonly string[]}>;
 claim?:typeof claimMcpResourceV1;
 copies?:string;
 book?:(signal:AbortSignal,preparers:()=>readonly number[])=>Promise<void>;
 policy?:Partial<Policy>;
}>;

type Deferred<T>=Readonly<{promise:Promise<T>;resolve:(value:T)=>void;reject:(error:unknown)=>void}>;
function deferred<T>():Deferred<T>{
 let resolve!:(value:T)=>void,reject!:(error:unknown)=>void;
 const promise=new Promise<T>((done,refuse)=>{resolve=done;reject=refuse;});
 void promise.catch(()=>{});
 return {promise,resolve,reject};
}

/** 🔐️ Reference-counted shared claims: the served payload holds one set and every live server holds the set it started under. */
export function createMcpClaimLedgerV1(claim:typeof claimMcpResourceV1,freed:()=>void=()=>{}){
 const rows=new Map<string,{release:()=>void;uses:number}>(),key=(row:McpClaimV1)=>JSON.stringify([row.directory,row.resource]);
 const drop=(keys:readonly string[]):(()=>void)=>{
  let live=true;
  return ()=>{if(!live)return;live=false;let emptied=false;for(const name of keys){const row=rows.get(name)!;if(--row.uses===0){rows.delete(name);row.release();emptied=true;}}if(emptied)freed();};
 };
 const retain=(claims:readonly McpClaimV1[]):(()=>void)=>{
  const keys=claims.map(key);
  if(keys.some(name=>!rows.has(name)))throw Error("Unheld MCP claim");
  for(const name of keys)rows.get(name)!.uses++;
  return drop(keys);
 };
 return Object.freeze({
  retain,
  async take(claims:readonly McpClaimV1[],signal:AbortSignal):Promise<()=>void>{
   const fresh:string[]=[];
   try{
    for(const row of claims){
     const name=key(row);
     if(rows.has(name))continue;
     const lease=await claim(row,signal);
     rows.set(name,{release:()=>lease.release(),uses:0});fresh.push(name);
    }
   }catch(error){for(const name of fresh){rows.get(name)!.release();rows.delete(name);}throw error;}
   return retain(claims);
  },
  get size():number{return rows.size;},
 });
}

/** 🧭️ The model folders a server's component model manifest names; a value that is no manifest names none. */
function modelRoots(manifest:string|undefined):string[]{
 try{const models=(JSON.parse(manifest??"") as{models?:unknown}).models;return Array.isArray(models)?models.flatMap(row=>typeof row?.root==="string"?[row.root as string]:[]):[];}catch{return [];}
}

/** 🌳️ What the front itself holds: its process tree without the running preparer, which books and is measured under its own grant. A preparer the ledger admitted inside another grant is charged nowhere else and stays counted. */
export async function observeMcpFrontTreeV1(directory:string,preparers:readonly number[],pid:number=process.pid):Promise<number|null>{
 const {observeTreeMegabytesV1}=await import("../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts");
 const nested=new Set<number>(),grants=join(directory,"grants");
 let names:string[]=[];try{names=readdirSync(grants);}catch{}
 for(const name of names)if(name.endsWith(".json"))try{const grant=JSON.parse(readFileSync(join(grants,name),"utf8")) as{pid:number;nestedIn?:string};if(grant.nestedIn!==undefined)nested.add(grant.pid);}catch{}
 return observeTreeMegabytesV1(pid,undefined,undefined,undefined,undefined,undefined,undefined,{attached:[],excluded:new Set(preparers.filter(preparer=>!nested.has(preparer)))});
}

/** 🎟️ Books the front as a small resident service at what it holds, for as long as `signal` is open. A full host delays only the booking, never the client. */
export async function bookMcpFrontV1(signal:AbortSignal,preparers:()=>readonly number[],environment:NodeJS.ProcessEnv=process.env,ports:Pick<HostCapacityPortsV1,"sample">&Readonly<{policy?:HostCapacityPolicyV1}>={}):Promise<void>{
 const [{hostCapacityDirectoryV1,newHostCapacityIdV1,withHostCapacityV1},{BUILD_HOST_CAPACITY_POLICY_V1},{default:residents}]=await Promise.all([
  import("../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts"),
  import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts"),
  import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🔣️.json"),
 ]);
 const directory=hostCapacityDirectoryV1(environment),megabytes=Math.ceil(process.memoryUsage().rss/1048576)+MCP_FRONT_POLICY_V1.serverMegabytes;
 const request={id:newHostCapacityIdV1(),operation:"interactive-service",priority:"interactive" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:"root:dev:mcp:stdio front"};
 const control={signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))};
 await withHostCapacityV1({directory,policy:ports.policy??BUILD_HOST_CAPACITY_POLICY_V1,...ports.sample?{sample:ports.sample}:{},request,level:residents.level,control,environment,observe:pid=>observeMcpFrontTreeV1(directory,preparers(),pid),write:line=>void process.stderr.write(line+"\n")},async()=>{
  if(!signal.aborted)await new Promise<void>(done=>signal.addEventListener("abort",()=>done(),{once:true}));
 });
}

/** 🚪️ Serves one client until it leaves; resolves with the gateway's exit status after the server, the preparer and every claim are gone. */
export async function serveMcpFrontV1(ports:McpFrontPortsV1):Promise<number>{
 const policy={...MCP_FRONT_POLICY_V1,...ports.policy},modelsVariable=componentModels.definitions.Protocol.const.environment;
 const notice=(name:keyof typeof MCP_FRONT_TEXTS_V1,values:Readonly<Record<string,string>>):void=>{
  for(const language of noticeLanguagesV1(["en","de"] as const,ports.env))process.stderr.write(MCP_FRONT_TEXTS_V1[name][language].replace(/\{(\w+)\}/gu,(_,key)=>values[key]??"")+"\n");
 };
 const closed=new AbortController(),catalog=takeMcpPluginCatalog(ports.extra,ports.root);
 const seed:NodeJS.ProcessEnv={...ports.env,...catalog.env},probeEnvironment:NodeJS.ProcessEnv={...seed};
 let cleaning=Promise.resolve();
 /** 🧹️ Lets the model copies' own clean-up remove what no process claims any more. */
 const clean=():Promise<void>=>cleaning=cleaning.then(async()=>{
  const{mcpModelCopyStoreV1,mcpModelCopiesRootV1}=await import("../📦️component-models/🔗️copies/🟦️.ts");
  await mcpModelCopyStoreV1(ports.copies??mcpModelCopiesRootV1(undefined,undefined,ports.env)).sweep();
 }).catch(error=>notice("uncleaned",{reason:error instanceof Error?error.message:String(error)}));
 const probe=createMcpPublicationProbeV1(probeEnvironment),claims=createMcpClaimLedgerV1(ports.claim??claimMcpResourceV1,()=>void clean());
 const serverArguments:string[]=[],serverVariables:NodeJS.ProcessEnv={};
 type Current={payload:McpPayloadV1;command:string;release:()=>void;signature:string};
 let current:Current|undefined,servedSignature:string|undefined,serve:(()=>void)|undefined,progress=(line:string):void=>void process.stderr.write(line+"\n");
 let preparing:Deferred<number>|undefined,prepared=false,built=false,attempted:string|undefined,refusals=0,retryAt=Infinity;
 /** 🔂️ Whether what was tried last may be tried again: only after a preparation that admitted nothing, and only when its wait is over. */
 const due=():boolean=>Date.now()>=retryAt;
 const models=new Map<string,{cratePath:string;done:Deferred<boolean>;before:string|undefined}>();
 type Link={child:ChildProcess;exited:Promise<string>;ready:boolean;retired:boolean;send:(message:McpFrontMessageV1)=>void;retire:()=>void};
 let link:Link|undefined,idle:ReturnType<typeof setTimeout>|undefined,pause:ReturnType<typeof setTimeout>|undefined,failures=0;
 const departures=new Set<Promise<string>>(),watched=new Set<string>();
 const expected=deferred<boolean>(),usable=probe.usable();
 const preparers=new Set<number>(),tried=new Map<string,string>();
 let quiet:ReturnType<typeof setTimeout>|undefined,looking:ReturnType<typeof setInterval>|undefined;

 const outstanding=():boolean=>preparing!==undefined&&!prepared||models.size>0||link!==undefined&&!link.ready;
 const rest=():void=>{
  clearTimeout(idle);
  if(!closed.signal.aborted&&link&&!outstanding())idle=setTimeout(()=>link?.retire(),policy.idleMilliseconds);
 };
 const settle=(status:number):void=>{prepared=true;preparing?.resolve(status);expected.resolve(false);};
 const refuseModels=(error:Error):void=>{for(const row of models.values())row.done.reject(error);models.clear();};

 const apply=async(payload:McpPayloadV1):Promise<boolean>=>{
  const release=await claims.take(payload.claims,closed.signal);
  try{
   const lost=modelRoots(payload.environment[modelsVariable]).find(folder=>!existsSync(folder));
   if(lost!==undefined)throw Error("Missing component model "+lost);
   if(payload.snapshot){
    const {holdCheckoutSnapshotV1}=await import("../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
    await holdCheckoutSnapshotV1(payload.snapshot.workspace,payload.snapshot.id);
   }
   for(const name of Object.keys(probeEnvironment))delete probeEnvironment[name];
   Object.assign(probeEnvironment,payload.environment);
   const same=payload.receipt!==undefined&&current?.payload.receipt?.digest===payload.receipt.digest;
   const command=!payload.copy?payload.command:same?current!.command:payload.receipt?await probe.snapshotVerified!(payload.command,payload.receipt,closed.signal):probe.snapshot(payload.command);
   const signature=JSON.stringify([payload.fingerprint,payload.environment[modelsVariable]??null]),changed=current?.signature!==signature;
   const previous=current;
   current={payload,command,release,signature};
   previous?.release();
   probe.select!(command);
   for(const name of Object.keys(serverVariables))delete serverVariables[name];
   Object.assign(serverVariables,payload.environment);
   serverArguments.splice(0,serverArguments.length,...payload.args);
   return changed;
  }catch(error){release();throw error;}
 };

 const again=():void=>{clearTimeout(idle);link?.retire();link=start();};

 const movedHeads=():[string,string][]=>(current?.payload.heads??[]).flatMap(({path,stamp})=>{
  const now=readMcpModelHeadStampV1(path);
  return now===undefined||now===stamp||tried.get(path)===now&&!due()?[]:[[path,now] as [string,string]];
 });
 const awaitQuiet=(seen:string):void=>{
  quiet=setTimeout(()=>{
   quiet=undefined;
   const moved=movedHeads(),next=JSON.stringify(moved);
   if(closed.signal.aborted||!moved.length)return;
   if(next!==seen)return awaitQuiet(next);
   if(outstanding())return;
   for(const[path,stamp]of moved)tried.set(path,stamp);
   retryAt=Infinity;
   again();
  },policy.headQuietMilliseconds);
 };
 const lookAtHeads=():void=>{
  if(closed.signal.aborted||!prepared||quiet!==undefined||outstanding())return;
  const moved=movedHeads();
  if(moved.length)awaitQuiet(JSON.stringify(moved));
 };

 const watchPublication=(binary:string):void=>{
  if(watched.has(binary))return;
  watched.add(binary);
  probe.watch!(binary,()=>{
   if(closed.signal.aborted||!prepared||outstanding()||current?.payload.watch!==binary||!probe.complete!(binary)||!probe.usable())return;
   const next=probe.fingerprint(binary);
   if(next===current.payload.fingerprint||next===attempted&&!due())return;
   attempted=next;retryAt=Infinity;
   again();
  },closed.signal);
 };

 const publishChange=():void=>{
  if(models.size>0&&servedSignature!==undefined||!current||current.signature===servedSignature)return;
  servedSignature=current.signature;serve?.();
 };

 const receive=async(owner:Link,message:McpPreparerMessageV1):Promise<void>=>{
  if(owner.retired||closed.signal.aborted)return;
  if(message.type==="progress")return progress(message.line);
  if(message.type==="expected")return expected.resolve(false);
  if(message.type==="failed"){
   built||=message.request==="prepare";
   if(message.request==="model"){models.get(message.pluginId!)?.done.reject(Error(message.message));models.delete(message.pluginId!);}
   else{
    progress(`[semio-os-mcp] ${message.message}`);owner.ready=true;
    const pauses=policy.restartPausesMilliseconds;
    retryAt=Date.now()+pauses[Math.min(refusals++,pauses.length-1)]!;
    settle(message.status);
   }
   return rest();
  }
  if(message.type==="modelled"){
   const row=models.get(message.pluginId);
   models.delete(message.pluginId);
   const changed=current?.payload.environment[modelsVariable]!==row?.before;
   if(changed)servedSignature=current?.signature;else publishChange();
   row?.done.resolve(changed);
   return rest();
  }
  let changed:boolean;
  try{changed=await apply(message.payload);}
  catch(error){
   if(closed.signal.aborted)return;
   notice("handover",{reason:error instanceof Error?error.message:String(error)});
   owner.child.kill();
   return;
  }
  if(message.type==="ready"){built=true;owner.ready=true;failures=0;refusals=0;retryAt=Infinity;}
  if(message.type==="usable"){expected.resolve(true);publishChange();}
  else if(!prepared){settle(0);}
  else if(changed&&models.size===0)publishChange();
  owner.send({type:"held",id:message.id});
  if(current!.payload.watch)watchPublication(current!.payload.watch);
  rest();
 };

 function start():Link{
  const child=spawn(ports.preparer.command,[...ports.preparer.args],{cwd:ports.root,env:{...ports.env,[MCP_FRONT_POLICY_V1.switch.environment]:MCP_FRONT_POLICY_V1.switch.value,[MCP_FRONT_POLICY_V1.environment]:built?MCP_FRONT_POLICY_V1.admitOnly:"1"},stdio:["pipe","pipe","inherit"],windowsHide:true});
  let reaper:ReturnType<typeof setTimeout>|undefined,tail=Promise.resolve();
  const exit=deferred<string>(),lines=createInterface({input:child.stdout!});
  const owner:Link={child,exited:exit.promise,ready:false,retired:false,
   send:message=>{if(child.stdin!.writable)child.stdin!.write(JSON.stringify(message)+"\n");},
   retire:()=>{
    if(owner.retired)return;
    owner.send({type:"retire"});owner.retired=true;child.stdin!.end();
    reaper=setTimeout(()=>child.kill("SIGKILL"),policy.exitMilliseconds);
    if(link===owner)link=undefined;
   }};
  lines.on("line",line=>{const message=readMcpPreparerMessageV1(line);if(message)tail=tail.then(()=>receive(owner,message));});
  child.stdin!.on("error",()=>{});
  const gone=(reason:string):void=>{
   clearTimeout(reaper);if(child.pid!==undefined)preparers.delete(child.pid);
   const settled=():void=>{departures.delete(exit.promise);exit.resolve(reason);if(link===owner){link=undefined;died(owner,reason);}};
   void tail.then(settled,settled);
  };
  child.once("error",error=>gone(error.message));
  child.once("close",(code,signal)=>gone(signal?`signal ${signal}`:`status ${code}`));
  departures.add(exit.promise);
  if(child.pid!==undefined)preparers.add(child.pid);
  owner.send({type:"prepare"});
  for(const[pluginId,row]of models)owner.send({type:"model",pluginId,cratePath:row.cratePath});
  return owner;
 }

 function died(owner:Link,reason:string):void{
  clearTimeout(idle);
  if(closed.signal.aborted||owner.ready&&models.size===0)return;
  attempted=undefined;
  const pauses=policy.restartPausesMilliseconds;
  if(failures>=pauses.length){
   notice("exhausted",{exit:reason});
   refuseModels(Error(`preparer ended with ${reason}`));
   return settle(1);
  }
  const wait=pauses[failures++]!;
  notice("restarting",{exit:reason,wait:String(wait),attempt:String(failures),attempts:String(pauses.length)});
  pause=setTimeout(()=>{pause=undefined;if(!closed.signal.aborted)link??=start();},wait);
 }

 const ensure=():void=>{clearTimeout(idle);if(!link&&!pause&&!closed.signal.aborted)link=start();};
 const stop=():void=>{
  if(closed.signal.aborted)return;
  closed.abort();
  clearTimeout(idle);clearTimeout(pause);clearTimeout(quiet);clearInterval(looking);
  refuseModels(Error("MCP client input ended"));
  preparing?.resolve(1);expected.resolve(false);
  link?.retire();
 };
 type Child={copy:object|undefined;release:()=>void};
 const launch:WarmMcpLaunch={
  bounds:gatewayPolicy.definitions.Buffers.const,
  ...usable?{expected:expected.promise}:{},
  stage:(log,signal,serving)=>{
   progress=log;serve=serving;preparing=deferred<number>();
   signal.addEventListener("abort",stop,{once:true});
   looking=setInterval(lookAtHeads,policy.headMilliseconds);
   ensure();
   return preparing.promise;
  },
  changed:()=>{const changed=current?.signature!==servedSignature;servedSignature=current?.signature;return changed;},
  models:(missing,log,signal)=>{
   signal.throwIfAborted();
   const known=models.get(missing.pluginId);
   if(known)return known.done.promise;
   const row={cratePath:missing.cratePath,done:deferred<boolean>(),before:current?.payload.environment[modelsVariable]};
   models.set(missing.pluginId,row);
   if(link){clearTimeout(idle);link.send({type:"model",pluginId:missing.pluginId,cratePath:row.cratePath});}
   else ensure();
   return row.done.promise;
  },
  command:()=>{if(!current)throw Error("No prepared MCP server");return current.command;},
  args:serverArguments,cwd:ports.root,env:serverVariables,input:ports.input,output:ports.output,nativeReply:ports.nativeReply,onStop:stop,
  onChildBegin:path=>({copy:probe.begin!(path),release:claims.retain(current!.payload.claims)}) satisfies Child,
  onChildSpawn:(token,pid)=>probe.spawned!((token as Child|undefined)?.copy,pid),
  onChildSettled:token=>{const child=token as Child|undefined;try{probe.settled!(child?.copy);}finally{child?.release();}},
  onChildProtocolReady:(token,pid)=>{
   if(ports.env.SEMIO_OS_MCP_BIN)return;
   const line=mcpServingPublicationLineV1(probe,(token as Child|undefined)?.copy,current?.payload.catalog,pid);
   if(line)process.stderr.write(line+"\n");
  },
 };
 const booking=(ports.book??((signal,running)=>bookMcpFrontV1(signal,running,ports.env)))(closed.signal,()=>[...preparers]).catch(error=>{if(!closed.signal.aborted)notice("unbooked",{reason:error instanceof Error?error.message:String(error)});});
 try{return await serveWarmMcpGateway(launch);}
 finally{
  stop();
  await Promise.all(departures);
  current?.release();
  probe.discard();
  await clean();
  await booking;
 }
}

/** 📨️ Puts the input the launcher had already read back in front of the client's stream, removes the private file that carried it and returns the reply the native prelude proposed. */
export function takeMcpFrontInputV1(input:Readable,env:NodeJS.ProcessEnv=process.env):WarmMcpFrame|undefined{
 const file=env[MCP_FRONT_POLICY_V1.handover];
 delete env[MCP_FRONT_POLICY_V1.handover];
 if(file===undefined)return;
 const wire=readFileSync(file);
 rmSync(file,{force:true});
 const end=wire.indexOf(10),bytes=wire.subarray(end+1);
 if(bytes.length)input.unshift(bytes);
 return JSON.parse(wire.toString("utf8",0,end)) as WarmMcpFrame|null??undefined;
}

/** 🚀️ The `dev mcp stdio os` entry: takes the input handed over and serves with the same script as the preparer. */
export async function runMcpFrontV1(root:string,script:string,args:readonly string[]):Promise<number>{
 const nativeReply=takeMcpFrontInputV1(process.stdin);
 return serveMcpFrontV1({root,extra:args.slice(MCP_FRONT_POLICY_V1.arguments.length),env:{...process.env},input:process.stdin,output:process.stdout,nativeReply,preparer:{command:process.execPath,args:[...process.execArgv,script,...args]}});
}

if(import.meta.main){
 const[script,...args]=process.argv.slice(2) as[string,...string[]];
 void runMcpFrontV1(dirname(script),script,args)
  .catch(error=>{console.error(error);return 1;})
  .then(status=>process.stdout.write("",()=>process.exit(status)));
}
