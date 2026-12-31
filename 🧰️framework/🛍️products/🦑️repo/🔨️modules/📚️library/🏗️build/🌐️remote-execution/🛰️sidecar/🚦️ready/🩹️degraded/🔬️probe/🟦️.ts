import {execFile} from "node:child_process";
import {selfReinstallBrakeV1} from "../../../../../✋️holds/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import type {ReadyProbeRoundV1} from "../../🎒️carried-proof/🟦️.ts";

const EVERY_MILLISECONDS=600_000,TIMEOUT_MILLISECONDS=180_000;

/** 🔬️ The commands that prove each need of a capability (`DegradedPolicy.needs`); every command of a need must succeed. `cargo metadata --no-deps` loads every member manifest without the compiler, which the committed wrapper refuses outside the launcher.
 * @see ../../🧬️schema/🔣️.json */
export const READY_PROBE_NEEDS_V1=Object.freeze(schema.definitions.DegradedPolicy.const.needs) as Readonly<Record<string,Readonly<{commands:readonly (readonly string[])[]}>>>;

/** 🏃️ Runs one probe command and answers its first error line, or `null`. */
export type ReadyProbeRunV1=(program:string,args:readonly string[],root:string,environment:NodeJS.ProcessEnv)=>Promise<string|null>;

/** 🩺️ The last line of a probe's standard error that names an error, else its last line: a nested failure prints its cause last. */
export function readyProbeFaultV1(errors:string,fallback:string):string{
 const lines=errors.split(/\r?\n/u).filter(line=>line.trim()!=="");
 return (lines.findLast(line=>/^\s*(?:error|\w*Error)(?:\[\w+\])?:/u.test(line))??lines.at(-1)??fallback).trim().slice(0,300);
}

const run:ReadyProbeRunV1=(program,args,root,environment)=>new Promise(done=>{execFile(program,[...args],{cwd:root,env:environment,timeout:TIMEOUT_MILLISECONDS,maxBuffer:1<<28},(error,_out,errors)=>done(error===null?null:readyProbeFaultV1(String(errors),error.message)));});

/** 🧯️ The environment of every probe: a probe only reads, so a `repo` it runs never replaces itself and `rustup` installs no missing toolchain for it (a probe command of `bun` carries `--no-install` for the same reason).
 * @see ../🧪️tests/🔬️probe.test.ts */
export const readyProbeEnvironmentV1=(environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>=>({...selfReinstallBrakeV1(true,environment),RUSTUP_AUTO_INSTALL:"0"});

/** 🔬️ The cached probes of a held stage: answers at once what the needs answered last (`undefined` before the first answer, a need without an answer yet is absent) and starts the next one in the background when it is older than ten minutes. `repo` is the installed binary, `round()` the last finished round with the installed `generation` it was made for (none for a round the generation changed under).
 * @see ../🧪️tests/🟦️.ts */
export function createReadyProbesV1(input:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;repo():string|undefined;generation?():string|undefined;now?():number;run?:ReadyProbeRunV1}>):(()=>Readonly<Record<string,string|null>>|undefined)&Readonly<{round():ReadyProbeRoundV1|undefined}>{
 const now=input.now??Date.now,probe=input.run??run,environment=readyProbeEnvironmentV1(input.environment) as NodeJS.ProcessEnv;
 let last:Readonly<Record<string,string|null>>|undefined,finished:ReadyProbeRoundV1|undefined,atMs=-Infinity,busy=false;
 const round=async():Promise<void>=>{
  const generation=input.generation?.(),answers:Record<string,string|null>={};
  await Promise.all(Object.entries(READY_PROBE_NEEDS_V1).map(async([need,{commands}])=>{
   let found:string|null=null;
   for(const [program,...args] of commands){
    const path=program==="repo"?input.repo():program!;
    const fault=path===undefined?"no installed repo":await probe(path,args,input.root,environment);
    if(fault!==null){found=`${program} ${args[0]}: ${fault}`;break;}
   }
   answers[need]=found;
   last=Object.freeze({...last,[need]:found});
  }));
  atMs=now();
  if(generation!==undefined&&input.generation?.()===generation)finished=Object.freeze({atMs,generation,probes:Object.freeze(answers)});
 };
 return Object.assign(()=>{if(!busy&&now()-atMs>=EVERY_MILLISECONDS){busy=true;void round().finally(()=>{busy=false;});}return last;},{round:()=>finished});
}
