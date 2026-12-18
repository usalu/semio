import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage");
for(const name of ["🦀️.rs","identity.rs"]){const lines=readFileSync(join(root,name),"utf8").split("\n");for(let i=0;i<lines.length;i++)if(/backing|directory|published|receipt|probe|fn |struct /i.test(lines[i]!))console.log(`${name}:${i+1} ${lines[i]!.slice(0,1000)}`);}
console.log("tests",readdirSync(join(root,"🧪️tests")));
