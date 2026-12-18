import{readFileSync}from"node:fs";
import{join}from"node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline");
const s=readFileSync(join(root,"🟦️.ts"),"utf8");for(const name of["startVerdictV1","startBackgroundV1"]){let i=s.indexOf(name);console.log(s.slice(i-200,i+2000));}
