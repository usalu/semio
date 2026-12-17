import {scheduledEstimateV1} from "../../../🗓️scheduler/📈️learn/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📏️ The authored constants of the work classifier, read from the schema they are written first in.
 * @see ./🧬️schema/🔣️.json */
export const WORK_CLASS_POLICY_V1=schema.definitions.Policy.const;

/** 🧾️ The part of a planned target execution the classifier reads. */
export type WorkExecutionV1=Readonly<{kind?:string;command?:string;commands?:readonly (string|Readonly<{command:string}>)[];program?:string;args?:readonly string[]}>;

/** ⚖️ What a planned closure runs: only scripts that start no compiler, or something that may compile. */
export type WorkKindV1="script"|"compile";

const SEGMENTS_V1=/&&|\|\||[;|]/u;
const WORDS_V1=/\s+/u;

const wordsOfV1=(segment:string):string[]=>segment.split(WORDS_V1).map(word=>word.replace(/^["']|["']$/gu,"")).filter(word=>word.length>0);

/** 📜️ The command lines one execution runs: none for a no-op, `undefined` when a command execution names nothing the classifier can read. */
export function workCommandsV1(execution:WorkExecutionV1):readonly string[]|undefined{
 if(execution.kind==="noop")return[];
 const lines=[...typeof execution.command==="string"?[execution.command]:[],...(execution.commands??[]).map(entry=>typeof entry==="string"?entry:entry.command),...typeof execution.program==="string"?[[execution.program,...execution.args??[]].join(" ")]:[]];
 return lines.length===0?undefined:lines;
}

/** 🏷️ Whether no command line of an execution names a compiler program: a target that declares itself a script is trusted only while its commands (every chained segment) start no compiler.
 * @see ../../../🏃️execution/🧬️schema/⚖️work.json */
export function workCommandsStartNoCompilerV1(commands:readonly string[]):boolean{
 const compilers=WORK_CLASS_POLICY_V1.compilerPrograms;
 return commands.every(command=>command.split(SEGMENTS_V1).every(segment=>!wordsOfV1(segment).some(word=>compilers.includes(word.split(/[\\/]/u).at(-1)!.toLowerCase().replace(/\.exe$/u,"")))));
}

/** 🏷️ The kind of one planned target: a script when it runs nothing (a no-op) or declares `metadata.semio.work.class: "script"` (schema `⚖️work.json`) and none of its commands starts a compiler; a target that declares nothing, or one the graph does not describe, may compile. */
export function workTargetKindV1(target:Readonly<{execution?:WorkExecutionV1;metadata?:Readonly<{semio?:Readonly<{work?:Readonly<{version?:number;class?:string}>}>}>}>|undefined):WorkKindV1{
 if(target?.execution===undefined)return"compile";
 const commands=workCommandsV1(target.execution);
 if(commands===undefined)return"compile";
 if(commands.length===0)return"script";
 const work=target.metadata?.semio?.work;
 return work?.version===1&&work.class==="script"&&workCommandsStartNoCompilerV1(commands)?"script":"compile";
}

/** 🏷️ The kind of what a run executes: a script only when every executing task, dependencies that really run included, is a script; a task the graph does not describe, an unreadable graph and an empty plan may compile. */
export function workKindOfTasksV1(graph:unknown,tasks:readonly Readonly<{project:string;target:string}>[]):WorkKindV1{
 const projects=(graph as {projects?:Record<string,{targets?:Record<string,Parameters<typeof workTargetKindV1>[0]>}>}|null|undefined)?.projects;
 if(projects===undefined||tasks.length===0)return"compile";
 return tasks.every(task=>workTargetKindV1(projects[task.project]?.targets?.[task.target])==="script")?"script":"compile";
}

/** 🪣️ The estimate class of a cargo command from the size of its package closure: the first bucket that holds it, `undefined` for a closure that is unknown or larger than every bucket (the flat compile class). */
export function cargoEstimateClassV1(closure:number|undefined):string|undefined{
 if(closure===undefined)return undefined;
 const bucket=WORK_CLASS_POLICY_V1.cargoClosureBuckets.find(limit=>closure<=limit);
 return bucket===undefined?undefined:WORK_CLASS_POLICY_V1.cargoClassPrefix+bucket;
}

/** 🔎️ The cargo subcommand of a command line: the first argument after `--` that is not a flag or a `+toolchain`; `undefined` without a `--` part or an argument. */
export function cargoSubcommandV1(args:readonly string[]):string|undefined{
 const boundary=args.indexOf("--");
 return boundary<0?undefined:args.slice(boundary+1).find(word=>!word.startsWith("-")&&!word.startsWith("+"));
}

/** 🪶️ Whether a cargo command line runs a subcommand that never starts the compiler (listed in the policy), so it books the light class and not the compile slot. */
export function cargoCommandIsLightV1(args:readonly string[]):boolean{
 const subcommand=cargoSubcommandV1(args);
 return subcommand!==undefined&&WORK_CLASS_POLICY_V1.cargoLightSubcommands.includes(subcommand);
}

/** 📏️ The reservation of a cargo subcommand that never compiles: its own learned class, never below the light floor. */
export async function cargoLightScheduledEstimateV1(environment:NodeJS.ProcessEnv,now:()=>number=Date.now){
 return scheduledEstimateV1(WORK_CLASS_POLICY_V1.cargoLightClass,WORK_CLASS_POLICY_V1.cargoLightFloorMegabytes,environment,now);
}

/** 📏️ The reservation of a compiler-free script: its own class, learned from scripts only, never below the script floor. */
export async function scriptScheduledEstimateV1(environment:NodeJS.ProcessEnv,now:()=>number=Date.now){
 return scheduledEstimateV1(WORK_CLASS_POLICY_V1.scriptClass,WORK_CLASS_POLICY_V1.scriptFloorMegabytes,environment,now);
}

/** 📏️ The reservation of a cargo command: what its closure bucket was measured to need; a bucket that has not measured anything yet books the flat compile reservation (never an unmeasured guess) and teaches its own class. */
export async function cargoScheduledEstimateV1(closure:number|undefined,environment:NodeJS.ProcessEnv,now:()=>number=Date.now){
 const policy=WORK_CLASS_POLICY_V1,flat=await scheduledEstimateV1(policy.compileClass,policy.compileFloorMegabytes,environment,now),className=cargoEstimateClassV1(closure);
 if(className===undefined)return flat;
 const own=await scheduledEstimateV1(className,policy.compileFloorMegabytes,environment,now);
 return own.learnedPeakMegabytes===undefined?{...flat,class:className}:own;
}
