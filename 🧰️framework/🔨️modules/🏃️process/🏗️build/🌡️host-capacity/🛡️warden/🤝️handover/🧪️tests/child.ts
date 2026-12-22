import {readFileSync} from "node:fs";
import {join} from "node:path";
const args=process.argv.slice(2),directory=args[args.indexOf("--directory")+1]!,owner=JSON.parse(readFileSync(join(directory,"warden","lock.json"),"utf8"));
process.send?.({kind:"warden-ready-v1",pid:process.pid,parent:owner.pid,start:owner.start,code:"0123456789abcdef"});
process.on("message",message=>{if((message as {kind?:string}).kind==="warden-release-v1")process.send?.({...message as object,kind:"warden-armed-v1"});});
setTimeout(()=>process.exit(1),2000);
