import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor");
function walk(directory:string,depth:number):void{if(depth>10)return;for(const entry of readdirSync(directory,{withFileTypes:true})){const path=join(directory,entry.name);if(entry.isDirectory())walk(path,depth+1);else if(entry.name.endsWith(".rs")){const lines=readFileSync(path,"utf8").split("\n");for(let i=0;i<lines.length;i++)if(/blocks_opening|published.backing.missing|storage::root|storage::row|image\.json|fixed\.dmg/.test(lines[i]!))console.log(`${path}:${i+1} ${lines[i]!.slice(0,1000)}`);}}}
walk(root,0);
for(const name of ["🔎️probes/💾️storage/🦀️.rs","🔎️probes/💾️storage/identity.rs","🔎️probes/💾️storage/🧪️tests/🦀️.rs"])console.log(`FILE ${name}\n${readFileSync(join(root,name),"utf8").slice(0,18000)}`);
