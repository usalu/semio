import { createReadStream, writeSync } from "node:fs";
const request=JSON.parse(process.argv[3]!);
const ack=(phase:string)=>writeSync(3,JSON.stringify({pid:process.pid,code:request.code,phase})+"\n");
ack("ready");
let input="";
for await(const chunk of createReadStream("",{fd:4,autoClose:true,highWaterMark:8})) input+=String(chunk);
if(input!=="arm\n")process.exit(2);
ack("armed");
await Bun.sleep(20000);
