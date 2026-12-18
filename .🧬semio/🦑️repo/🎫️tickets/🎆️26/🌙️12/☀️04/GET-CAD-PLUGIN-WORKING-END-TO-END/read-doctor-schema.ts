import {readFileSync} from "node:fs";
import {join} from "node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor");
for(const name of ["🔎️probes/💾️storage/🦀️.rs","🔎️probes/💾️storage/identity.rs","🔎️probes/💾️storage/🧪️tests/🔣️facts.json","🔎️probes/💾️storage/🧪️tests/🔣️binding.json"]){const text=readFileSync(join(root,name),"utf8");console.log(`FILE ${name}\n${text}`);}
