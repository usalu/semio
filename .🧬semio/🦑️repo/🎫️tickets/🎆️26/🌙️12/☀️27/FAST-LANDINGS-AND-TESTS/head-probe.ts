/** ⏱️ Times single presence requests to the content store, without and with a lease, beside its health answer; the leases are released. */
import {createHash} from "node:crypto";import {join} from "node:path";import {loadavg} from "node:os";
const root=process.cwd(),base=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution");
const {openOffloadSessionV1}=await import(join(base,"🚀️offload/🟦️.ts")),{resolveRemoteCacheV1}=await import(join(base,"../🌐️remote-cache/🛰️fleet/🟦️.ts"));
const s=await openOffloadSessionV1({root:join(root,".cache/f/offload-test"),workspace:root,environment:process.env});if("decline" in s)throw Error(s.decline);
const cache=resolveRemoteCacheV1(process.env,{root}),lease=`input:${"c".repeat(32)}-${"d".repeat(32)}`,hash=(n:string)=>createHash("sha256").update("fast-landings-"+n).digest("hex");
const time=async(name:string,call:()=>Promise<unknown>)=>{const at=performance.now();let note="";try{await call();}catch(e){note=" "+String((e as Error).message).slice(0,120);}console.log(name,Math.round(performance.now()-at)+" ms"+note);};
console.log("load",loadavg()[0]!.toFixed(0));
const cut=()=>AbortSignal.timeout(12000);
for(let n=0;n<2;n++)await time("healthz",()=>fetch(new URL("/healthz",cache.contract.endpoint),{signal:cut()}).then((r:Response)=>r.text()));
for(let n=0;n<2;n++)await time("presence, no lease",()=>s.content.has(s.instance,hash("a"+n),cut()));
for(let n=0;n<2;n++)await time("presence, with lease",()=>s.content.has(s.instance,hash("b"+n),cut(),lease));
await time("release",()=>s.content.release!(s.instance,[hash("b0"),hash("b1")],lease));process.exit(0);
