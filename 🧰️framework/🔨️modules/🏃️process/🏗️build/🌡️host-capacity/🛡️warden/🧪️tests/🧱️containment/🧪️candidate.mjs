import {writeSync} from "node:fs";
writeSync(3,JSON.stringify({pid:process.pid,code:"next"})+"\n");
setTimeout(()=>{},30000);
