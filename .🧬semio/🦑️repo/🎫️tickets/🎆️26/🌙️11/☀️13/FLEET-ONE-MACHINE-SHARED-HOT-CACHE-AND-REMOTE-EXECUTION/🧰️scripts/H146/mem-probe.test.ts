import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
const mb=()=>Math.round(process.memoryUsage().rss/1048576);
test("H146 mem",async()=>{
 console.log("H146MEM start",mb());
 const library="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
 await import(library+"/🚉️land/🟦️.ts");console.log("H146MEM land",mb());
 await import(library+"/🚉️land/🔬️gates/🟦️.ts");console.log("H146MEM gates",mb());
 await import(library+"/🔬️typecheck/🟦️.ts");console.log("H146MEM typecheck",mb());
 const r=spawnSync("/bin/ps",["-axo","rss,comm"],{encoding:"utf8"}).stdout.split("\n").slice(1).map(l=>l.trim().split(/\s+/)).filter(r=>Number(r[0])>300000).map(r=>r[0]+" "+r.slice(1).join(" ").slice(-60));
 console.log("H146MEM big procs",JSON.stringify(r));
 expect(true).toBe(true);
},600000);
