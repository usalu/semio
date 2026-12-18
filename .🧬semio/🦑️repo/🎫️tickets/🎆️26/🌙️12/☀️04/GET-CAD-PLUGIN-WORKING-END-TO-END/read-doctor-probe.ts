import {readFileSync} from "node:fs";
import {join} from "node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes");
const lines=readFileSync(join(root,"🦀️.rs"),"utf8").split("\n");
for(let i=0;i<lines.length;i++)if(/read_storage|backing|storage::root|attached|partition_directory/.test(lines[i]!))console.log(`${i+1} ${lines.slice(Math.max(0,i-3),Math.min(lines.length,i+7)).join("\n").slice(0,2000)}`);
