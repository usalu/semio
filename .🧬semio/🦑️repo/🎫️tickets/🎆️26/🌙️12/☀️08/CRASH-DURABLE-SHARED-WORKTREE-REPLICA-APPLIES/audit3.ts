import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {readdirSync,lstatSync,writeFileSync} from "node:fs";import {join} from "node:path";
const since=Date.parse("2026-12-11T00:00:00+01:00");
const paths=localPathsV1("C:/semio"),tables=tablesV1();await loadLocal(paths,tables,"read");const {manifest,book,files,queue}=tables;
const skip=new Set([".git",".cache","node_modules","target","output",".bun","dist","🗑️generated"]);
const sizeDiff:any[]=[],mtimeOnly:any[]=[];let walked=0,exact=0;
const walk=(d:string,rel:string):void=>{let es;try{es=readdirSync(d,{withFileTypes:true})}catch{return}
 for(const e of es){const p=rel?rel+"/"+e.name:e.name;if(e.isDirectory()){if(skip.has(e.name))continue;walk(join(d,e.name),p);continue;}
  if(!e.isFile())continue;walked++;let s;try{s=lstatSync(join(d,e.name))}catch{continue}if(s.mtimeMs>=since)continue;
  const id=book.find(p);if(id===undefined||!files.live(id))continue;const row=files.entryAt(id);if(row.operation!=="put")continue;
  if(s.size!==row.bytes){const h=manifest.live(id)?manifest.entryAt(id):undefined;sizeDiff.push({p,size:s.size,rowBytes:row.bytes,mtime:s.mtimeMs,rowHlc:row.hlc,headHlc:h?.hlc,queued:queue.hasId(id)});}
  else if(s.mtimeMs!==row.mtimeMs&&row.mtimeMs!==0)mtimeOnly.push(p);else exact++;}};
walk("C:/semio","");
writeFileSync(process.argv[2],JSON.stringify({sizeDiff,mtimeOnly:mtimeOnly.length}));console.log(JSON.stringify({walked,exact,sizeDiff:sizeDiff.length,mtimeOnly:mtimeOnly.length}));
