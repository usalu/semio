const {remoteExecutionSidecarWatchV1}=await import(process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts");
import {readFileSync} from "node:fs";
const root=process.cwd(),root2=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",file=root+"/.cache/f/fleet-sidecar-closure.json";
const watch=remoteExecutionSidecarWatchV1("agent",{read:()=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}}});
const lines=[...watch.closure().files].filter(([path])=>!/[\\/]📖️texts[\\/]/u.test(path)).map(([path,sha])=>`${(path.startsWith(root2)?path.slice(root2.length):path)} ${sha}`).sort();
console.log(lines.join("\n")+"\n#"+watch.baseline.slice(0,16));
