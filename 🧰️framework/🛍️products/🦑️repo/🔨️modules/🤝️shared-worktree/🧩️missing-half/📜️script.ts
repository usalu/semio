#!/usr/bin/env bun
/** 🛰️ `watch`, `check`, `sweep`, `status`, `ack <key>` and `place <key>` (`--no-report` files no blocker, `--alarm-file` keeps the unconfirmed alarms in one file) of the missing-half guard on the machine that holds the store.
 * @see ./🔌️adapters/📡️fleet/🟦️.ts */
import{existsSync,mkdirSync,readFileSync,readdirSync,renameSync,statSync,writeFileSync}from"node:fs";
import{homedir}from"node:os";
import{join,resolve}from"node:path";
import policy from "./🔣️.json";
import sealed from "../../📚️library/🏗️build/🏛️sealed/🔣️.json";
import{fewServingV1,importedTwiceV1,messageV1,ringV1,stopsBuildsV1,unconfirmedReportV1,type AlarmV1,type LineV1,type ServingV1}from"./🟦️.ts";
import{importedBindingsV1,typescriptFactsV1}from"./🔌️adapters/🟦️.ts";
import{folderMemoryV1,folderStepV1,journalPutsV1,machineMessagesV1,shaV1,tugMessageV1,tugsV1,placeV1,reportExistsV1,sweepAllV1,tickV1,type GuardWorldV1,type NewFolderV1,type SweepWorldV1}from"./🔌️adapters/📡️fleet/🟦️.ts";

const argument=(name:string)=>process.argv.find(value=>value.startsWith(`--${name}=`))?.slice(name.length+3);
const[verb="status",key]=process.argv.slice(2).filter(value=>!value.startsWith("--"));
const root=resolve(argument("root")??process.cwd()),state=resolve(argument("state")??join(homedir(),policy.stateDirectory));
const store=argument("store")??process.env.SEMIO_FLEET_STORE_ROOT??policy.storeRoots.find(folder=>existsSync(join(folder,"v1","origins")))??policy.storeRoots[0]!;

/** 🚪️ `fleet agents` runs through the door script of the checkout: an installed `repo` can be older than this verb. */
const agentsDoor="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts";

async function run(command:string[],timeoutMs:number){
 const child=Bun.spawn(command,{cwd:root,stdout:"pipe",stderr:"pipe",stdin:"ignore"}),timer=setTimeout(()=>child.kill(),timeoutMs);
 const[out,error,code]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
 clearTimeout(timer);
 return{out,error,code};
}

