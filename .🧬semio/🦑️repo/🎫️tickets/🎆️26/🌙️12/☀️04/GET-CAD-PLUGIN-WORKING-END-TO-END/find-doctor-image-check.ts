import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";

const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor");
function walk(directory:string,depth:number):void{if(depth>12)return;for(const entry of readdirSync(directory,{withFileTypes:true})){const path=join(directory,entry.name);if(entry.isDirectory())walk(path,depth+1);else if(/\.(?:ts|json)$/.test(entry.name)){const lines=readFileSync(path,"utf8").split("\n");for(let i=0;i<lines.length;i++)if(/fixed\.dmg|image\.json|missing.*(?:payload|image)|receipt.*(?:payload|backing)/i.test(lines[i]!))console.log(`${path}:${i+1} ${lines[i]!.slice(0,1000)}`);}}}
walk(root,0);
