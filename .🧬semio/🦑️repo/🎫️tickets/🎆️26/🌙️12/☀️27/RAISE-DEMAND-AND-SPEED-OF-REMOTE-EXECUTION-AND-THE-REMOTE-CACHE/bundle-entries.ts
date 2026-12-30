import {existsSync} from "node:fs";import {overlay,used} from "./overlay.ts";
const L="/Users/ueli/Documents/semio/",S=process.env.STAGE+"/tree/";let bad=0;
for(const entry of process.argv.slice(2)){const start=performance.now(),path=existsSync(S+entry)?S+entry:L+entry;
 const r=await Bun.build({entrypoints:[path],target:"bun",plugins:[overlay],external:["node:*","bun:*"],packages:"external",throw:false});
 const errors=r.logs.filter(l=>l.level==="error");bad+=Number(!r.success);
 console.log(r.success?"OK ":"RED",entry.split("📚️library/").pop(),r.outputs.length?(r.outputs[0]!.size/1e6).toFixed(1)+" MB":"",Math.round(performance.now()-start)+" ms",errors.slice(0,5).map(e=>String(e.message).slice(0,200)).join(" | "));}
console.log("staged files used:",[...used].map(p=>p.split("🏗️build/").pop()).join(", "));process.exit(bad);
