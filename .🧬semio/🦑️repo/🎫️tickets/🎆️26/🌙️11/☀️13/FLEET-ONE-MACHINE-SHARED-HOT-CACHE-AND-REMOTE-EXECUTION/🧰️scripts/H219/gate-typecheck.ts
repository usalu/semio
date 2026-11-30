/** H262: the strict land typecheck of the cumulative stages (later stages win per path) on an idle fleet worker through the live fleet gate port; nothing is checked here and no live file is touched. usage (cwd = checkout): bun gate-typecheck.ts <stage-dir>... */
import {createHash} from "node:crypto";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
const stages=process.argv.slice(2).map(stage=>resolve(stage)),root=process.cwd();
const {landRemoteFleetV1}=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🛰️remote/🟦️.ts"));
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const walk=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?walk(join(directory,entry.name)):[join(directory,entry.name)]);
const final=new Map<string,string>();
for(const stage of stages){const tree=join(stage,"tree");for(const file of walk(tree))final.set(relative(tree,file),file);}
const bytes=new Map<string,Uint8Array>(),entries=[...final].sort().map(([path,file])=>{const data=new Uint8Array(readFileSync(file));bytes.set(path,data);return {path,op:"write" as const,base:existsSync(join(root,path))?sha(readFileSync(join(root,path))):null,after:sha(data),area:"proof"};});
const checked=[...final.keys()].filter(path=>path.endsWith(".ts")).sort();
const changeset={stage:{version:1 as const,id:"proof",lane:"H262",title:"",bases:Object.fromEntries(entries.map(entry=>[entry.path,entry.base])),deletes:[]},entries,bytes};
const port=landRemoteFleetV1(root,process.env);
const began=Date.now();
const done=await port({gate:{kind:"typecheck",paths:checked},changeset,language:"en",notice:line=>console.log("notice:",line)});
console.log(JSON.stringify({files:checked.length,overlay:entries.length,seconds:(Date.now()-began)/1000,...done},null,1).slice(0,12000));
process.exit(0);
