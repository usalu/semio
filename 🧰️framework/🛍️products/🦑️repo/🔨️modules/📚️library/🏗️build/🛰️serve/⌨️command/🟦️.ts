import{type ChildProcess,spawn}from"node:child_process";
import{existsSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,lstatSync,closeSync,fstatSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{StringDecoder}from"node:string_decoder";
import{fileURLToPath}from"node:url";
import{handleTextV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{CATALOG_LANGUAGES_V1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{resolveLanguageV1}from"../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{publicRepoCommandV1}from"../../📥️caller/🚪️command/🟦️.ts";
import{SERVE_POLICY_V1,SERVE_TEXTS_V1,appendServeEventV1,readServeRecordV1,readServeStopObservationV1,serveDirectoryV1,serveNameV1,serveProcessAliveV1,serveRootV1,serveSummaryTextV1,serveSupervisorResponsiveV1,type ServeLanguageV1,type ServeRecordV1}from"../🟦️.ts";
import type{ServeLaunchV1}from"../🥾️supervisor/🟦️.ts";

/** 🔌️ What `repo serve` touches besides the checkout: output, environment, clock, sleep, the detached supervisor start and the liveness test; tests replace them. */
export type ServeCommandContextV1=Readonly<{environment:NodeJS.ProcessEnv;write:(line:string)=>void;progress?:(line:string)=>void;cwd?:string;now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;spawnSupervisor?:(directory:string,environment:NodeJS.ProcessEnv)=>ChildProcess|undefined;alive?:(pid:number|null)=>boolean;signal?:AbortSignal}>;

type Parsed=Readonly<{values:Readonly<Record<string,string>>;switches:ReadonlySet<string>;positional:readonly string[];rest:readonly string[]}>;

const failure=(language:ServeLanguageV1,key:string,values:Record<string,string|number>={}):Error=>new Error(handleTextV1(SERVE_TEXTS_V1,key,language,values));

function parse(args:readonly string[],language:ServeLanguageV1,policy:Readonly<{valued:readonly string[];plain:readonly string[]}>,forward:boolean):Parsed{
 const values:Record<string,string>={},switches=new Set<string>(),positional:string[]=[];
 let rest:readonly string[]=[];
 for(let index=0;index<args.length;index++){
  const argument=args[index]!;
  if(argument==="--"&&forward){rest=args.slice(index+1);break;}
  if(!argument.startsWith("--")){if(argument.startsWith("-"))throw failure(language,"option.unknown",{option:argument});positional.push(argument);continue;}
  const equals=argument.indexOf("="),name=argument.slice(2,equals<0?undefined:equals);
  if(policy.valued.includes(name)){const value=equals>=0?argument.slice(equals+1):args[++index];if(value===undefined||value==="")throw failure(language,"option.value",{option:"--"+name});values[name]=value;}
  else if(policy.plain.includes(name)&&equals<0)switches.add(name);
  else throw failure(language,"option.unknown",{option:argument});
 }
 return{values,switches,positional,rest};
}

const seconds=(values:Readonly<Record<string,string>>,key:string,fallback:number,language:ServeLanguageV1):number=>{
 const raw=values[key];if(raw===undefined)return fallback;
 const value=Number(raw);if(!Number.isFinite(value)||value<=0||value>SERVE_POLICY_V1.maximumNumericArgument)throw failure(language,"option.number",{option:"--"+key,value:raw});
 return value;
};

const SUPERVISOR=fileURLToPath(new URL("../🥾️supervisor/🟦️.ts",import.meta.url));

/** 🥾️ Starts the supervisor as its own session: no stdio of the caller, no process group of the caller's shell, so closing the shell or the agent turn never ends it. */
export function spawnServeSupervisorV1(directory:string,environment:NodeJS.ProcessEnv):ChildProcess|undefined{
 const child=spawn(process.execPath,[SUPERVISOR,directory],{env:environment,stdio:"ignore",detached:true,windowsHide:true});
 child.unref();
 return child;
}

const sleepOf=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));

const sameArgv=(left:readonly string[],right:readonly string[]):boolean=>left.length===right.length&&left.every((word,index)=>word===right[index]);

function cooperativeLaunchMatchesV1(directory:string,record:ServeRecordV1):boolean{
 const policy=SERVE_POLICY_V1;
 try{
  if(!lstatSync(directory).isDirectory()||lstatSync(join(directory,policy.stopCustodyFile),{throwIfNoEntry:false})!==undefined)return false;
  const launch=join(directory,policy.launchFile),metadata=lstatSync(launch);
  if(!metadata.isFile()||metadata.size>policy.maximumJournalBytes)return false;
  const row=JSON.parse(readFileSync(launch,"utf8")) as Partial<ServeLaunchV1>;
  return row.name===record.name&&Array.isArray(row.argv)&&sameArgv(row.argv,record.argv);
 }catch{return false;}
}

/** 🤝️ Asks the existing supervisor to stop only while its launch file agrees with the current journal. */
function requestCooperativeStopV1(directory:string,record:ServeRecordV1,instant:number):boolean{
 if(!cooperativeLaunchMatchesV1(directory,record))return false;
 const marker=join(directory,SERVE_POLICY_V1.stopFile);
 try{writeFileSync(marker,String(instant),{flag:"wx",mode:0o600});return true;}
 catch(error){
  if((error as NodeJS.ErrnoException).code!=="EEXIST")return false;
  try{
   const existing=lstatSync(marker);
   return existing.isFile()&&existing.size<=16&&/^\d{1,16}$/u.test(readFileSync(marker,"utf8"));
  }catch{return false;}
 }
}


/** 🚪️ Dispatches `repo serve start|wait|status|list|logs|stop`: `start` puts a launch under the supervisor (and with `--wait-ready` blocks until ready or failed), `wait` is the one blocking call that answers ready (exit 0, address printed), failed (1) or timed out (3), `status` and `list` print the record, `logs` the tail of the log and `stop` ends the launch and its process tree.
 * @see ../🧪️tests/🟦️.ts */
export async function runServeCommandV1(root:string,args:readonly string[],context:ServeCommandContextV1):Promise<number>{
 const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],context.environment).language as ServeLanguageV1,policy=SERVE_POLICY_V1,exit=policy.exit;
 const say=(key:string,values:Record<string,string|number>={})=>handleTextV1(SERVE_TEXTS_V1,key,language,values);
 const[command,...tail]=args;
 if(command===undefined||!policy.subcommands.includes(command))throw failure(language,"usage");
 const query=command==="start"?undefined:policy.queryOptions[command as keyof typeof policy.queryOptions];
 const options=query??{valued:policy.startValued,plain:policy.startPlain};
 const{values,switches,positional,rest}=parse(tail,language,options,command==="start"),json=switches.has("json"),now=context.now??Date.now,sleep=context.sleep??sleepOf,alive=context.alive??serveProcessAliveV1;
 if(query!==undefined){
  if(positional.length>1||query.operand==="none"&&positional.length!==0)throw failure(language,"usage");
  if(query.operand==="required"&&positional.length===0)throw failure(language,"id.required");
 }
 const out=(value:unknown)=>context.write(JSON.stringify(value,null,2));
 const record=(name:string)=>readServeRecordV1(serveDirectoryV1(root,name),now(),alive);
 const terminal=(entry:ServeRecordV1)=>policy.terminalPhases.includes(entry.phase);
 const show=(entry:ServeRecordV1)=>{if(json)out(entry);else context.write(serveSummaryTextV1(entry,language));};
 const named=():string=>{const name=positional[0];if(name===undefined)throw failure(language,"id.required");if(serveNameV1("",name)===undefined)throw failure(language,"name.invalid",{name});return name;};

 const wait=async(name:string,limit:number):Promise<number>=>{
  const deadline=now()+limit*1000;let shown="";
  for(;;){
   const entry=record(name);
   if(entry===undefined){if(!existsSync(serveDirectoryV1(root,name)))throw failure(language,"unknown",{name});}
   else{
    if(entry.phase!==shown){shown=entry.phase;context.progress?.(say("wait.progress",{name,phase:entry.phase}));}
    if(entry.phase==="ready"){show(entry);return exit.ready;}
    if(terminal(entry)){show(entry);return exit.failed;}
   }
   if(context.signal?.aborted)return exit.interrupted;
   if(now()>=deadline){
    const phase=entry?.phase??"starting";
    if(json)out({...entry,timeout:true});else context.write(say("wait.timeout",{name,seconds:limit,phase}));
    return exit.timeout;
   }
   await sleep(policy.pollMilliseconds);
  }
 };

 if(command==="wait"){return wait(named(),seconds(values,"timeout",policy.readySeconds,language));}

 if(command==="list"){
  if(positional.length>0)throw failure(language,"usage");
  let names:string[]=[];
  try{names=readdirSync(serveRootV1(root)).sort();}catch{}
  const rows=names.filter(name=>serveNameV1("",name)!==undefined).map(name=>record(name)).filter((entry):entry is ServeRecordV1=>entry!==undefined);
  if(json)out({version:1,serves:rows});else if(rows.length===0)context.write(say("list.empty"));else for(const entry of rows)show(entry);
  return exit.ready;
 }

 if(command==="status"){
  if(positional.length===0)return runServeCommandV1(root,["list",...json?["--json"]:[]],context);
  const name=named(),entry=record(name);
  if(entry===undefined)throw failure(language,"unknown",{name});
  show(entry);
  return entry.phase==="failed"?exit.failed:exit.ready;
 }

 if(command==="logs"){
  const name=named(),count=Math.floor(seconds(values,"tail",policy.defaultTail,language)),entry=record(name),file=join(serveDirectoryV1(root,name),policy.logFile);
  if(entry===undefined)throw failure(language,"unknown",{name});
  if(!lstatSync(file,{throwIfNoEntry:false})?.isFile()){context.write(say("log.missing",{name}));return exit.failed;}
  const fd=openSync(file,"r");
  try{
   const initial=readFileSync(fd),follow=switches.has("follow"),decoder=new StringDecoder("utf8");
   const lines=(follow?decoder.write(initial):initial.toString("utf8")).split("\n");
   let pending=lines.pop()??"";
   if(!follow){
    if(pending!=="")lines.push(pending);
    for(const line of lines.slice(-count))context.write(line);
    return exit.ready;
   }
   const partial=initial.length>0&&initial[initial.length-1]!==10;
   const start=count===0?0:Math.max(0,lines.length+Number(partial)-count);
   for(const line of lines.slice(start))context.write(line);
   let offset=initial.length;
   const buffer=Buffer.alloc(16*1024);
   while(!context.signal?.aborted){
    const size=fstatSync(fd).size;
    while(offset<size&&!context.signal?.aborted){
     const read=readSync(fd,buffer,0,Math.min(buffer.length,size-offset),offset);
     if(read===0)break;
     offset+=read;
     const complete=(pending+decoder.write(buffer.subarray(0,read))).split("\n");
     pending=complete.pop()??"";
     for(const line of complete)if(line!=="")context.write(line);
    }
    const current=record(name);
    if(current!==undefined&&terminal(current)&&fstatSync(fd).size<=offset){
     pending+=decoder.end();
     if(!context.signal?.aborted&&pending!=="")context.write(pending);
     break;
    }
    if(!context.signal?.aborted)await sleep(policy.pollMilliseconds);
   }
   return exit.ready;
  }finally{closeSync(fd);}
 }

 if(command==="stop"){
  const name=named(),directory=serveDirectoryV1(root,name),limit=seconds(values,"timeout",policy.stopSeconds,language);
  const pending=(stop:"timeout"|"unproven",current?:ServeRecordV1)=>{
   if(json)out({stop,record:current});else context.write(say(`stop.${stop}`,{name,seconds:limit}));
   return exit[stop==="timeout"?"timeout":"failed"];
  };
  if(context.signal?.aborted)return exit.interrupted;
  if(lstatSync(directory,{throwIfNoEntry:false})===undefined)throw failure(language,"unknown",{name});
  const initial=readServeStopObservationV1(directory),entry=initial?.record;
  if(initial===undefined||entry===undefined||entry.name!==name||!cooperativeLaunchMatchesV1(directory,entry))return pending("unproven",entry);
  if(initial.exited){
   if(json)out(entry);else context.write(say("stop.already",{name,phase:entry.phase}));
   return exit.ready;
  }
  if(!serveSupervisorResponsiveV1(entry,now(),alive))return pending("unproven",entry);
  if(entry.phase!=="failed"&&!entry.stopRequested&&!requestCooperativeStopV1(directory,entry,now()))return pending("unproven",entry);
  const deadline=now()+limit*1000;
  let current=entry;
  for(;;){
   if(context.signal?.aborted)return exit.interrupted;
   const observed=readServeStopObservationV1(directory),next=observed?.record;
   if(observed===undefined||next===undefined||next.name!==name||next.startedAtMs!==entry.startedAtMs||next.supervisorPid!==entry.supervisorPid||
    !sameArgv(next.argv,entry.argv)||(current.childPid!==null&&next.childPid!==current.childPid)||!cooperativeLaunchMatchesV1(directory,next))return pending("unproven",current);
   current=next;
   if(observed.exited){
    if(json)out(current);else context.write(say("stop.done",{name}));
    return exit.ready;
   }
   const instant=now();
   if(!serveSupervisorResponsiveV1(current,instant,alive))return pending("unproven",current);
   if(instant>=deadline)return pending("timeout",current);
   await sleep(Math.min(policy.pollMilliseconds,deadline-instant));
  }
 }

 const target=positional[0];
 if(target===undefined)throw failure(language,"target.required");
 if(positional.length>1)throw failure(language,"usage");
 const name=serveNameV1(target,values.name);
 if(name===undefined)throw failure(language,"name.invalid",{name:values.name??target});
 const pattern=values["ready-pattern"];
 if(pattern!==undefined)try{new RegExp(pattern,"u");}catch{throw failure(language,"option.pattern",{value:pattern});}
 const[binary,words,own]=publicRepoCommandV1(root,["run",target,...values.tool===undefined?[]:["--tool="+values.tool],"--output=stream",...rest.length>0?["--",...rest]:[]],context.environment),argv=[binary,...words];
 const directory=serveDirectoryV1(root,name),existing=record(name);
 if(lstatSync(join(directory,policy.stopCustodyFile),{throwIfNoEntry:false})!==undefined)throw failure(language,"start.unproven",{name});
 if(existing!==undefined&&!terminal(existing)){
  if(existing.argv.join("\u0000")!==argv.join("\u0000"))throw failure(language,"conflict",{name,command:existing.argv.join(" ")});
  context.progress?.(say("reused",{name,phase:existing.phase}));
  if(switches.has("wait-ready"))return wait(name,seconds(values,"timeout",policy.readySeconds,language));
  show(existing);return exit.ready;
 }
 mkdirSync(serveRootV1(root),{recursive:true,mode:0o700});
 try{mkdirSync(directory,{mode:0o700});}catch{throw failure(language,"start.unproven",{name});}
 const firstLogSeconds=seconds(values,"first-log-timeout",policy.firstLogSeconds,language),readySeconds=seconds(values,"timeout",policy.readySeconds,language);
 const launch:ServeLaunchV1={name,argv,cwd:root,firstLogMs:firstLogSeconds*1000,readyMs:Math.max(policy.readySeconds,firstLogSeconds)*1000,...pattern===undefined?{}:{readyPattern:pattern}};
 writeFileSync(join(directory,policy.launchFile),JSON.stringify(launch));
 const child=(context.spawnSupervisor??spawnServeSupervisorV1)(directory,{...own,SEMIO_WORKSPACE_ROOT:root});
 const bootDeadline=now()+policy.startAckMilliseconds;
 for(;;){
  const entry=record(name);
  if(entry!==undefined)break;
  if(now()>=bootDeadline||(child?.exitCode!==null&&child?.exitCode!==undefined)){
   appendServeEventV1(directory,{kind:"started",atMs:now(),name,argv,supervisorPid:child?.pid??0,logFile:join(directory,policy.logFile)});
   appendServeEventV1(directory,{kind:"failed",atMs:now(),reason:"supervisor-lost",line:""});
   break;
  }
  await sleep(policy.startPollMilliseconds);
 }
 const started=record(name);
 if(started===undefined)throw failure(language,"unknown",{name});
 if(switches.has("wait-ready"))return wait(name,readySeconds);
 if(json)out(started);else context.write(say("started",{name,pid:started.supervisorPid??0}));
 return started.phase==="failed"?exit.failed:exit.ready;
}
