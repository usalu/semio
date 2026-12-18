import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage");
for(const name of ["🟦️.ts","🧪️tests/🟦️.ts","🧪️tests/🔣️facts.json","🧪️tests/🔣️binding.json"]){try{const text=readFileSync(join(root,name),"utf8");console.log(`FILE ${name}\n${text.slice(0,20000)}`);}catch(error){console.log(name,(error as NodeJS.ErrnoException).code);}}
console.log("DIRECTORY",readdirSync(root));
