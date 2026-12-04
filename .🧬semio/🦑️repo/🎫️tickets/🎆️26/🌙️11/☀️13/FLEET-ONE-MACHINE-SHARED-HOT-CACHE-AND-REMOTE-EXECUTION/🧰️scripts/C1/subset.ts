import {copyFile,constants,mkdir,readdir} from "node:fs/promises";
import {join} from "node:path";
const [source,target,prefixes]=process.argv.slice(2),keep=new Set(prefixes!.split(","));
let files=0;const queue:Promise<void>[]=[];let running=0;
const walk=async(from:string,to:string,depth:number,tail:string[]):Promise<void>=>{
 const rows=await readdir(from,{withFileTypes:true});await mkdir(to,{recursive:true});
 for(const row of rows){
  if(depth===0&&(row.name.startsWith(".")&&row.name!==".meta"||process.env.C1_ONLY!==undefined&&row.name!==process.env.C1_ONLY))continue;
  if(row.isDirectory()){
   const prefix=["ac","nx","cas"].includes(tail[tail.length-1]??"");
   if(prefix&&!keep.has(row.name))continue;
   await walk(join(from,row.name),join(to,row.name),depth+1,[...tail,row.name]);continue;
  }
  while(running>=48)await Promise.race(queue);
  running++;const job=copyFile(join(from,row.name),join(to,row.name),constants.COPYFILE_FICLONE).then(()=>{files++;}).catch(()=>{}).finally(()=>{running--;queue.splice(queue.indexOf(job),1);});queue.push(job);
 }
};
await walk(source,target,0,[]);await Promise.all(queue);console.log("copied",files);
