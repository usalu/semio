#!/usr/bin/env bun
/** 🔭️ Prints the lost lines of the last hours from the journals of the store: `--hours=24`, `--json`, `--language=en|de`, `--store=<root>`. Reads only and reports nowhere else; Ctrl-C cancels.
 * @see ./🟦️.ts */
import {existsSync} from "node:fs";
import {parseArgs} from "node:util";
import {auditStoreV1} from "./🟦️.ts";
import policy from "../../🧩️missing-half/🔣️.json";
import texts from "./📖️texts/🔣️.json";

/** 🚪️ Runs the command and answers its exit code; importing this file does nothing. */
export async function runLostLinesCliV1(args:readonly string[],environment:NodeJS.ProcessEnv):Promise<number>{
 const {values}=parseArgs({args:[...args],options:{hours:{type:"string",default:"24"},json:{type:"boolean",default:false},language:{type:"string"},store:{type:"string"}}});
 const language=values.language??environment.SEMIO_LANGUAGE;
 if(language!=="en"&&language!=="de"){console.error(`${texts.noLanguage.en}\n${texts.noLanguage.de}`);return 2;}
 const say=(key:keyof typeof texts,values:Record<string,string|number>={}):string=>texts[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]));
 const hours=Number(values.hours);
 if(!(hours>0)){console.error(say("badHours"));return 2;}
 const store=values.store??environment.SEMIO_FLEET_STORE_ROOT??policy.storeRoots.find(folder=>existsSync(`${folder}/v1/origins`))??policy.storeRoots[0]!;
 const cancel=new AbortController();
 const stop=():void=>cancel.abort();
 process.on("SIGINT",stop);
 try{
  console.error(say("reading"));
  const sinceMs=Date.now()-hours*3_600_000;
  let shown=Date.now();
  const {rows,complete,index}=await auditStoreV1(store,{sinceMs,signal:cancel.signal,indexed:events=>console.error(say("read",{events})),progress:(done,total)=>{if(done===total||Date.now()-shown>=1000){shown=Date.now();console.error(say("checking",{done,total}));}}});
  let oldest=Number.MAX_SAFE_INTEGER;
  for(const path of index.paths(0))oldest=Math.min(oldest,Number(index.history(path)[0]!.hlc.slice(0,13)));
  const lost=rows.filter(row=>row.verdict.kind==="lost"),unknown=rows.filter(row=>row.verdict.kind==="unknown");
  if(values.json)console.log(JSON.stringify({complete,oldestMs:oldest,findings:lost,unknown}));
  else{
   const time=(hlc:string)=>new Date(Number(hlc.slice(0,13))).toLocaleString(language);
   if(!complete)console.log(say("incomplete"));
   if(oldest>sinceMs&&oldest<Number.MAX_SAFE_INTEGER)console.log(say("coverage",{oldest:new Date(oldest).toLocaleString(language)}));
   let lines=0;
   for(const {path,put,prior,verdict} of lost){
    if(verdict.kind!=="lost")continue;
    lines+=verdict.lines.length;
    console.log(say("finding",{time:time(put.hlc),origin:put.origin,priorOrigin:prior.origin,count:verdict.lines.length,path,merge:say(verdict.merge)}));
    for(const line of verdict.lines.slice(0,3))console.log(`  ${line.slice(0,160)}`);
   }
   console.log(say("summary",{findings:lost.length,lines,unknown:unknown.length}));
   console.log(say("onPurpose"));
  }
 }catch(error){
  if(!cancel.signal.aborted)throw error;
  console.error(say("cancelled"));
  return 130;
 }finally{process.off("SIGINT",stop);}
 return 0;
}

if(import.meta.main)process.exitCode=await runLostLinesCliV1(process.argv.slice(2),process.env);
