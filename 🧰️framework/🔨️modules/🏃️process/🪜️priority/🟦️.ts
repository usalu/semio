import {spawnSync} from "node:child_process";
import {getPriority,setPriority} from "node:os";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🏷️ The class names of the scheduling classes declared in `./🧬️schema/🔣️.json`. */
export type PriorityNameV1=keyof typeof schema.definitions.Classes.const;
/** 🎚️ The operating system facts of one scheduling class: nice value, macOS process type, Linux CPU and input/output scheduling, Windows task priority. */
export type PriorityClassV1=Readonly<{nice:number;darwin:Readonly<{processType:string;lowPriorityIo:boolean}>;linux:Readonly<{cpuSchedulingPolicy:string;ioSchedulingClass:string;ioSchedulingPriority?:number}>;windows:Readonly<{taskPriority:number}>}>;

/** 📜️ The declared classes. */
export const priorityClassesV1=schema.definitions.Classes.const as Readonly<Record<PriorityNameV1,PriorityClassV1>>;
/** 🏗️ The class of every build process the owned spawner adopts, with its facts. */
export const buildPriorityV1=Object.freeze({name:schema.definitions.Roles.const.build as PriorityNameV1,facts:priorityClassesV1[schema.definitions.Roles.const.build as PriorityNameV1]});

/** 🧱️ The programs that compile or link and so run in the build class. @see ./🧬️schema/🔣️.json (`CompilePrograms`) */
export const compileProgramsV1:ReadonlySet<string>=new Set(schema.definitions.CompilePrograms.const);
/** 🔎️ Whether a command line program compiles or links: its base name without directory and `.exe`. */
export function isCompileProgramV1(command:string|undefined):boolean{
 if(command===undefined)return false;
 const name=command.replace(/\\/gu,"/").split("/").pop()!.replace(/\.exe$/iu,"");
 return compileProgramsV1.has(name);
}

/** 🔌️ The operating system calls of {@link lowerBuildChildV1}, replaceable by tests: the platform, the pid, reading and setting the nice value and running a helper (`taskpolicy`, `ionice`; its exit status, `null` when it is missing). */
export type BuildPriorityPortsV1=Readonly<{platform:string;pid:number;current?():number;set(value:number):void;run(command:string,args:readonly string[]):number|null}>;
/** 📋️ What {@link lowerBuildChildV1} did: `applied`, or `refused` with the reasons of the calls that failed. */
export type BuildPriorityResultV1=Readonly<{nice:number;outcome:"applied"|"refused";reason?:string}>;

/** 🔩️ The real ports of one process. */
export function realBuildPriorityPortsV1(pid:number):BuildPriorityPortsV1{
 return {platform:process.platform,pid,current:()=>getPriority(pid),set:value=>{setPriority(pid,value);},run:(command,args)=>{try{return spawnSync(command,[...args],{stdio:"ignore",windowsHide:true}).status;}catch{return null;}}};
}

/** 🪜️ Puts one build process into its class: the nice value everywhere, never above the one it already has (libuv maps it to the priority class on Windows), Background quality of service through `taskpolicy -b` on macOS only when the class names it, and its input/output class through `ionice` on Linux. A call that fails is reported and never stops the child or the remaining calls. See https://man7.org/linux/man-pages/man1/ionice.1.html */
export function lowerBuildChildV1(ports:BuildPriorityPortsV1):BuildPriorityResultV1{
 const {facts}=buildPriorityV1,reasons:string[]=[],pid=String(ports.pid);
 try{if(ports.current===undefined||ports.current()<facts.nice)ports.set(facts.nice);}catch(error){reasons.push((error as Error).message);}
 const helper=ports.platform==="darwin"&&facts.darwin.processType==="Background"?["taskpolicy",["-b","-p",pid]] as const:ports.platform==="linux"?["ionice",["-c",facts.linux.ioSchedulingClass==="idle"?"3":"2","-p",pid]] as const:undefined;
 if(helper!==undefined){const status=ports.run(helper[0],helper[1]);if(status!==0)reasons.push(`${helper[0]} ${status===null?"is missing":`exited ${status}`}`);}
 return reasons.length===0?{nice:facts.nice,outcome:"applied"}:{nice:facts.nice,outcome:"refused",reason:reasons.join("; ")};
}
