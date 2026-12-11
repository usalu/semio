/** 📊️ Counts FSEvents per area for N seconds over several roots, tagging events that land on a no_log volume (mounted below a root) apart from the logged Data volume. Usage: bun data-volume-census.ts <seconds> <out.json> <root>... */
import {watch,writeFileSync,statSync} from "node:fs";
import {execFileSync} from "node:child_process";
const [seconds,out,...roots]=process.argv.slice(2) as [string,string,...string[]];
const mounts=execFileSync("mount",{encoding:"utf8"}).split("\n").map(l=>/ on (.+?) \(/.exec(l)?.[1]).filter((m):m is string=>m!==undefined&&m!=="/"&&!m.startsWith("/System")).sort((a,b)=>b.length-a.length);
const counts=new Map<string,number>();let total=0,logged=0;
const area=(full:string):string=>{const home=process.env.HOME!;let p=full.startsWith(home)?"~"+full.slice(home.length):full;const s=p.split("/");
 if(p.startsWith("~/Documents/semio/")){const r=s.slice(3);if(r[0]===".cache")return "wt/.cache/"+r.slice(1,r[1]==="b"?4:3).join("/").replace(/[0-9]+-process-[A-Za-z0-9]+/,"<pid>-process-*");if(r[0]===".git")return "wt/.git/"+(r[1]??"");if(r.includes("🗑️generated"))return "wt/tickets/🗑️generated";if(r.includes("node_modules"))return "wt/**/node_modules";if(r.includes("target"))return "wt/**/target";return "wt/"+r[0];}
 return s.slice(0,Math.min(s.length-1,s[0]==="~"?(s[2]==="Caches"||s[1]===".lv"?5:3):4)).join("/");};
const ws=roots.map(root=>watch(root,{recursive:true},(_k,name)=>{if(name==null)return;const full=`${root}/${String(name)}`;const m=mounts.find(m=>full.startsWith(m+"/"));total++;const key=(m?"[no_log] ":"")+area(full);if(!m)logged++;counts.set(key,(counts.get(key)??0)+1);}));
setTimeout(()=>{for(const w of ws)w.close();writeFileSync(out,JSON.stringify({roots,seconds:Number(seconds),total,loggedDataVolume:logged,loggedPerSecond:logged/Number(seconds),rows:[...counts].sort((a,b)=>b[1]-a[1]).slice(0,50)},null,1));process.exit(0);},Number(seconds)*1000);
