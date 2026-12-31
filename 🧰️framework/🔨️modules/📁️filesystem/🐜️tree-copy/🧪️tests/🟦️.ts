import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readlinkSync,realpathSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {copyFile,rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {validateJsonSchemaSubset} from "../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireTestToolV1} from "../../../🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {copyTreeV1,TREE_COPY_POLICY_V1,TreeCopyStoppedV1,type TreeCopyOptionsV1,type TreeCopyTraceRowV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const posix=test.if(process.platform!=="win32");
const policy={...TREE_COPY_POLICY_V1,portionEntries:4,tracedFromEntries:4,restMinimumMilliseconds:1,restMaximumMilliseconds:5};
const fresh=(extra:TreeCopyOptionsV1={}):TreeCopyOptionsV1=>({policy,pace:{entries:0,began:0},folder:null,...extra});
const python=(...args:string[]):string=>{const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),...args],{encoding:"utf8"});expect(run.stderr).toBe("");return run.stdout;};
const listed=(folder:string):unknown=>JSON.parse(python("list",folder));
const open=(folder:string):void=>{if(!lstatSync(folder).isDirectory())return;chmodSync(folder,0o755);for(const name of readdirSync(folder))open(join(folder,name));};
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"tree-copy-")));try{await body(directory);}finally{open(directory);rmSync(directory,{recursive:true,force:true});}};
function plant(directory:string):string{
 const source=join(directory,"source"),folders=vectors.entries.filter(entry=>entry.kind==="folder");
 mkdirSync(source);writeFileSync(join(directory,"outside"),"not copied");
 for(const entry of vectors.entries){
  const path=join(source,entry.path);
  if(entry.kind==="folder")mkdirSync(path,{recursive:true});
  else if(entry.kind==="link")symlinkSync(entry.to!,path);
  else{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,entry.text!);chmodSync(path,Number.parseInt(entry.mode!,8));utimesSync(path,entry.mtime!,entry.mtime!);}
 }
 for(const entry of [...folders].reverse()){utimesSync(join(source,entry.path),entry.mtime!,entry.mtime!);chmodSync(join(source,entry.path),Number.parseInt(entry.mode!,8));}
 return source;
}

posix("a paced copy holds what an independent copy holds: files, rights, times and links",scratch(async directory=>{
 const source=plant(directory),target=join(directory,"target"),model=join(directory,"model");
 const count=await copyTreeV1(source,target,fresh());
 python("copy",source,model);
 expect(listed(target)).toEqual(listed(model));
 expect(listed(target)).toEqual(listed(source));
 expect([count.files,count.links]).toEqual([3,4]);
 expect(readdirSync(directory).filter(name=>name.startsWith(policy.unfinishedPrefix))).toEqual([]);
}));

test.if(process.platform==="darwin")("with small folders cloned in one call the copy holds the same",scratch(async directory=>{
 const source=plant(directory),target=join(directory,"target");
 const count=await copyTreeV1(source,target,fresh({folder:undefined}));
 expect(listed(target)).toEqual(listed(source));
 expect([count.files,count.links]).toEqual([3,4]);
}));

posix("only a folder within the limit goes in one call, a larger one entry by entry, a refused call too",scratch(async directory=>{
 const source=join(directory,"source");
 for(const path of ["small/a","small/inner/b","large/1","large/2","large/3","large/4","large/5"]){mkdirSync(dirname(join(source,path)),{recursive:true});writeFileSync(join(source,path),path);}
 const limits={...policy,folderCloneEntries:4},asked:string[]=[];
 const clone=(from:string,to:string):boolean=>{asked.push(from.slice(source.length+1));return spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),"copy",from,to]).status===0;};
 const count=await copyTreeV1(source,join(directory,"target"),fresh({policy:limits,folder:clone}));
 expect(asked).toEqual(["small"]);
 expect(listed(join(directory,"target"))).toEqual(listed(source));
 expect([count.files,count.folders,count.entries]).toEqual([7,4,11]);
 await copyTreeV1(source,join(directory,"refused"),fresh({policy:limits,folder:()=>false}));
 expect(listed(join(directory,"refused"))).toEqual(listed(source));
}));

posix("a host without a clone gets plain copies with the same rights and times",scratch(async directory=>{
 const source=plant(directory),target=join(directory,"target");
 await copyTreeV1(source,target,fresh({file:(from,to)=>copyFile(from,to)}));
 expect(listed(target)).toEqual(listed(source));
}));

