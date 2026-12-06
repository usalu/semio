import {basename} from "node:path";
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
const SCRIPT_FILE_V1=/script\.(?:ts|mjs|js)$/u;

const wordsOfV1=(segment:string):string[]=>segment.split(WORDS_V1).map(word=>word.replace(/^["']|["']$/gu,"")).filter(word=>word.length>0);
const patternV1=(patterns:readonly string[],name:string):boolean=>patterns.some(pattern=>pattern.endsWith("*")?name.startsWith(pattern.slice(0,-1)):pattern===name);

/** 📜️ The command lines one execution runs: none for a no-op, `undefined` when a command execution names nothing the classifier can read. */
export function workCommandsV1(execution:WorkExecutionV1):readonly string[]|undefined{
 if(execution.kind==="noop")return[];
 const lines=[...typeof execution.command==="string"?[execution.command]:[],...(execution.commands??[]).map(entry=>typeof entry==="string"?entry:entry.command),...typeof execution.program==="string"?[[execution.program,...execution.args??[]].join(" ")]:[]];
 return lines.length===0?undefined:lines;
}

/** 🏷️ Whether one command line is a repo script whose subcommand is authored as compiler-free and starts no compiler program; anything else, a chained or unknown command included, may compile. */
export function workCommandIsScriptV1(command:string):boolean{
 const policy=WORK_CLASS_POLICY_V1,segments=command.split(SEGMENTS_V1).map(wordsOfV1).filter(words=>words.length>0);
 return segments.length>0&&segments.every(words=>{
  if(words.some(word=>policy.compilerPrograms.includes(basename(word))))return false;
  const[program,script,subcommand]=words;
  return program==="repo"&&script!==undefined&&SCRIPT_FILE_V1.test(script)&&subcommand!==undefined&&patternV1(policy.scriptOnlySubcommands,subcommand);
 });
}

/** 🏷️ The kind of one target execution: a script when every command it runs is a compiler-free repo script (a no-op runs nothing). */
export function workExecutionKindV1(execution:WorkExecutionV1|undefined):WorkKindV1{
 const commands=execution===undefined?undefined:workCommandsV1(execution);
 return commands!==undefined&&commands.every(workCommandIsScriptV1)?"script":"compile";
}

/** 🏷️ The kind of a planned closure: a script only when every task of it, dependencies included, is a script; a task the graph does not describe, or an unreadable graph, may compile. */
export function workKindOfTasksV1(graph:unknown,tasks:readonly Readonly<{project:string;target:string}>[]):WorkKindV1{
 const projects=(graph as {projects?:Record<string,{targets?:Record<string,{execution?:WorkExecutionV1}>}>}|null|undefined)?.projects;
 if(projects===undefined||tasks.length===0)return"compile";
 return tasks.every(task=>workExecutionKindV1(projects[task.project]?.targets?.[task.target]?.execution)==="script")?"script":"compile";
}

/** 🪣️ The estimate class of a cargo command from the size of its package closure: the first bucket that holds it, `undefined` for a closure that is unknown or larger than every bucket (the flat compile class). */
export function cargoEstimateClassV1(closure:number|undefined):string|undefined{
 if(closure===undefined)return undefined;
 const bucket=WORK_CLASS_POLICY_V1.cargoClosureBuckets.find(limit=>closure<=limit);
 return bucket===undefined?undefined:WORK_CLASS_POLICY_V1.cargoClassPrefix+bucket;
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
