import {readFileSync} from "node:fs";
import {execFileSync} from "node:child_process";
const rows=execFileSync("ps",["-A","-o","pid=,rss=,comm="],{encoding:"utf8"}).split("\n").filter(Boolean).map(l=>l.trim().split(/\s+/)).filter(r=>+r[1]!>=32768);
let tot=0;for(const [pid,rss,comm] of rows){const t=performance.now();let c=process.cpuUsage();try{readFileSync(`/proc/${pid}/smaps_rollup`,"utf8");}catch{}const ms=performance.now()-t;tot+=ms;console.log(pid,comm,Math.round(+rss!/1024)+"MB",ms.toFixed(1)+"ms");}
console.log("total ms",tot.toFixed(1));
