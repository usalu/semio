import {writeSync} from "node:fs";
writeSync(3,JSON.stringify({pid:process.pid,code:"0123456789abcdef"})+"\n");
setTimeout(()=>{},10000);
