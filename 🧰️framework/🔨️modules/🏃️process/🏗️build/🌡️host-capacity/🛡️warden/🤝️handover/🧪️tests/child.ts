import {readFileSync} from "node:fs";
import {join} from "node:path";
const args=process.argv.slice(2),directory=args[args.indexOf("--directory")+1]!,owner=JSON.parse(readFileSync(join(directory,"warden","lock.json"),"utf8"));
const evidence={pid:process.pid,parent:owner.pid,start:owner.start,code:"0123456789abcdef"};
process.on("message",message=>{
 const arm=message as Partial<typeof evidence>&{kind?:string};
 if(arm.kind==="warden-release-v1"&&arm.pid===evidence.pid&&arm.parent===evidence.parent&&arm.start===evidence.start&&arm.code===evidence.code){
  process.send?.({kind:"warden-armed-v1",...evidence});
 }
});
process.on("disconnect",()=>process.exit(0));
process.send?.({kind:"warden-ready-v1",...evidence});
setTimeout(()=>process.exit(1),2000);
