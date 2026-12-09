/** 🔁️ Opens and closes N recursive watches (each one FSEventStream in bun) on <dir>, one at a time, to test whether fseventsd keeps state per closed client. Usage: bun stream-churn-probe.ts <dir> <count> <hold-ms> */
import {watch} from "node:fs";
const [dir,count,hold]=process.argv.slice(2) as [string,string,string];
for(let i=0;i<Number(count);i++){const w=watch(dir,{recursive:true},()=>{});await Bun.sleep(Number(hold));w.close();await Bun.sleep(5);}
console.log("done",count);