posix("a link as the source stays a link and is not followed; a single file is one copy",scratch(async directory=>{
 const source=plant(directory);
 await copyTreeV1(join(source,"folder-link"),join(directory,"link"),fresh());
 expect(readlinkSync(join(directory,"link"))).toBe("a");
 await copyTreeV1(join(source,"a/run.sh"),join(directory,"file"),fresh());
 expect(lstatSync(join(directory,"file")).mtimeMs).toBe(1e12);
}));

posix("a file that vanishes meanwhile is left out",scratch(async directory=>{
 const source=plant(directory),target=join(directory,"target");
 await copyTreeV1(source,target,fresh({file:async(from,to)=>{if(from.endsWith("run.sh"))await rm(from);await copyFile(from,to);}}));
 expect(existsSync(join(target,"a/run.sh"))).toBe(false);
 expect(existsSync(join(target,"closed/k"))).toBe(true);
}));

posix("the copy rests after every portion, asks whether it may go on and reports",scratch(async directory=>{
 const source=plant(directory),rests:number[]=[],counts:number[]=[];let asked=0;
 const count=await copyTreeV1(source,join(directory,"target"),fresh({rest:async milliseconds=>{rests.push(milliseconds);},proceed:()=>{asked++;},progress:row=>counts.push(row.entries)}));
 expect(rests.length).toBe(Math.floor((count.entries-1)/policy.portionEntries));
 expect(rests.every(value=>value>=policy.restMinimumMilliseconds&&value<=policy.restMaximumMilliseconds)).toBe(true);
 expect(asked).toBe(rests.length+1);
 expect(counts.at(-1)).toBe(count.entries);
}));

posix("a cancellation between portions leaves no target, names the unfinished folder and traces it",scratch(async directory=>{
 const source=plant(directory),target=join(directory,"target"),abort=new AbortController(),rows:TreeCopyTraceRowV1[]=[];let rests=0;
 const stopped=await copyTreeV1(source,target,fresh({signal:abort.signal,trace:row=>rows.push(row),rest:async()=>{if(++rests===2)abort.abort();}})).then(()=>undefined,error=>error as TreeCopyStoppedV1);
 expect(stopped?.name).toBe("AbortError");
 expect(existsSync(target)).toBe(false);
 expect(stopped!.unfinished!.startsWith(join(directory,policy.unfinishedPrefix+process.pid+"-"))).toBe(true);
 expect(existsSync(stopped!.unfinished!)).toBe(true);
 expect(rows.map(row=>row.event)).toEqual(["started","cancelled"]);
 for(const row of rows)expect(validateJsonSchemaSubset(schema.definitions.TraceRow,row,schema)).toEqual([]);
}));

posix("a finished large copy leaves a start and an end row, a small one none",scratch(async directory=>{
 const source=plant(directory),rows:TreeCopyTraceRowV1[]=[];
 const count=await copyTreeV1(source,join(directory,"target"),fresh({trace:row=>rows.push(row)}));
 await copyTreeV1(join(source,"a/run.sh"),join(directory,"one"),fresh({trace:row=>rows.push(row)}));
 expect(rows.map(row=>row.event)).toEqual(["started","done"]);
 expect([rows[1]!.entries,rows[1]!.source,rows[1]!.id]).toEqual([count.entries,source,rows[0]!.id]);
 expect(rows[1]!.longestStepMilliseconds).toBeGreaterThanOrEqual(0);
}));

posix("the unfinished folder of an ended process is removed, one of a living process stays",scratch(async directory=>{
 const source=plant(directory),gone=spawnSync(requireTestToolV1("python"),["-I","-c","import os;print(os.getpid())"],{encoding:"utf8"}).stdout.trim();
 const dead=join(directory,policy.unfinishedPrefix+gone+"-aaaaaa"),live=join(directory,policy.unfinishedPrefix+process.ppid+"-bbbbbb");
 mkdirSync(dead);mkdirSync(live);
 await copyTreeV1(source,join(directory,"target"),fresh());
 expect([existsSync(dead),existsSync(live)]).toEqual([false,true]);
}));

posix("an existing target, a target inside the source and a missing source are refused without a trace of them",scratch(async directory=>{
 const source=plant(directory),held=join(directory,"held");
 mkdirSync(held);
 await expect(copyTreeV1(source,held,fresh())).rejects.toThrow("Das Ziel existiert bereits");
 await expect(copyTreeV1(source,join(source,"a","inner"),fresh())).rejects.toThrow("Das Ziel liegt in der Quelle");
 await expect(copyTreeV1(join(directory,"none"),join(directory,"other"),fresh())).rejects.toThrow("ENOENT");
 expect([readdirSync(held),existsSync(join(directory,"other"))]).toEqual([[],false]);
}));
