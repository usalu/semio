import {createHash} from "node:crypto";
import {copyFileSync,mkdirSync,readFileSync,readdirSync,rmSync,utimesSync,existsSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
const [live,overlay,copy,rowsFile,module,staged]=process.argv.slice(2) as [string,string,string,string,string,string];
const {toolSourcesDigestV1}=await import(module);
const rows=JSON.parse(readFileSync(rowsFile,"utf8")) as [string,string][],excluded=new Set((JSON.parse(readFileSync(staged,"utf8")) as string[]));
const kept=rows.filter(row=>!excluded.has(row[0]));
const hash=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
const at=(root:string)=>kept.map(([path])=>[path,hash(join(root,path))]);
rmSync(copy,{recursive:true,force:true});
for(const [path] of [...kept].reverse()){const target=join(copy,...path.split("/").map(part=>part.normalize("NFD")));mkdirSync(dirname(target),{recursive:true});copyFileSync(join(live,path),target);utimesSync(target,new Date(0),new Date(0));}
const walked:string[][]=[];
const walk=(directory:string)=>{for(const entry of readdirSync(directory,{withFileTypes:true}))if(entry.isDirectory())walk(join(directory,entry.name));else walked.push([relative(copy,join(directory,entry.name)).split(sep).join("/"),hash(join(directory,entry.name))]);};
walk(copy);
console.log(JSON.stringify({files:kept.length,excludedAsStaged:rows.length-kept.length,sealed:toolSourcesDigestV1(kept),live:toolSourcesDigestV1(at(live)),overlay:existsSync(overlay)?toolSourcesDigestV1(at(overlay)):null,copy:toolSourcesDigestV1(walked),copied:walked.length}));
rmSync(copy,{recursive:true,force:true});