const world:GuardWorldV1={
 root,store,state,facts:typescriptFactsV1,now:()=>Date.now(),
 async ask(origin,path){
  const{out}=await run(["repo","fleet","mesh","call",origin,"read",`--input=${JSON.stringify({paths:[path]})}`],policy.askMs);
  const row=JSON.parse(out.slice(out.indexOf("{"))).result.rows[0];
  return row?.base64===undefined?undefined:{text:Buffer.from(row.base64,"base64").toString("utf8"),writtenMs:Math.round(Number(row.mtimeMs))};
 },
 blocked(){
  const folder=join(root,...sealed.cacheDirectory.split("/"));
  let found={atMs:0,paths:[] as string[],reason:""};
  for(const entry of existsSync(folder)?readdirSync(folder):[]){
   const file=join(folder,entry,"blocked.json");
   const current=join(folder,entry,"current.json");
   if(!existsSync(file)||statSync(file).mtimeMs<=found.atMs||!existsSync(current)||statSync(current).mtimeMs>=statSync(file).mtimeMs||Date.now()-statSync(file).mtimeMs>policy.lookbackMs)continue;
   try{
    const record=JSON.parse(readFileSync(file,"utf8")) as{atMs:number;rows:{path:string;message:string}[]};
    const named=record.rows.flatMap(row=>[row.path,...(row.message.match(/[^\s'"`()]+\.(?:tsx?|rs|toml)/gu)??[])]).map(path=>path.startsWith(`${root}/`)?path.slice(root.length+1):path);
    if(record.atMs>found.atMs)found={atMs:record.atMs,paths:[...new Set(named.filter(path=>existsSync(join(root,path))))],reason:record.rows.slice(0,3).map(row=>`${row.path.replace(`${root}/`,"")}: ${row.message.split("\n")[0]!.slice(0,160)}`).join(" | ")};
   }catch{}
  }
  return found;
 },
 async loads(manifest){
  const{error,code}=await run(["repo","cargo","--store=shared","--configuration=prototype","--","metadata","--no-deps","--offline","--format-version=1",`--manifest-path=${join(root,manifest)}`],policy.askMs*2);
  return code===0?null:error.split("\n").filter(line=>/^(?:error|Caused by)|^\s{2}\S/u.test(line)).slice(0,4).join(" ").trim()||`exit ${code}`;
 },
 async report(origin,findings){
  const first=findings[0]!,values={origin,count:String(findings.length),first:first.message.en};
  if(process.argv.includes("--no-report"))return;
  const notice=shaV1(findings.map(finding=>finding.key).join()).slice(0,16),message=messageV1("report",values);
  if((await run(["repo",agentsDoor,"repo","fleet","agents","send",`--to=${origin}`,`--notice=${notice}`,`--en=${message.en}`.slice(0,4000),`--de=${message.de}`.slice(0,4000)],policy.askMs)).code===0)return;
  await run(["repo","blocker","report",`--summary=${messageV1("report",values).en}`,`--detail=${findings.map(finding=>`${finding.message.en} / ${finding.message.de}`).join("\n")}`,"--severity=blocking","--category=replica","--scope=fleet",`--area=${first.missing.path}`,"--suggestion=Publish a change as one set and keep peers from applying a part of it","--suggestion-kind=fix"],policy.askMs);
 },
};

async function mesh(origin:string,verb:string,input?:unknown){
 const{out}=await run(["repo","fleet","mesh","call",origin,verb,...(input===undefined?[]:[`--input=${JSON.stringify(input)}`])],policy.askMs);
 return JSON.parse(out.slice(out.indexOf("{"))).result;
}

const sweeper:SweepWorldV1={
 root,store,state,now:()=>Date.now(),
 async receiveOnly(origin){return(await mesh(origin,"status").catch(()=>undefined))?.boot?.facts?.resync?.rebaseline;},
 async list(origin,folders){
  const result=await mesh(origin,"listing",{dirs:folders}).catch(()=>undefined);
  return(result?.rows??[]).map((row:{dir:string;entries?:[string,string,number,number][]})=>({folder:row.dir,
   files:(row.entries??[]).filter(entry=>entry[1]==="f"&&!entry[0].startsWith(".")).map(entry=>({path:`${row.dir}/${entry[0]}`,bytes:entry[2],writtenMs:Math.round(entry[3])})),
   folders:(row.entries??[]).filter(entry=>entry[1]==="d"&&!entry[0].startsWith(".")).map(entry=>`${row.dir}/${entry[0]}`)}));
 },
};

const print=(message:{en:string;de:string})=>{const language=argument("language");console.log(language==="de"?message.de:language==="en"?message.en:`${message.en}\n${message.de}`);};

const read=<T,>(file:string,none:T):T=>{try{return JSON.parse(readFileSync(file,"utf8")) as T;}catch{return none;}};
const write=(file:string,value:unknown)=>{mkdirSync(state,{recursive:true});writeFileSync(`${file}.tmp`,JSON.stringify(value,null,1));renameSync(`${file}.tmp`,file);};
const confirmed=()=>read<string[]>(join(state,"acks.json"),[]);
const rung=(alarm:AlarmV1):LineV1=>{
 if(alarm.rings===1)return{en:`${alarm.line.en} [${alarm.key}]`,de:`${alarm.line.de} [${alarm.key}]`};
 const values={key:alarm.key,rings:String(alarm.rings),minutes:String(Math.round((alarm.rangMs-alarm.raisedMs)/60000))};
 return{en:messageV1("again",{...values,line:alarm.line.en}).en,de:messageV1("again",{...values,line:alarm.line.de}).de};
};
const blobText=(sha:string,path:string)=>{const blob=join(store,"v1","blobs",sha.slice(0,2),sha);return readFileSync(existsSync(blob)?blob:join(root,path),"utf8");};
const liveText=(path:string)=>{try{return readFileSync(join(root,path),"utf8");}catch{return "";}};
const serving=():ServingV1[]=>readdirSync(join(store,"v1","origins")).flatMap(origin=>{
 const record=read<{updatedMs:number;verdict:{serves:boolean;reason?:string}}|null>(join(store,"v1","origins",origin,"serving.json"),null);
 return record&&Date.now()-record.updatedMs<=3600000?[{origin,serves:record.verdict.serves,reason:record.verdict.reason??"",updatedMs:record.updatedMs}]:[];
});

async function watch(){
 const since=()=>Date.now()-policy.lookbackMs,manifests:Record<string,number>={},typed:Record<string,number>={};
 journalPutsV1(store,manifests,since());journalPutsV1(store,typed,since());
 const twice=new Map<string,string>(),tugs=new Map<string,ReturnType<typeof tugsV1>[number]>(),folders=folderMemoryV1();
 let running=true,fewSinceMs=0,newFolders:NewFolderV1[]=[],sweeping:Promise<unknown>|undefined,listing:Promise<unknown>|undefined,ledger=read<Record<string,AlarmV1>>(join(state,"alarms.json"),{});
 for(const signal of["SIGINT","SIGTERM"] as const)process.on(signal,()=>{running=false;});
 while(running){
  if(!process.argv.includes("--no-sweep"))sweeping??=sweepAllV1(sweeper).catch(()=>[]).finally(()=>{sweeping=undefined;});
  listing??=folderStepV1(sweeper,folders).then(found=>{newFolders=found;}).catch(()=>{}).finally(()=>{listing=undefined;});
  const holding:{key:string;line:LineV1;unfinished?:boolean}[]=[],hold=(kind:string,identity:string,line:LineV1)=>holding.push({key:shaV1(`${kind}\0${identity}`).slice(0,16),line});
  for(const finding of await tickV1(world,policy.settleMs))if(stopsBuildsV1(finding.missing)&&(finding.holder||finding.missing.kind==="workspace-load"||finding.message.en.includes(messageV1("no-holder").en)))holding.push({key:finding.key,line:finding.message,unfinished:finding.missing.kind!=="workspace-load"&&!finding.holder});
  for(const tug of tugsV1(store,[...new Set(journalPutsV1(store,manifests,since()).filter(put=>put.path.endsWith("Cargo.toml")&&!put.deleted).map(put=>put.path))],since()))tugs.set(tug.path,tug);
  for(const[path,tug]of tugs)if(shaV1(liveText(path))===tug.sha256)hold("tug",`${path} ${tug.sha256}`,tugMessageV1(tug));else tugs.delete(path);
  for(const put of journalPutsV1(store,typed,since()))if(!put.deleted&&/\.tsx?$/u.test(put.path)&&existsSync(join(root,put.path))&&importedTwiceV1(importedBindingsV1(put.path,blobText(put.sha256,put.path))).length>0)twice.set(put.path,put.origin);
  for(const[path,origin]of twice){
   const names=importedTwiceV1(importedBindingsV1(path,liveText(path)));
   if(names.length>0)hold("twice",path,messageV1("imported-twice",{path,names:names.join(", "),origin}));
  }
  const blocked=world.blocked();
  if(blocked.atMs>0)hold("blocked",blocked.reason,{en:`Promotion blocked: ${blocked.reason}`,de:`Übernahme blockiert: ${blocked.reason}`});
  const rows=serving(),few=fewServingV1(rows,fewSinceMs,Date.now(),policy);
  fewSinceMs=few.sinceMs;
  if(few.alarm)hold("serving","few",messageV1("few-serving",{serving:String(few.serving),total:String(few.total),minutes:String(policy.servingQuietMs/60000),reasons:rows.filter(row=>!row.serves).map(row=>`${row.origin} ${row.reason}`).join(", ")}));
  for(const folder of newFolders)hold("folder",`${folder.origin} ${folder.path}`,messageV1("new-folder",{origin:folder.origin,path:folder.path,files:String(folder.files),minutes:String(policy.newFolderQuietMs/60000)}));
  const step=ringV1(ledger,holding,new Set(confirmed()),Date.now(),policy.repeatMs,policy.unfinishedRepeatMs);
  ledger=step.ledger;
  write(join(state,"alarms.json"),ledger);
  const alarmFile=argument("alarm-file"),unconfirmed=unconfirmedReportV1(ledger);
  if(alarmFile&&(!existsSync(alarmFile)||readFileSync(alarmFile,"utf8")!==unconfirmed))writeFileSync(alarmFile,unconfirmed);
  for(const alarm of step.ring){
   const line=rung(alarm);
   console.log(`STOPS ${argument("language")==="de"?line.de:line.en}`);
   if(!process.argv.includes("--no-report"))await run(["repo",agentsDoor,"repo","fleet","agents","send",`--to=${policy.alarmOrigin}`,`--notice=${shaV1(`${alarm.key} ${alarm.rings}`).slice(0,16)}`,`--en=${line.en}`.slice(0,4000),`--de=${line.de}`.slice(0,4000)],policy.askMs);
  }
  await Bun.sleep(policy.intervalMs);
 }
}

/** 🚪️ Only a direct start acts; importing this file does nothing. */
if(import.meta.main){
 if(verb==="sweep"){
  for(const line of machineMessagesV1(await sweepAllV1(sweeper,true)))print(line);
 }else if(verb==="check"){
  const findings=await tickV1(world,0);
  for(const finding of findings)print(finding.message);
  if(findings.length===0)print(messageV1("clean"));
 }else if(verb==="watch"){
  await watch();
 }else if(verb==="ack"&&key){
  write(join(state,"acks.json"),[...new Set([...confirmed(),key])]);
 }else if(verb==="place"&&key){
  const outcome=await placeV1(world,key);
  print(outcome.message);
  process.exitCode=outcome.placed?0:1;
 }else{
  const record=reportExistsV1(state)?JSON.parse(readFileSync(join(state,"report.json"),"utf8")) as{atMs:number;findings:{message:{en:string;de:string}}[];machines:Parameters<typeof machineMessagesV1>[0]}:{atMs:0,findings:[],machines:[]};
  if(process.argv.includes("--json"))console.log(JSON.stringify(record));
  else{
   if(record.findings.length===0)print(messageV1("clean"));
   for(const finding of record.findings)print(finding.message);
   for(const line of machineMessagesV1(record.machines??[]))print(line);
   for(const alarm of Object.values(read<Record<string,AlarmV1>>(join(state,"alarms.json"),{})))if(alarm.confirmedMs===undefined)print(rung(alarm));
  }
 }
}
