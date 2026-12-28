import {readdirSync,lstatSync,existsSync,readFileSync,writeFileSync} from "node:fs";
import {homedir} from "node:os";
const root=homedir()+"/.l/3f08/warm-1/🧰️framework",L="/private/tmp/claude-501/s/543783218155/scratchpad/list.json";
if(!existsSync(L)){const files:string[]=[],dirs=[root];for(let i=0;i<dirs.length;i++)for(const e of readdirSync(dirs[i]!,{withFileTypes:true})){const p=dirs[i]+"/"+e.name;if(e.isDirectory())dirs.push(p);else if(e.isFile())files.push(p);}writeFileSync(L,JSON.stringify({files,dirs}));}
const {files,dirs}=JSON.parse(readFileSync(L,"utf8"));
for(let n=0;n<3;n++){const t=performance.now(),c=process.cpuUsage();let r=0;for(const p of files){const s=lstatSync(p);if(s.atimeMs>=s.mtimeMs)r++;}const m=performance.now();let d=0;for(const p of dirs){const s=lstatSync(p);if(s.atimeMs>=s.mtimeMs)d++;}const u=process.cpuUsage(c);console.log("files",files.length,"read",r,Math.round(m-t),"ms; dirs",dirs.length,"listed",d,Math.round(performance.now()-m),"ms; cpu",Math.round((u.user+u.system)/1000),"ms");}
