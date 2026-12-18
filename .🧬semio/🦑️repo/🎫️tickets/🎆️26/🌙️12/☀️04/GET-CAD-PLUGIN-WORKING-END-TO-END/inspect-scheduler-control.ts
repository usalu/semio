import{readdirSync,readFileSync}from"node:fs";
import{join}from"node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
for(const file of ["🏗️build/🏛️sealed/🔣️.json","🏗️build/🏛️sealed/🧬️schema/🔣️.json","🏗️build/🏛️sealed/🚦️trampoline/🧪️tests/host-closure.test.ts"]){const lines=readFileSync(join(root,file),"utf8").split("\n");console.log("\n"+file+"\n"+lines.flatMap((s,i)=>/storedCollector|diagnosticStoredOnlyV1|storedOnly|promotion/.test(s)?[`${i+1}: ${s.slice(0,600)}`]:[]).slice(0,25).join("\n"));}
