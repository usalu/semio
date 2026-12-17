import {pathToFileURL} from "node:url";

const {runCapacityCommandV1}=await import(pathToFileURL(process.argv[2]).href);
const lines:string[]=[];
const environment=new Proxy({},{
 get(){throw Error("pressure history fallback read the host command environment");},
});
const code=await runCapacityCommandV1(["status","--pressure-history"],{environment,write:(line:string)=>lines.push(line)});
if(code!==2||lines.length!==1)throw Error("missing unsupported pressure history state");
console.log(lines[0]);
