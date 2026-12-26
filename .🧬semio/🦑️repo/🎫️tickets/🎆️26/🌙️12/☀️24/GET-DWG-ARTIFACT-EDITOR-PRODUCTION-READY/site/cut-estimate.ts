// Read-only estimate of what --source-cut captures, from the declared snapshot protocol.
import {readdirSync,lstatSync,readFileSync} from "node:fs";
import {join} from "node:path";
const root="/Users/ueli/Documents/semio";
const p=JSON.parse(readFileSync(join(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json"),"utf8")).definitions.Protocol.const;
let files=0,links=0,bytes=0,longest=0;const top:Record<string,number>={};
const walk=(dir:string,head:string)=>{for(const e of readdirSync(dir,{withFileTypes:true})){const path=join(dir,e.name);
 if(p.excludeEverywhere.includes(e.name))continue; if(dir===root&&p.excludeRootEntries.includes(e.name))continue;
 const h=head||e.name;
 if(e.isSymbolicLink()||p.linkEverywhere.includes(e.name)){links++;continue;}
 if(e.isDirectory()){const rel=path.slice(root.length+1).split("/");if(p.generatedOutputDirectories.some((g:string[])=>g.length<=rel.length&&g.every((s,i)=>s==="*"||s===rel[rel.length-g.length+i])))continue;walk(path,h);}
 else{const s=lstatSync(path).size;files++;bytes+=s;top[h]=(top[h]??0)+s;longest=Math.max(longest,path.length);}}};
walk(root,"");
console.log({files,links,GiB:(bytes/2**30).toFixed(2),longest,top:Object.entries(top).sort((a,b)=>b[1]-a[1]).slice(0,6).map(([k,v])=>[k,(v/2**20).toFixed(0)+" MiB"])});
