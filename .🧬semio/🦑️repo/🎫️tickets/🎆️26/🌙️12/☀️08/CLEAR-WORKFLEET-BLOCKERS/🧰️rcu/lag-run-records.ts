import {applyBoundV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🟦️.ts";
import {join} from "node:path";
const root=join(process.cwd(),".cache/f/runs");
let last=performance.now(),worst=0;const timer=setInterval(()=>{const now=performance.now();worst=Math.max(worst,now-last-10);last=now;},10);
const started=performance.now();
const result=await applyBoundV1({directory:root,limit:200000,dryRun:true,select:entries=>[]});
clearInterval(timer);
console.log(JSON.stringify({entries:"n/a",ms:Math.round(performance.now()-started),worstLagMs:Math.round(worst),freed:result.freedBytes}));
