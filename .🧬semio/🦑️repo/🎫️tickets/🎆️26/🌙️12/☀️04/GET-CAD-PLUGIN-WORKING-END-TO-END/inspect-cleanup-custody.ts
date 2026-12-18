import{readdirSync,readFileSync}from"node:fs";
import{join}from"node:path";
const root=join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage");
const s=readFileSync(join(root,"🔌️backends/📁️directory-partition/🟦️.ts"),"utf8").split("\n");console.log(s.slice(0,8).concat(s.slice(45,65)).join("\n"));
