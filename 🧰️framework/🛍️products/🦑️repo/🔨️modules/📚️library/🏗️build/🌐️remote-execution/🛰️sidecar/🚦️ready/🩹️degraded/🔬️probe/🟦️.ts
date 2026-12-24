import {execFile} from "node:child_process";

const EVERY_MILLISECONDS=600_000,TIMEOUT_MILLISECONDS=180_000;

/** 🔬️ One short command per capability a held stage may withhold; every command of a row must succeed. `--no-deps` loads every member manifest without the compiler, which the committed wrapper refuses outside the launcher. */
export const READY_PROBE_COMMANDS_V1:Readonly<Record<string,readonly Readonly<{program:string;args:readonly string[]}>[]>>=Object.freeze({
 cargo:[{program:"cargo",args:["metadata","--offline","--no-deps","--format-version","1"]}],
 tools:[{program:"cargo",args:["--version"]},{program:"rustc",args:["--version"]},{program:"bun",args:["--version"]}],
 run:[{program:"repo",args:["--version"]}],
});

/** 🏃️ Runs one probe command and answers its first error line, or `null`. */
export type ReadyProbeRunV1=(program:string,args:readonly string[],root:string,environment:NodeJS.ProcessEnv)=>Promise<string|null>;

/** 🩺️ The last line of a probe's standard error that names an error, else its last line: a nested failure prints its cause last. */
export function readyProbeFaultV1(errors:string,fallback:string):string{
 const lines=errors.split(/\r?\n/u).filter(line=>line.trim()!=="");
 return (lines.findLast(line=>/^\s*(?:error|\w*Error)(?:\[\w+\])?:/u.test(line))??lines.at(-1)??fallback).trim().slice(0,300);
}

const run:ReadyProbeRunV1=(program,args,root,environment)=>new Promise(done=>{execFile(program,[...args],{cwd:root,env:environment,timeout:TIMEOUT_MILLISECONDS,maxBuffer:1<<28},(error,_out,errors)=>done(error===null?null:readyProbeFaultV1(String(errors),error.message)));});

/** 🔬️ The cached probes of a held stage: answers the last finished round at once (`undefined` before the first) and starts the next one in the background when it is older than ten minutes. `repo` is the installed binary.
 * @see ../🧪️tests/🟦️.ts */
export function createReadyProbesV1(input:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;repo():string|undefined;now?():number;run?:ReadyProbeRunV1}>):()=>Readonly<Record<string,string|null>>|undefined{
 const now=input.now??Date.now,probe=input.run??run;
 let last:Readonly<Record<string,string|null>>|undefined,atMs=-Infinity,busy=false;
 const round=async():Promise<void>=>{
  const rows=await Promise.all(Object.entries(READY_PROBE_COMMANDS_V1).map(async([capability,commands])=>{
   for(const {program,args} of commands){
    const path=program==="repo"?input.repo():program;
    const fault=path===undefined?"no installed repo":await probe(path,args,input.root,input.environment as NodeJS.ProcessEnv);
    if(fault!==null)return [capability,`${program} ${args[0]}: ${fault}`] as const;
   }
   return [capability,null] as const;
  }));
  last=Object.freeze(Object.fromEntries(rows));atMs=now();
 };
 return ()=>{if(!busy&&now()-atMs>=EVERY_MILLISECONDS){busy=true;void round().finally(()=>{busy=false;});}return last;};
}
