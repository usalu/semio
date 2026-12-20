import {execFile} from "node:child_process";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {systemWindowsMemoryPortV1,type WindowsMemoryPortV1} from "../🪟️native-memory/🟦️.ts";

const RULES=schema.definitions.Unmanaged.const;

/** 🧾️ One process of the machine: id, parent, kilobytes, executable name and command (the full command line on Windows where the kernel answers it, else the executable path `ps` prints); on Windows the kilobytes are the private usage the kernel charges the process (the working set where it is unknown), elsewhere the resident set `ps` prints. */
export type HostProcessRowV1=Readonly<{pid:number;ppid:number;kilobytes:number;name:string;command:string;residentKilobytes?:number;birthEpochMs?:number}>;
/** 📊️ The processes of one class that run beside the gate and the memory they hold. */
export type HostUnmanagedClassV1=Readonly<{name:string;processes:number;megabytes:number}>;

/** 🔎️ Parses `pid ppid rss name` lines. */
export function parseHostProcessRowsV1(text:string):readonly HostProcessRowV1[]{
 return text.split("\n").flatMap(line=>{const match=/^\s*(\d+)\s+(\d+)\s+(\d+)\s+(.+?)\s*$/u.exec(line);return match?[{pid:Number(match[1]),ppid:Number(match[2]),kilobytes:Number(match[3]),name:match[4]!.split("/").pop()!,command:match[4]!}]:[];});
}

/** 🧺️ Counts every process that is not part of a granted process tree (the roots are the pids of the live grants) into the authored classes, first match wins; the largest class comes first. A pure function over the process table. */
export function censusUnmanagedHostV1(rows:readonly HostProcessRowV1[],grantRoots:readonly number[]):readonly HostUnmanagedClassV1[]{
 const children=new Map<number,number[]>();
 for(const row of rows){const list=children.get(row.ppid);if(list)list.push(row.pid);else children.set(row.ppid,[row.pid]);}
 const managed=new Set<number>(),stack=[...grantRoots];
 while(stack.length>0){const pid=stack.pop()!;if(managed.has(pid))continue;managed.add(pid);stack.push(...children.get(pid)??[]);}
 const patterns=RULES.classes.map(row=>({name:row.name,pattern:new RegExp(row.pattern,"u")})),totals=new Map<string,{processes:number;kilobytes:number}>();
 for(const row of rows){
  if(managed.has(row.pid))continue;
  const name=patterns.find(candidate=>candidate.pattern.test(row.name))!.name,total=totals.get(name)??{processes:0,kilobytes:0};
  total.processes++;total.kilobytes+=row.kilobytes;totals.set(name,total);
 }
 return Object.freeze([...totals].map(([name,total])=>Object.freeze({name,processes:total.processes,megabytes:Math.ceil(total.kilobytes/1024)})).sort((left,right)=>right.megabytes-left.megabytes||(left.name<right.name?-1:1)));
}

/** 📏️ The resident memory in megabytes of the process tree below `root` (itself included) as the warden measures it (the resident kilobytes of the process table), without the tree of `except`: what an ancestor really uses apart from the child that asks for capacity. */
export function hostTreeResidentMegabytesV1(rows:readonly Pick<HostProcessRowV1,"pid"|"ppid"|"kilobytes">[],root:number,except:number):number{
 const below=(start:number,wanted:ReadonlySet<number>)=>{const tree=new Set<number>([start]);for(let grew=true;grew;){grew=false;for(const row of rows)if(!tree.has(row.pid)&&tree.has(row.ppid)&&!wanted.has(row.pid)){tree.add(row.pid);grew=true;}}return tree;};
 const own=below(except,new Set()),tree=below(root,own);
 return Math.ceil(rows.reduce((sum,row)=>sum+(tree.has(row.pid)&&!own.has(row.pid)?Math.max(0,row.kilobytes):0),0)/1024);
}

/** 🖥️ Reads the process table of this machine: the native process walk on Windows (a blind walk is an empty table), the command of the schema elsewhere. */
export function readHostProcessRowsV1(platform:NodeJS.Platform=process.platform,windows?:WindowsMemoryPortV1):Promise<readonly HostProcessRowV1[]>{
 if(platform==="win32"){const table=(windows??systemWindowsMemoryPortV1()).processes();return Promise.resolve(table.known?table.rows.map(row=>{const birth=(row as typeof row&{birthEpochMs?:number|null}).birthEpochMs;return {pid:row.pid,ppid:row.parent,kilobytes:Math.floor((row.privateBytes??row.workingSetBytes??0)/1024),name:row.name,command:row.commandLine??row.name,...row.workingSetBytes!=null?{residentKilobytes:Math.floor(row.workingSetBytes/1024)}:{},...birth!=null?{birthEpochMs:birth}:{}};}):[]);}
 const row=RULES.table.unix;
 return new Promise(done=>execFile(row.command,[...row.arguments],{maxBuffer:64*1048576,windowsHide:true},(error,stdout)=>done(error?[]:parseHostProcessRowsV1(stdout))));
}
