/** 🏃️ One process of the cross-process admission test: takes the machine-wide attach slot of the directory it is given, logs when it holds it and releases it. */
import{appendFileSync}from"node:fs";
import{withNativeImageAttachAdmissionV1}from"../🟦️.ts";
const[directory,log,hold]=process.argv.slice(2) as [string,string,string];
const stamp=()=>performance.timeOrigin+performance.now();
await withNativeImageAttachAdmissionV1({signal:new AbortController().signal,directory},async()=>{
 appendFileSync(log,`S ${process.pid} ${stamp()}\n`);
 await new Promise(done=>setTimeout(done,Number(hold)));
 appendFileSync(log,`E ${process.pid} ${stamp()}\n`);
});
